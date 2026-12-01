// C ABI around yourLyrics' shared loudness analyzer.
//
// `vendor/loudness-common/analyzer.h` is yourLyrics' analyzer, byte for byte:
// a 2048-point Hann FFT every 512 frames, 48 log-spaced bands from 40 Hz up to
// min(16 kHz, Nyquist), a 66 dB window per band, instant attack with a 0.43 s
// release, and low / mid / high / overall weighted 0.5 / 0.35 / 0.15.
// Nothing here changes those numbers; this file only gives Rust a handle.
//
// This translation unit is the only one that includes the header, because the
// portable FFT keeps its twiddle tables in a non-inline global.
#include "../vendor/loudness-common/analyzer.h"

#include <cstddef>
#include <cstdint>
#include <vector>

namespace yl = yourlyrics_loudness;

namespace {

struct LoudnessHandle {
    yl::SharedLoudnessAnalyzer analyzer;
    yl::LoudnessSample last;
    std::uint64_t blocks = 0;

    LoudnessHandle()
        : analyzer([this](const yl::LoudnessSample& s) {
              last = s;
              ++blocks;
          }) {}
};

}  // namespace

extern "C" {

// Allocates the analyzer and runs one silent hop through it, so the portable
// FFT builds its tables here and never on the audio thread.
void* yl_loudness_new(void) {
    auto* h = new LoudnessHandle();
    std::vector<float> silence(static_cast<std::size_t>(yl::kHopFrames), 0.0F);
    h->analyzer.ingestMono(silence.data(), silence.size(), 48000.0);
    h->last = yl::LoudnessSample{};
    h->blocks = 0;
    return h;
}

void yl_loudness_free(void* handle) {
    delete static_cast<LoudnessHandle*>(handle);
}

// Feeds mono samples. Returns how many analysis blocks finished during the
// call; when it is non-zero `yl_loudness_latest` holds a new sample.
std::uint32_t yl_loudness_ingest_mono(void* handle, const float* frames, std::size_t count,
                                      double rate) {
    if (handle == nullptr) {
        return 0;
    }
    auto* h = static_cast<LoudnessHandle*>(handle);
    const std::uint64_t before = h->blocks;
    h->analyzer.ingestMono(frames, count, rate);
    return static_cast<std::uint32_t>(h->blocks - before);
}

// out = { low, mid, high, overall }, each 0..1.
void yl_loudness_latest(const void* handle, float* out) {
    if (handle == nullptr || out == nullptr) {
        return;
    }
    const auto* h = static_cast<const LoudnessHandle*>(handle);
    out[0] = h->last.low;
    out[1] = h->last.mid;
    out[2] = h->last.high;
    out[3] = h->last.overall;
}

std::uint32_t yl_loudness_band_count(void) {
    return static_cast<std::uint32_t>(yl::kBandCount);
}

// Copies the 48 smoothed band levels (0..1) of the latest block.
void yl_loudness_bands(const void* handle, float* out) {
    if (handle == nullptr || out == nullptr) {
        return;
    }
    const auto* h = static_cast<const LoudnessHandle*>(handle);
    for (int b = 0; b < yl::kBandCount; ++b) {
        out[b] = h->last.bands[b];
    }
}

}  // extern "C"
