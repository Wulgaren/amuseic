# Sing Mode

Sing Mode reduces the vocal component of the track currently playing. It uses
an HTDemucs model and processes the stream locally; it does not switch to a
separate karaoke version of the song.

## Enable it

1. Open Settings → Playback.
2. Turn on **Sing Mode**.
3. On first use, wait for the model to download and prepare.
4. Start or resume playback, open Lyrics, and adjust the vocal control.

Model setup requires a network connection and local storage. Settings show
download/setup status and whether a backend is ready. Remove the cached model
from Settings → Advanced.

## Compute backends

The settings UI offers ONNX GPU and ONNX CPU. On macOS, Apple Neural Engine
(CoreML) is also available. Actual acceleration depends on the platform and
hardware. If a backend cannot load the model, select another available option.

## What to expect

Sing Mode lowers vocals rather than muting them with certainty. Separation
quality varies by song and audio mix. Processing may use additional system
resources; no specific latency or performance is guaranteed.

The model is downloaded as a separate asset. Its attribution and redistribution
terms should be verified before redistributing it with a build.
