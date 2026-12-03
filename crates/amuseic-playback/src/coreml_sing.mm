#import <CoreML/CoreML.h>
#import <Foundation/Foundation.h>
#include <algorithm>
#include <cstdint>
#include <cstring>
#include <string>

static void write_err(char *buf, size_t len, NSString *msg) {
    if (!buf || len == 0) return;
    const char *utf8 = msg ? [msg UTF8String] : "unknown CoreML error";
    if (!utf8) utf8 = "unknown CoreML error";
    std::snprintf(buf, len, "%s", utf8);
}

static MLMultiArray *make_input_array(
    NSArray<NSNumber *> *shape,
    MLMultiArrayDataType dtype,
    const float *src,
    size_t count,
    NSError **err
) {
    MLMultiArray *arr = [[MLMultiArray alloc] initWithShape:shape dataType:dtype error:err];
    if (!arr) return nil;
    NSArray<NSNumber *> *strides = arr.strides;
    const bool is_f16 = (dtype == MLMultiArrayDataTypeFloat16);

    if (!src) {
        return nil;
    }
    if (shape.count == 3) {
        const size_t d1 = shape[1].unsignedLongValue;
        const size_t d2 = shape[2].unsignedLongValue;
        if (count < d1 * d2) {
            return nil;
        }
        const size_t s1 = strides[1].unsignedLongValue;
        const size_t s2 = strides[2].unsignedLongValue;
        for (size_t c = 0; c < d1; ++c) {
            const float *src_row = src + c * d2;
            const size_t base = c * s1;
            if (s2 == 1) {
                if (is_f16) {
                    __fp16 *dst = static_cast<__fp16 *>(arr.dataPointer) + base;
                    for (size_t i = 0; i < d2; ++i) dst[i] = static_cast<__fp16>(src_row[i]);
                } else {
                    std::memcpy(static_cast<float *>(arr.dataPointer) + base, src_row, d2 * sizeof(float));
                }
            } else {
                for (size_t i = 0; i < d2; ++i) {
                    const size_t idx = base + i * s2;
                    if (is_f16) static_cast<__fp16 *>(arr.dataPointer)[idx] = static_cast<__fp16>(src_row[i]);
                    else static_cast<float *>(arr.dataPointer)[idx] = src_row[i];
                }
            }
        }
        return arr;
    }

    if (shape.count == 4) {
        const size_t d1 = shape[1].unsignedLongValue;
        const size_t d2 = shape[2].unsignedLongValue;
        const size_t d3 = shape[3].unsignedLongValue;
        if (count < d1 * d2 * d3) {
            return nil;
        }
        const size_t s1 = strides[1].unsignedLongValue;
        const size_t s2 = strides[2].unsignedLongValue;
        const size_t s3 = strides[3].unsignedLongValue;
        for (size_t c = 0; c < d1; ++c) {
            for (size_t f = 0; f < d2; ++f) {
                const float *src_row = src + (c * d2 + f) * d3;
                const size_t base = c * s1 + f * s2;
                if (s3 == 1) {
                    if (is_f16) {
                        __fp16 *dst = static_cast<__fp16 *>(arr.dataPointer) + base;
                        for (size_t t = 0; t < d3; ++t) dst[t] = static_cast<__fp16>(src_row[t]);
                    } else {
                        std::memcpy(static_cast<float *>(arr.dataPointer) + base, src_row, d3 * sizeof(float));
                    }
                } else {
                    for (size_t t = 0; t < d3; ++t) {
                        const size_t idx = base + t * s3;
                        if (is_f16) static_cast<__fp16 *>(arr.dataPointer)[idx] = static_cast<__fp16>(src_row[t]);
                        else static_cast<float *>(arr.dataPointer)[idx] = src_row[t];
                    }
                }
            }
        }
        return arr;
    }

    if (is_f16) {
        __fp16 *dst = static_cast<__fp16 *>(arr.dataPointer);
        for (size_t i = 0; i < count; ++i) dst[i] = static_cast<__fp16>(src[i]);
    } else {
        std::memcpy(arr.dataPointer, src, count * sizeof(float));
    }
    return arr;
}

static void read_strided_row(MLMultiArray *arr, size_t base_offset, size_t stride_last, float *dst, size_t count) {
    if (arr.dataType == MLMultiArrayDataTypeFloat16) {
        const __fp16 *src = static_cast<const __fp16 *>(arr.dataPointer) + base_offset;
        if (stride_last == 1) {
            for (size_t i = 0; i < count; ++i) dst[i] = static_cast<float>(src[i]);
        } else {
            for (size_t i = 0; i < count; ++i) dst[i] = static_cast<float>(src[i * stride_last]);
        }
    } else if (arr.dataType == MLMultiArrayDataTypeFloat32) {
        const float *src = static_cast<const float *>(arr.dataPointer) + base_offset;
        if (stride_last == 1) {
            std::memcpy(dst, src, count * sizeof(float));
        } else {
            for (size_t i = 0; i < count; ++i) dst[i] = src[i * stride_last];
        }
    } else {
        std::memset(dst, 0, count * sizeof(float));
    }
}

extern "C" void *amuseic_coreml_load(const char *mlmodelc_path, char *err_buf, size_t err_len) {
    @autoreleasepool {
        if (!mlmodelc_path) {
            write_err(err_buf, err_len, @"null mlmodelc path");
            return nullptr;
        }
        NSString *pathStr = [NSString stringWithUTF8String:mlmodelc_path];
        if (!pathStr) {
            write_err(err_buf, err_len, @"invalid UTF-8 mlmodelc path");
            return nullptr;
        }
        NSURL *url = [NSURL fileURLWithPath:pathStr];
        MLModelConfiguration *cfg = [[MLModelConfiguration alloc] init];
        cfg.computeUnits = MLComputeUnitsAll;
        NSError *err = nil;
        MLModel *model = [MLModel modelWithContentsOfURL:url configuration:cfg error:&err];
        if (!model) {
            write_err(err_buf, err_len, err ? err.localizedDescription : @"MLModel load failed");
            return nullptr;
        }
        return (__bridge_retained void *)model;
    }
}

extern "C" void amuseic_coreml_unload(void *handle) {
    if (!handle) return;
    @autoreleasepool {
        MLModel *model = (__bridge_transfer MLModel *)handle;
        (void)model;
    }
}

extern "C" int amuseic_coreml_run(
    void *handle,
    const float *time_in,
    size_t time_len,
    const float *spec_in,
    size_t spec_len,
    float *out_spec,
    size_t out_spec_len,
    float *out_time,
    size_t out_time_len,
    char *err_buf,
    size_t err_len
) {
    @autoreleasepool {
        if (!handle) {
            write_err(err_buf, err_len, @"CoreML model not loaded");
            return -1;
        }
        MLModel *model = (__bridge MLModel *)handle;
        NSDictionary<NSString *, MLFeatureDescription *> *inDescs = model.modelDescription.inputDescriptionsByName;

        MLMultiArrayDataType timeDtype = MLMultiArrayDataTypeFloat32;
        if (MLFeatureDescription *d = inDescs[@"input"]) {
            if (d.multiArrayConstraint && d.multiArrayConstraint.dataType == MLMultiArrayDataTypeFloat16) {
                timeDtype = MLMultiArrayDataTypeFloat16;
            }
        }
        MLMultiArrayDataType specDtype = MLMultiArrayDataTypeFloat32;
        if (MLFeatureDescription *d = inDescs[@"x"]) {
            if (d.multiArrayConstraint && d.multiArrayConstraint.dataType == MLMultiArrayDataTypeFloat16) {
                specDtype = MLMultiArrayDataTypeFloat16;
            }
        }

        if (!time_in || !spec_in || !out_spec || !out_time || time_len < 2 || (time_len % 2) != 0 || spec_len < 4 * 2048 * 336) {
            write_err(err_buf, err_len, @"invalid CoreML input/output buffers or lengths");
            return -2;
        }
        NSError *err = nil;
        MLMultiArray *timeArr = make_input_array(
            @[@1, @2, @(time_len / 2)],
            timeDtype,
            time_in,
            time_len,
            &err
        );
        if (!timeArr) {
            write_err(err_buf, err_len, err ? err.localizedDescription : @"failed to alloc input array");
            return -2;
        }
        MLMultiArray *specArr = make_input_array(
            @[@1, @4, @2048, @336],
            specDtype,
            spec_in,
            spec_len,
            &err
        );
        if (!specArr) {
            write_err(err_buf, err_len, err ? err.localizedDescription : @"failed to alloc spec array");
            return -3;
        }

        MLDictionaryFeatureProvider *provider = [[MLDictionaryFeatureProvider alloc]
            initWithDictionary:@{
                @"input": [MLFeatureValue featureValueWithMultiArray:timeArr],
                @"x": [MLFeatureValue featureValueWithMultiArray:specArr],
            }
            error:&err];
        if (!provider) {
            write_err(err_buf, err_len, err ? err.localizedDescription : @"failed to create feature provider");
            return -4;
        }

        id<MLFeatureProvider> out = [model predictionFromFeatures:provider error:&err];
        if (!out) {
            write_err(err_buf, err_len, err ? err.localizedDescription : @"CoreML prediction failed");
            return -5;
        }

        MLMultiArray *specOut = [out featureValueForName:@"output"].multiArrayValue;
        MLMultiArray *timeOut = [out featureValueForName:@"add_67"].multiArrayValue;
        if (!specOut || !timeOut) {
            for (NSString *name in out.featureNames) {
                MLMultiArray *ma = [out featureValueForName:name].multiArrayValue;
                if (!ma) continue;
                if (ma.shape.count == 5 && !specOut) specOut = ma;
                else if (ma.shape.count == 4 && !timeOut) timeOut = ma;
            }
        }
        if (!specOut || !timeOut) {
            write_err(err_buf, err_len, @"missing CoreML output tensors (output / add_67)");
            return -6;
        }

        const size_t vocalStemIdx = 3;
        if (!out_spec || !out_time ||
            specOut.shape.count != 5 || timeOut.shape.count != 4 ||
            specOut.shape[1].unsignedLongValue <= vocalStemIdx ||
            timeOut.shape[1].unsignedLongValue <= vocalStemIdx ||
            static_cast<size_t>(specOut.count) < (vocalStemIdx + 1) * out_spec_len ||
            static_cast<size_t>(timeOut.count) < (vocalStemIdx + 1) * out_time_len) {
            write_err(err_buf, err_len, @"unexpected CoreML output tensor shape/count");
            return -7;
        }

        NSArray<NSNumber *> *specStrides = specOut.strides;
        const size_t ss1 = specStrides[1].unsignedLongValue;
        const size_t ss2 = specStrides[2].unsignedLongValue;
        const size_t ss3 = specStrides[3].unsignedLongValue;
        const size_t ss4 = specStrides[4].unsignedLongValue;
        const size_t specC = specOut.shape[2].unsignedLongValue;
        const size_t specF = specOut.shape[3].unsignedLongValue;
        const size_t specT = specOut.shape[4].unsignedLongValue;
        if (specC * specF * specT != out_spec_len) {
            write_err(err_buf, err_len, @"unexpected CoreML spec output dimensions");
            return -8;
        }
        for (size_t c = 0; c < specC; ++c) {
            for (size_t f = 0; f < specF; ++f) {
                const size_t base = vocalStemIdx * ss1 + c * ss2 + f * ss3;
                float *dst_row = out_spec + (c * specF + f) * specT;
                read_strided_row(specOut, base, ss4, dst_row, specT);
            }
        }

        NSArray<NSNumber *> *timeStrides = timeOut.strides;
        const size_t ts1 = timeStrides[1].unsignedLongValue;
        const size_t ts2 = timeStrides[2].unsignedLongValue;
        const size_t ts3 = timeStrides[3].unsignedLongValue;
        const size_t timeC = timeOut.shape[2].unsignedLongValue;
        const size_t timeN = timeOut.shape[3].unsignedLongValue;
        if (timeC * timeN != out_time_len) {
            write_err(err_buf, err_len, @"unexpected CoreML time output dimensions");
            return -9;
        }
        for (size_t c = 0; c < timeC; ++c) {
            const size_t base = vocalStemIdx * ts1 + c * ts2;
            float *dst_row = out_time + c * timeN;
            read_strided_row(timeOut, base, ts3, dst_row, timeN);
        }
        return 0;
    }
}

extern "C" int amuseic_coreml_input_count(void *handle) {
    if (!handle) return 0;
    @autoreleasepool {
        MLModel *model = (__bridge MLModel *)handle;
        return static_cast<int>(model.modelDescription.inputDescriptionsByName.count);
    }
}

extern "C" int amuseic_coreml_run_mdx(
    void *handle,
    const float *spec_in,
    size_t dim_f,
    size_t dim_t,
    float *out_spec,
    size_t out_spec_len,
    char *err_buf,
    size_t err_len
) {
    @autoreleasepool {
        if (!handle) {
            write_err(err_buf, err_len, @"CoreML model not loaded");
            return -1;
        }
        MLModel *model = (__bridge MLModel *)handle;
        NSDictionary<NSString *, MLFeatureDescription *> *inDescs = model.modelDescription.inputDescriptionsByName;
        NSString *inName = inDescs[@"input"] ? @"input" : inDescs.allKeys.firstObject;
        if (!inName) {
            write_err(err_buf, err_len, @"CoreML MDX model has no input feature");
            return -2;
        }

        MLMultiArrayDataType specDtype = MLMultiArrayDataTypeFloat32;
        if (MLFeatureDescription *d = inDescs[inName]) {
            if (d.multiArrayConstraint && d.multiArrayConstraint.dataType == MLMultiArrayDataTypeFloat16) {
                specDtype = MLMultiArrayDataTypeFloat16;
            }
        }

        if (!spec_in || !out_spec || dim_f == 0 || dim_t == 0) {
            write_err(err_buf, err_len, @"invalid CoreML MDX input/output buffers or dimensions");
            return -3;
        }
        const size_t total = 4 * dim_f * dim_t;
        NSError *err = nil;
        MLMultiArray *specArr = make_input_array(
            @[@1, @4, @(dim_f), @(dim_t)],
            specDtype,
            spec_in,
            total,
            &err
        );
        if (!specArr) {
            write_err(err_buf, err_len, err ? err.localizedDescription : @"failed to alloc MDX spec array");
            return -3;
        }

        MLDictionaryFeatureProvider *provider = [[MLDictionaryFeatureProvider alloc]
            initWithDictionary:@{
                inName: [MLFeatureValue featureValueWithMultiArray:specArr],
            }
            error:&err];
        if (!provider) {
            write_err(err_buf, err_len, err ? err.localizedDescription : @"failed to create MDX feature provider");
            return -4;
        }

        id<MLFeatureProvider> out = [model predictionFromFeatures:provider error:&err];
        if (!out) {
            write_err(err_buf, err_len, err ? err.localizedDescription : @"CoreML MDX prediction failed");
            return -5;
        }

        MLMultiArray *specOut = [out featureValueForName:@"output"].multiArrayValue;
        if (!specOut) {
            for (NSString *name in out.featureNames) {
                MLMultiArray *ma = [out featureValueForName:name].multiArrayValue;
                if (ma && ma.shape.count == 4) {
                    specOut = ma;
                    break;
                }
            }
        }
        if (!specOut || specOut.shape.count != 4) {
            write_err(err_buf, err_len, @"missing 4D CoreML MDX output tensor");
            return -6;
        }

        NSArray<NSNumber *> *strides = specOut.strides;
        const size_t s1 = strides[1].unsignedLongValue;
        const size_t s2 = strides[2].unsignedLongValue;
        const size_t s3 = strides[3].unsignedLongValue;
        const size_t outC = specOut.shape[1].unsignedLongValue;
        const size_t outF = specOut.shape[2].unsignedLongValue;
        const size_t outT = specOut.shape[3].unsignedLongValue;
        if (outC * outF * outT != out_spec_len) {
            write_err(err_buf, err_len, @"unexpected CoreML MDX output dimensions");
            return -7;
        }

        for (size_t c = 0; c < outC; ++c) {
            for (size_t f = 0; f < outF; ++f) {
                const size_t base = c * s1 + f * s2;
                float *dst_row = out_spec + (c * outF + f) * outT;
                read_strided_row(specOut, base, s3, dst_row, outT);
            }
        }
        return 0;
    }
}
