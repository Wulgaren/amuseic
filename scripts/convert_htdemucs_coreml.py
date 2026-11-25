#!/usr/bin/env python3
"""
Convert HTDemucs ONNX (`htdemucs_fp16_v2.onnx`) to precompiled CoreML `.mlmodelc.zip`
for macOS ANE/GPU (zero runtime compile time in `amuseic-app`).

Requirements (Python 3.10 - 3.12 on macOS):
  pip install torch onnx onnx2torch coremltools
Usage:
  python3 scripts/convert_htdemucs_coreml.py \
      ~/Library/Caches/amuseic/htdemucs_fp16_v2.onnx \
      ./htdemucs_fp16_v2.mlmodelc.zip
"""
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

import coremltools as ct
import numpy as np
import onnx
from onnx import numpy_helper, TensorProto
import torch
import torch.nn as nn
from onnx2torch import convert
from onnx2torch.node_converters.registry import add_converter
from onnx2torch.onnx_graph import OnnxGraph
from onnx2torch.onnx_node import OnnxNode
from onnx2torch.utils.common import OperationConverterResult, onnx_mapping_from_node


class OnnxScatterND(nn.Module):
    def __init__(self, reduction: str = "none") -> None:
        super().__init__()
        self.reduction = reduction

    def forward(
        self, data: torch.Tensor, indices: torch.Tensor, updates: torch.Tensor
    ) -> torch.Tensor:
        out = data.clone()
        idx_long = indices.long()
        idx = tuple(idx_long.select(-1, i) for i in range(idx_long.shape[-1]))
        return out.index_put(idx, updates.to(out.dtype), accumulate=(self.reduction == "add"))


@add_converter(operation_type="ScatterND", version=18)
def _convert_scatter_nd(
    node: OnnxNode, graph: OnnxGraph
) -> OperationConverterResult:
    reduction = node.attributes.get("reduction", "none")
    return OperationConverterResult(
        torch_module=OnnxScatterND(reduction=reduction),
        onnx_mapping=onnx_mapping_from_node(node),
    )


class OnnxSplit(nn.Module):
    def __init__(self, axis: int = 0, num_outputs: int | None = None) -> None:
        super().__init__()
        self.axis = axis
        self.num_outputs = num_outputs

    def forward(self, x: torch.Tensor, split: torch.Tensor | None = None):
        if split is not None:
            return torch.split(x, split.tolist(), dim=self.axis)
        n = self.num_outputs or 1
        return torch.chunk(x, n, dim=self.axis)


@add_converter(operation_type="Split", version=18)
def _convert_split_v18(
    node: OnnxNode, graph: OnnxGraph
) -> OperationConverterResult:
    axis = node.attributes.get("axis", 0)
    num_outputs = node.attributes.get("num_outputs", len(node.output_values))
    return OperationConverterResult(
        torch_module=OnnxSplit(axis=axis, num_outputs=num_outputs),
        onnx_mapping=onnx_mapping_from_node(node),
    )


class OnnxReduceMean(nn.Module):
    def __init__(self, keepdims: bool = True, axes_attr: list[int] | None = None) -> None:
        super().__init__()
        self.keepdims = keepdims
        self.axes_attr = axes_attr

    def forward(self, x: torch.Tensor, axes: torch.Tensor | None = None) -> torch.Tensor:
        dims = tuple(axes.tolist()) if axes is not None else (
            tuple(self.axes_attr) if self.axes_attr is not None else tuple(range(x.ndim))
        )
        return torch.mean(x, dim=dims, keepdim=self.keepdims)


@add_converter(operation_type="ReduceMean", version=18)
def _convert_reduce_mean_v18(
    node: OnnxNode, graph: OnnxGraph
) -> OperationConverterResult:
    keepdims = bool(node.attributes.get("keepdims", 1))
    axes_attr = node.attributes.get("axes", None)
    return OperationConverterResult(
        torch_module=OnnxReduceMean(keepdims=keepdims, axes_attr=axes_attr),
        onnx_mapping=onnx_mapping_from_node(node),
    )


def compile_mlpackage(pkg_path: Path, out_dir: Path) -> Path:
    compiled_dir = out_dir / "htdemucs_fp16_v2.mlmodelc"
    if shutil.which("xcrun"):
        res = subprocess.run(
            ["xcrun", "coremlcompiler", "compile", str(pkg_path), str(out_dir)],
            capture_output=True,
            text=True,
        )
        if res.returncode == 0 and compiled_dir.is_dir():
            return compiled_dir

    # Fallback: compile via built-in macOS CoreML.framework (no Xcode needed)
    swift_code = f"""
import CoreML
import Foundation
let src = URL(fileURLWithPath: "{pkg_path}")
let compiled = try MLModel.compileModel(at: src)
let dst = URL(fileURLWithPath: "{compiled_dir}")
try? FileManager.default.removeItem(at: dst)
try FileManager.default.moveItem(at: compiled, to: dst)
"""
    subprocess.run(["/usr/bin/swift", "-e", swift_code], check=True)
    assert compiled_dir.is_dir(), "CoreML compilation did not produce .mlmodelc"
    return compiled_dir


def fold_fp16_casts(onnx_model: onnx.ModelProto) -> None:
    """Fold Cast(initializer) nodes so onnx2torch sees Conv weights as direct initializers."""
    inits = {init.name: init for init in onnx_model.graph.initializer}
    to_remove = []
    remap: dict[str, str] = {}
    for node in onnx_model.graph.node:
        if node.op_type == "Cast" and len(node.input) == 1 and node.input[0] in inits:
            src_init = inits[node.input[0]]
            arr = numpy_helper.to_array(src_init)
            to_attr = next((a.i for a in node.attribute if a.name == "to"), TensorProto.FLOAT)
            if to_attr == TensorProto.FLOAT:
                arr = arr.astype(np.float32)
            elif to_attr == TensorProto.FLOAT16:
                arr = arr.astype(np.float16)
            out_name = node.output[0]
            new_init = numpy_helper.from_array(arr, name=out_name)
            onnx_model.graph.initializer.append(new_init)
            inits[out_name] = new_init
            to_remove.append(node)
    for node in to_remove:
        onnx_model.graph.node.remove(node)
    for node in onnx_model.graph.node:
        if node.op_type == "Cast":
            for attr in node.attribute:
                if attr.name == "to" and attr.i == TensorProto.FLOAT16:
                    attr.i = TensorProto.FLOAT
    for init in onnx_model.graph.initializer:
        if init.data_type == TensorProto.FLOAT16:
            arr = numpy_helper.to_array(init).astype(np.float32)
            init.CopyFrom(numpy_helper.from_array(arr, name=init.name))
    del onnx_model.graph.value_info[:]


def main() -> None:
    if len(sys.argv) < 3:
        print("Usage: convert_htdemucs_coreml.py <input.onnx> <output.mlmodelc.zip>")
        sys.exit(1)

    onnx_path = Path(sys.argv[1]).expanduser().resolve()
    out_zip = Path(sys.argv[2]).expanduser().resolve()

    print(f"Loading ONNX: {onnx_path}")
    onnx_model = onnx.load(str(onnx_path))
    fold_fp16_casts(onnx_model)
    for node in onnx_model.graph.node:
        if node.op_type == "Reshape":
            for i, attr in enumerate(list(node.attribute)):
                if attr.name == "allowzero":
                    del node.attribute[i]
                    break
    torch_model = convert(onnx_model).eval()

    example_time = torch.zeros(1, 2, 343980, dtype=torch.float32)
    example_spec = torch.zeros(1, 4, 2048, 336, dtype=torch.float32)

    print("Tracing PyTorch model...")
    with torch.no_grad():
        traced = torch.jit.trace(torch_model, (example_time, example_spec))

    print("Converting to CoreML MLProgram (FP16, ComputeUnits.ALL)...")
    mlmodel = ct.convert(
        traced,
        convert_to="mlprogram",
        compute_precision=ct.precision.FLOAT16,
        compute_units=ct.ComputeUnit.ALL,
        minimum_deployment_target=ct.target.macOS13,
        inputs=[
            ct.TensorType(name="input", shape=(1, 2, 343980)),
            ct.TensorType(name="x", shape=(1, 4, 2048, 336)),
        ],
    )

    with tempfile.TemporaryDirectory() as tmp:
        tmp_dir = Path(tmp)
        pkg_path = tmp_dir / "htdemucs_fp16_v2.mlpackage"
        mlmodel.save(str(pkg_path))

        print("Compiling .mlpackage -> .mlmodelc...")
        compiled_dir = compile_mlpackage(pkg_path, tmp_dir)

        out_zip.parent.mkdir(parents=True, exist_ok=True)
        if out_zip.exists():
            out_zip.unlink()
        subprocess.run(
            ["/usr/bin/ditto", "-ck", "--keepParent", str(compiled_dir), str(out_zip)],
            check=True,
        )
        print(f"Done: {out_zip} ({out_zip.stat().st_size / (1024*1024):.1f} MB)")


if __name__ == "__main__":
    main()
