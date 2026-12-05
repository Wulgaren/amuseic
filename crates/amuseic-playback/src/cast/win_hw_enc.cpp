#ifdef _WIN32

#ifndef WIN32_LEAN_AND_MEAN
#define WIN32_LEAN_AND_MEAN
#endif

#include <windows.h>
#include <codecapi.h>
#include <mfapi.h>
#include <mferror.h>
#include <mfidl.h>
#include <mftransform.h>
#include <strmif.h>

#include <cstdbool>
#include <cstdint>
#include <cstdlib>
#include <cstring>
#include <vector>

extern "C" {

typedef void (*AmuseicH264Callback)(
    void *userdata,
    const uint8_t *data,
    size_t len,
    bool is_key,
    int64_t pts_us);

struct WinH264Enc {
    IMFTransform *mft = nullptr;
    IMFSample *in_sample = nullptr;
    IMFMediaBuffer *in_buf = nullptr;
    IMFSample *out_sample = nullptr;
    IMFMediaBuffer *out_buf = nullptr;
    bool provides_samples = false;
    bool mf_started = false;
    bool com_inited = false;
    int width = 0;
    int height = 0;
    int fps = 60;
    AmuseicH264Callback cb = nullptr;
    void *userdata = nullptr;
};

static void rgba_to_nv12(const uint8_t *rgba, uint8_t *nv12, int width, int height) {
    const int y_plane_size = width * height;
    uint8_t *y_dst = nv12;
    uint8_t *uv_dst = nv12 + y_plane_size;

    for (int y = 0; y < height; ++y) {
        const uint8_t *row = rgba + static_cast<size_t>(y) * static_cast<size_t>(width) * 4;
        uint8_t *y_row = y_dst + static_cast<size_t>(y) * static_cast<size_t>(width);
        uint8_t *uv_row = ((y & 1) == 0)
            ? (uv_dst + static_cast<size_t>(y / 2) * static_cast<size_t>(width))
            : nullptr;

        for (int x = 0; x < width; ++x) {
            const int r = row[x * 4 + 0];
            const int g = row[x * 4 + 1];
            const int b = row[x * 4 + 2];
            int yv = ((66 * r + 129 * g + 25 * b + 128) >> 8) + 16;
            y_row[x] = static_cast<uint8_t>(yv < 0 ? 0 : (yv > 255 ? 255 : yv));

            if (uv_row && ((x & 1) == 0)) {
                int u = ((-38 * r - 74 * g + 112 * b + 128) >> 8) + 128;
                int v = ((112 * r - 94 * g - 18 * b + 128) >> 8) + 128;
                uv_row[x + 0] = static_cast<uint8_t>(u < 0 ? 0 : (u > 255 ? 255 : u));
                uv_row[x + 1] = static_cast<uint8_t>(v < 0 ? 0 : (v > 255 ? 255 : v));
            }
        }
    }
}

static IMFTransform *create_h264_mft() {
    MFT_REGISTER_TYPE_INFO out_info = {MFMediaType_Video, MFVideoFormat_H264};
    const UINT32 flag_sets[2] = {
        MFT_ENUM_FLAG_HARDWARE | MFT_ENUM_FLAG_SYNCMFT | MFT_ENUM_FLAG_SORTANDFILTER,
        MFT_ENUM_FLAG_SYNCMFT | MFT_ENUM_FLAG_LOCALMFT | MFT_ENUM_FLAG_SORTANDFILTER,
    };

    for (UINT32 flags : flag_sets) {
        IMFActivate **activates = nullptr;
        UINT32 count = 0;
        HRESULT hr = MFTEnumEx(
            MFT_CATEGORY_VIDEO_ENCODER,
            flags,
            nullptr,
            &out_info,
            &activates,
            &count);
        if (FAILED(hr) || count == 0 || !activates) {
            continue;
        }
        IMFTransform *picked = nullptr;
        for (UINT32 i = 0; i < count; ++i) {
            if (!picked) {
                IMFTransform *cand = nullptr;
                if (SUCCEEDED(activates[i]->ActivateObject(IID_PPV_ARGS(&cand))) && cand) {
                    IMFAttributes *attrs = nullptr;
                    UINT32 is_async = 0;
                    if (SUCCEEDED(cand->GetAttributes(&attrs)) && attrs) {
                        attrs->GetUINT32(MF_TRANSFORM_ASYNC, &is_async);
                        attrs->Release();
                    }
                    if (!is_async) {
                        picked = cand;
                    } else {
                        cand->Release();
                    }
                }
            }
            activates[i]->Release();
        }
        CoTaskMemFree(activates);
        if (picked) {
            return picked;
        }
    }
    return nullptr;
}

void *amuseic_hw_h264_create(
    int width,
    int height,
    int fps,
    int bitrate,
    AmuseicH264Callback cb,
    void *userdata) {
    auto *enc = new (std::nothrow) WinH264Enc();
    if (!enc) {
        return nullptr;
    }
    enc->width = width;
    enc->height = height;
    enc->fps = fps > 0 ? fps : 30;
    enc->cb = cb;
    enc->userdata = userdata;

    HRESULT co_hr = CoInitializeEx(nullptr, COINIT_MULTITHREADED);
    enc->com_inited = SUCCEEDED(co_hr);
    if (FAILED(MFStartup(MF_VERSION, MFSTARTUP_LITE))) {
        if (enc->com_inited) {
            CoUninitialize();
        }
        delete enc;
        return nullptr;
    }
    enc->mf_started = true;

    enc->mft = create_h264_mft();
    if (!enc->mft) {
        MFShutdown();
        if (enc->com_inited) {
            CoUninitialize();
        }
        delete enc;
        return nullptr;
    }

    ICodecAPI *codec_api = nullptr;
    if (SUCCEEDED(enc->mft->QueryInterface(IID_PPV_ARGS(&codec_api))) && codec_api) {
        VARIANT v;
        VariantInit(&v);
        v.vt = VT_BOOL;
        v.boolVal = VARIANT_TRUE;
        codec_api->SetValue(&CODECAPI_AVLowLatencyMode, &v);

        VariantInit(&v);
        v.vt = VT_UI4;
        v.ulVal = 0;
        codec_api->SetValue(&CODECAPI_AVEncMPVDefaultBPictureCount, &v);

        v.ulVal = static_cast<ULONG>(enc->fps * 4);
        codec_api->SetValue(&CODECAPI_AVEncMPVGOPSize, &v);

        v.ulVal = static_cast<ULONG>(bitrate > 0 ? bitrate : 4500000);
        codec_api->SetValue(&CODECAPI_AVEncCommonMeanBitRate, &v);
        codec_api->Release();
    }

    IMFMediaType *out_type = nullptr;
    HRESULT hr = MFCreateMediaType(&out_type);
    if (SUCCEEDED(hr)) {
        out_type->SetGUID(MF_MT_MAJOR_TYPE, MFMediaType_Video);
        out_type->SetGUID(MF_MT_SUBTYPE, MFVideoFormat_H264);
        out_type->SetUINT32(MF_MT_AVG_BITRATE, static_cast<UINT32>(bitrate > 0 ? bitrate : 4500000));
        out_type->SetUINT32(MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive);
        out_type->SetUINT32(MF_MT_MPEG2_PROFILE, eAVEncH264VProfile_Main);
        MFSetAttributeSize(out_type, MF_MT_FRAME_SIZE, static_cast<UINT32>(width), static_cast<UINT32>(height));
        MFSetAttributeRatio(out_type, MF_MT_FRAME_RATE, static_cast<UINT32>(enc->fps), 1);
        MFSetAttributeRatio(out_type, MF_MT_PIXEL_ASPECT_RATIO, 1, 1);
        hr = enc->mft->SetOutputType(0, out_type, 0);
        out_type->Release();
    }

    IMFMediaType *in_type = nullptr;
    if (SUCCEEDED(hr)) {
        hr = MFCreateMediaType(&in_type);
        if (SUCCEEDED(hr)) {
            in_type->SetGUID(MF_MT_MAJOR_TYPE, MFMediaType_Video);
            in_type->SetGUID(MF_MT_SUBTYPE, MFVideoFormat_NV12);
            in_type->SetUINT32(MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive);
            MFSetAttributeSize(in_type, MF_MT_FRAME_SIZE, static_cast<UINT32>(width), static_cast<UINT32>(height));
            MFSetAttributeRatio(in_type, MF_MT_FRAME_RATE, static_cast<UINT32>(enc->fps), 1);
            MFSetAttributeRatio(in_type, MF_MT_PIXEL_ASPECT_RATIO, 1, 1);
            hr = enc->mft->SetInputType(0, in_type, 0);
            in_type->Release();
        }
    }

    if (SUCCEEDED(hr)) {
        MFT_OUTPUT_STREAM_INFO osi = {};
        if (SUCCEEDED(enc->mft->GetOutputStreamInfo(0, &osi))) {
            enc->provides_samples =
                (osi.dwFlags & (MFT_OUTPUT_STREAM_PROVIDES_SAMPLES | MFT_OUTPUT_STREAM_CAN_PROVIDE_SAMPLES)) != 0;
            DWORD out_cap = osi.cbSize > (512 * 1024) ? osi.cbSize : (512 * 1024);
            if (!enc->provides_samples) {
                MFCreateSample(&enc->out_sample);
                MFCreateMemoryBuffer(out_cap, &enc->out_buf);
                if (enc->out_sample && enc->out_buf) {
                    enc->out_sample->AddBuffer(enc->out_buf);
                }
            }
        }
        const DWORD nv12_bytes = static_cast<DWORD>(width * height * 3 / 2);
        hr = MFCreateSample(&enc->in_sample);
        if (SUCCEEDED(hr)) {
            hr = MFCreateMemoryBuffer(nv12_bytes, &enc->in_buf);
        }
        if (SUCCEEDED(hr)) {
            hr = enc->in_sample->AddBuffer(enc->in_buf);
        }
    }

    if (SUCCEEDED(hr)) {
        enc->mft->ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0);
        enc->mft->ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0);
        return enc;
    }

    if (enc->in_buf) enc->in_buf->Release();
    if (enc->in_sample) enc->in_sample->Release();
    if (enc->out_buf) enc->out_buf->Release();
    if (enc->out_sample) enc->out_sample->Release();
    if (enc->mft) enc->mft->Release();
    MFShutdown();
    if (enc->com_inited) CoUninitialize();
    delete enc;
    return nullptr;
}

int amuseic_hw_h264_encode_frame(
    void *handle,
    const uint8_t *rgba,
    size_t len,
    int64_t pts_us) {
    auto *enc = static_cast<WinH264Enc *>(handle);
    if (!enc || !enc->mft || !enc->in_sample || !enc->in_buf || !rgba) {
        return -1;
    }
    const size_t expected = static_cast<size_t>(enc->width) * static_cast<size_t>(enc->height) * 4;
    if (len < expected) {
        return -1;
    }

    BYTE *dst = nullptr;
    const DWORD nv12_bytes = static_cast<DWORD>(enc->width * enc->height * 3 / 2);
    if (FAILED(enc->in_buf->Lock(&dst, nullptr, nullptr)) || !dst) {
        return -1;
    }
    rgba_to_nv12(rgba, dst, enc->width, enc->height);
    enc->in_buf->Unlock();
    enc->in_buf->SetCurrentLength(nv12_bytes);

    enc->in_sample->SetSampleTime(pts_us * 10);
    enc->in_sample->SetSampleDuration(10000000LL / enc->fps);

    HRESULT hr = enc->mft->ProcessInput(0, enc->in_sample, 0);
    if (FAILED(hr) && hr != MF_E_NOTACCEPTING) {
        return -1;
    }

    for (;;) {
        MFT_OUTPUT_DATA_BUFFER odb = {};
        odb.dwStreamID = 0;
        odb.pSample = enc->provides_samples ? nullptr : enc->out_sample;
        if (enc->out_buf && !enc->provides_samples) {
            enc->out_buf->SetCurrentLength(0);
        }
        DWORD status = 0;
        HRESULT ohr = enc->mft->ProcessOutput(0, 1, &odb, &status);
        if (odb.pEvents) {
            odb.pEvents->Release();
        }
        if (ohr == MF_E_TRANSFORM_NEED_MORE_INPUT) {
            break;
        }
        if (FAILED(ohr)) {
            if (enc->provides_samples && odb.pSample) {
                odb.pSample->Release();
            }
            break;
        }
        IMFSample *sample = odb.pSample;
        if (sample) {
            IMFMediaBuffer *mbuf = nullptr;
            if (SUCCEEDED(sample->ConvertToContiguousBuffer(&mbuf)) && mbuf) {
                BYTE *ptr = nullptr;
                DWORD cur_len = 0;
                if (SUCCEEDED(mbuf->Lock(&ptr, nullptr, &cur_len)) && ptr && cur_len > 0 && enc->cb) {
                    UINT32 clean = 0;
                    sample->GetUINT32(MFSampleExtension_CleanPoint, &clean);
                    LONGLONG st = pts_us * 10;
                    sample->GetSampleTime(&st);
                    enc->cb(enc->userdata, ptr, cur_len, clean != 0, st / 10);
                    mbuf->Unlock();
                }
                mbuf->Release();
            }
            if (enc->provides_samples) {
                sample->Release();
            }
        }
    }
    return 0;
}

void amuseic_hw_h264_destroy(void *handle) {
    auto *enc = static_cast<WinH264Enc *>(handle);
    if (!enc) {
        return;
    }
    if (enc->mft) {
        enc->mft->ProcessMessage(MFT_MESSAGE_NOTIFY_END_OF_STREAM, 0);
        enc->mft->ProcessMessage(MFT_MESSAGE_COMMAND_DRAIN, 0);
        enc->mft->Release();
    }
    if (enc->in_buf) enc->in_buf->Release();
    if (enc->in_sample) enc->in_sample->Release();
    if (enc->out_buf) enc->out_buf->Release();
    if (enc->out_sample) enc->out_sample->Release();
    if (enc->mf_started) MFShutdown();
    if (enc->com_inited) CoUninitialize();
    delete enc;
}

struct WinAacEnc {
    IMFTransform *mft = nullptr;
    IMFSample *in_sample = nullptr;
    IMFMediaBuffer *in_buf = nullptr;
    IMFSample *out_sample = nullptr;
    IMFMediaBuffer *out_buf = nullptr;
    bool provides_samples = false;
    bool mf_started = false;
    bool com_inited = false;
    int64_t sample_index = 0;
};

static IMFTransform *create_aac_mft() {
    MFT_REGISTER_TYPE_INFO out_info = {MFMediaType_Audio, MFAudioFormat_AAC};
    IMFActivate **activates = nullptr;
    UINT32 count = 0;
    HRESULT hr = MFTEnumEx(
        MFT_CATEGORY_AUDIO_ENCODER,
        MFT_ENUM_FLAG_SYNCMFT | MFT_ENUM_FLAG_LOCALMFT | MFT_ENUM_FLAG_SORTANDFILTER,
        nullptr,
        &out_info,
        &activates,
        &count);
    if (FAILED(hr) || count == 0 || !activates) {
        return nullptr;
    }
    IMFTransform *picked = nullptr;
    for (UINT32 i = 0; i < count; ++i) {
        if (!picked) {
            activates[i]->ActivateObject(IID_PPV_ARGS(&picked));
        }
        activates[i]->Release();
    }
    CoTaskMemFree(activates);
    return picked;
}

void *amuseic_hw_aac_create(int bitrate) {
    auto *enc = new (std::nothrow) WinAacEnc();
    if (!enc) {
        return nullptr;
    }
    HRESULT co_hr = CoInitializeEx(nullptr, COINIT_MULTITHREADED);
    enc->com_inited = SUCCEEDED(co_hr);
    if (FAILED(MFStartup(MF_VERSION, MFSTARTUP_LITE))) {
        if (enc->com_inited) CoUninitialize();
        delete enc;
        return nullptr;
    }
    enc->mf_started = true;

    enc->mft = create_aac_mft();
    if (!enc->mft) {
        MFShutdown();
        if (enc->com_inited) CoUninitialize();
        delete enc;
        return nullptr;
    }

    IMFMediaType *in_type = nullptr;
    HRESULT hr = MFCreateMediaType(&in_type);
    if (SUCCEEDED(hr)) {
        in_type->SetGUID(MF_MT_MAJOR_TYPE, MFMediaType_Audio);
        in_type->SetGUID(MF_MT_SUBTYPE, MFAudioFormat_PCM);
        in_type->SetUINT32(MF_MT_AUDIO_BITS_PER_SAMPLE, 16);
        in_type->SetUINT32(MF_MT_AUDIO_SAMPLES_PER_SECOND, 48000);
        in_type->SetUINT32(MF_MT_AUDIO_NUM_CHANNELS, 2);
        in_type->SetUINT32(MF_MT_AUDIO_BLOCK_ALIGNMENT, 4);
        in_type->SetUINT32(MF_MT_AUDIO_AVG_BYTES_PER_SECOND, 48000 * 4);
        hr = enc->mft->SetInputType(0, in_type, 0);
        in_type->Release();
    }

    IMFMediaType *out_type = nullptr;
    if (SUCCEEDED(hr)) {
        hr = MFCreateMediaType(&out_type);
        if (SUCCEEDED(hr)) {
            UINT32 bps = static_cast<UINT32>((bitrate > 0 ? bitrate : 160000) / 8);
            out_type->SetGUID(MF_MT_MAJOR_TYPE, MFMediaType_Audio);
            out_type->SetGUID(MF_MT_SUBTYPE, MFAudioFormat_AAC);
            out_type->SetUINT32(MF_MT_AUDIO_BITS_PER_SAMPLE, 16);
            out_type->SetUINT32(MF_MT_AUDIO_SAMPLES_PER_SECOND, 48000);
            out_type->SetUINT32(MF_MT_AUDIO_NUM_CHANNELS, 2);
            out_type->SetUINT32(MF_MT_AUDIO_AVG_BYTES_PER_SECOND, bps);
            out_type->SetUINT32(MF_MT_AAC_PAYLOAD_TYPE, 0);
            out_type->SetUINT32(MF_MT_AAC_AUDIO_PROFILE_LEVEL_INDICATION, 0x29);
            hr = enc->mft->SetOutputType(0, out_type, 0);
            out_type->Release();
        }
    }

    if (SUCCEEDED(hr)) {
        MFT_OUTPUT_STREAM_INFO osi = {};
        if (SUCCEEDED(enc->mft->GetOutputStreamInfo(0, &osi))) {
            enc->provides_samples =
                (osi.dwFlags & (MFT_OUTPUT_STREAM_PROVIDES_SAMPLES | MFT_OUTPUT_STREAM_CAN_PROVIDE_SAMPLES)) != 0;
            if (!enc->provides_samples) {
                MFCreateSample(&enc->out_sample);
                MFCreateMemoryBuffer(osi.cbSize > 8192 ? osi.cbSize : 8192, &enc->out_buf);
                if (enc->out_sample && enc->out_buf) {
                    enc->out_sample->AddBuffer(enc->out_buf);
                }
            }
        }
        hr = MFCreateSample(&enc->in_sample);
        if (SUCCEEDED(hr)) {
            hr = MFCreateMemoryBuffer(4096, &enc->in_buf);
        }
        if (SUCCEEDED(hr)) {
            hr = enc->in_sample->AddBuffer(enc->in_buf);
        }
    }

    if (SUCCEEDED(hr)) {
        enc->mft->ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0);
        enc->mft->ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0);
        return enc;
    }

    if (enc->in_buf) enc->in_buf->Release();
    if (enc->in_sample) enc->in_sample->Release();
    if (enc->out_buf) enc->out_buf->Release();
    if (enc->out_sample) enc->out_sample->Release();
    if (enc->mft) enc->mft->Release();
    MFShutdown();
    if (enc->com_inited) CoUninitialize();
    delete enc;
    return nullptr;
}

int32_t amuseic_hw_aac_encode_1024(
    void *handle,
    const int16_t *pcm_1024_stereo,
    uint8_t *out_buf,
    uint32_t out_cap) {
    auto *enc = static_cast<WinAacEnc *>(handle);
    if (!enc || !enc->mft || !enc->in_sample || !enc->in_buf || !pcm_1024_stereo || !out_buf || out_cap == 0) {
        return -1;
    }

    BYTE *dst = nullptr;
    if (FAILED(enc->in_buf->Lock(&dst, nullptr, nullptr)) || !dst) {
        return -1;
    }
    std::memcpy(dst, pcm_1024_stereo, 4096);
    enc->in_buf->Unlock();
    enc->in_buf->SetCurrentLength(4096);

    const LONGLONG pts_hns = (enc->sample_index * 10000000LL) / 48000LL;
    const LONGLONG dur_hns = (1024LL * 10000000LL) / 48000LL;
    enc->sample_index += 1024;
    enc->in_sample->SetSampleTime(pts_hns);
    enc->in_sample->SetSampleDuration(dur_hns);

    HRESULT hr = enc->mft->ProcessInput(0, enc->in_sample, 0);
    if (FAILED(hr) && hr != MF_E_NOTACCEPTING) {
        return -1;
    }

    MFT_OUTPUT_DATA_BUFFER odb = {};
    odb.dwStreamID = 0;
    odb.pSample = enc->provides_samples ? nullptr : enc->out_sample;
    if (enc->out_buf && !enc->provides_samples) {
        enc->out_buf->SetCurrentLength(0);
    }
    DWORD status = 0;
    HRESULT ohr = enc->mft->ProcessOutput(0, 1, &odb, &status);
    if (odb.pEvents) {
        odb.pEvents->Release();
    }
    if (FAILED(ohr) || !odb.pSample) {
        if (enc->provides_samples && odb.pSample) {
            odb.pSample->Release();
        }
        return 0;
    }

    int32_t copied = 0;
    IMFMediaBuffer *mbuf = nullptr;
    if (SUCCEEDED(odb.pSample->ConvertToContiguousBuffer(&mbuf)) && mbuf) {
        BYTE *ptr = nullptr;
        DWORD cur_len = 0;
        if (SUCCEEDED(mbuf->Lock(&ptr, nullptr, &cur_len)) && ptr && cur_len > 0) {
            const uint32_t n = cur_len < out_cap ? cur_len : out_cap;
            std::memcpy(out_buf, ptr, n);
            copied = static_cast<int32_t>(n);
            mbuf->Unlock();
        }
        mbuf->Release();
    }
    if (enc->provides_samples) {
        odb.pSample->Release();
    }
    return copied;
}

void amuseic_hw_aac_destroy(void *handle) {
    auto *enc = static_cast<WinAacEnc *>(handle);
    if (!enc) {
        return;
    }
    if (enc->mft) {
        enc->mft->ProcessMessage(MFT_MESSAGE_NOTIFY_END_OF_STREAM, 0);
        enc->mft->Release();
    }
    if (enc->in_buf) enc->in_buf->Release();
    if (enc->in_sample) enc->in_sample->Release();
    if (enc->out_buf) enc->out_buf->Release();
    if (enc->out_sample) enc->out_sample->Release();
    if (enc->mf_started) MFShutdown();
    if (enc->com_inited) CoUninitialize();
    delete enc;
}

}

#endif
