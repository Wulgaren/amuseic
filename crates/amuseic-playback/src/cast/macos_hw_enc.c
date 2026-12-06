#ifdef __APPLE__

#include <AudioToolbox/AudioToolbox.h>
#include <CoreFoundation/CoreFoundation.h>
#include <CoreMedia/CoreMedia.h>
#include <CoreVideo/CoreVideo.h>
#include <VideoToolbox/VideoToolbox.h>

#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

extern void *objc_autoreleasePoolPush(void);
extern void objc_autoreleasePoolPop(void *pool);

typedef void (*AmuseicH264Callback)(
    void *userdata,
    const uint8_t *data,
    size_t len,
    bool is_key,
    int64_t pts_us);

typedef struct {
    VTCompressionSessionRef session;
    CVPixelBufferPoolRef fallback_pool;
    int width;
    int height;
    int fps;
    AmuseicH264Callback cb;
    void *userdata;
    uint8_t *annexb_buf;
    size_t annexb_cap;
} MacosH264Enc;

static void ensure_annexb_cap(MacosH264Enc *enc, size_t needed) {
    if (needed <= enc->annexb_cap) {
        return;
    }
    size_t next_cap = enc->annexb_cap ? enc->annexb_cap : (256 * 1024);
    while (next_cap < needed) {
        next_cap *= 2;
    }
    uint8_t *p = (uint8_t *)realloc(enc->annexb_buf, next_cap);
    if (p) {
        enc->annexb_buf = p;
        enc->annexb_cap = next_cap;
    }
}

static CFDictionaryRef create_pixel_buffer_attrs(int width, int height) {
    int32_t pix_fmt = kCVPixelFormatType_32BGRA;
    CFNumberRef cf_fmt = CFNumberCreate(NULL, kCFNumberSInt32Type, &pix_fmt);
    CFNumberRef cf_w = CFNumberCreate(NULL, kCFNumberIntType, &width);
    CFNumberRef cf_h = CFNumberCreate(NULL, kCFNumberIntType, &height);
    CFDictionaryRef empty_io = CFDictionaryCreate(
        NULL,
        NULL,
        NULL,
        0,
        &kCFTypeDictionaryKeyCallBacks,
        &kCFTypeDictionaryValueCallBacks);

    const void *keys[4] = {
        kCVPixelBufferPixelFormatTypeKey,
        kCVPixelBufferWidthKey,
        kCVPixelBufferHeightKey,
        kCVPixelBufferIOSurfacePropertiesKey,
    };
    const void *vals[4] = {cf_fmt, cf_w, cf_h, empty_io};
    CFDictionaryRef attrs = CFDictionaryCreate(
        NULL,
        keys,
        vals,
        4,
        &kCFTypeDictionaryKeyCallBacks,
        &kCFTypeDictionaryValueCallBacks);

    CFRelease(cf_fmt);
    CFRelease(cf_w);
    CFRelease(cf_h);
    CFRelease(empty_io);
    return attrs;
}

static void vt_output_callback(
    void *outputCallbackRefCon,
    void *sourceFrameRefCon,
    OSStatus status,
    VTEncodeInfoFlags infoFlags,
    CMSampleBufferRef sampleBuffer) {
    (void)sourceFrameRefCon;
    (void)infoFlags;
    void *arp = objc_autoreleasePoolPush();

    MacosH264Enc *enc = (MacosH264Enc *)outputCallbackRefCon;
    if (!enc || !enc->cb || status != noErr || !sampleBuffer || !CMSampleBufferDataIsReady(sampleBuffer)) {
        objc_autoreleasePoolPop(arp);
        return;
    }

    bool is_key = true;
    CFArrayRef attachments = CMSampleBufferGetSampleAttachmentsArray(sampleBuffer, false);
    if (attachments && CFArrayGetCount(attachments) > 0) {
        CFDictionaryRef dict = (CFDictionaryRef)CFArrayGetValueAtIndex(attachments, 0);
        if (dict && CFDictionaryContainsKey(dict, kCMSampleAttachmentKey_NotSync)) {
            is_key = false;
        }
    }

    static const uint8_t start_code[4] = {0, 0, 0, 1};
    size_t out_len = 0;

    if (is_key) {
        CMFormatDescriptionRef fmt = CMSampleBufferGetFormatDescription(sampleBuffer);
        if (fmt) {
            const uint8_t *sps = NULL;
            size_t sps_len = 0;
            const uint8_t *pps = NULL;
            size_t pps_len = 0;
            if (CMVideoFormatDescriptionGetH264ParameterSetAtIndex(fmt, 0, &sps, &sps_len, NULL, NULL) == noErr &&
                CMVideoFormatDescriptionGetH264ParameterSetAtIndex(fmt, 1, &pps, &pps_len, NULL, NULL) == noErr &&
                sps && pps) {
                ensure_annexb_cap(enc, out_len + 4 + sps_len + 4 + pps_len);
                if (enc->annexb_buf) {
                    memcpy(enc->annexb_buf + out_len, start_code, 4);
                    out_len += 4;
                    memcpy(enc->annexb_buf + out_len, sps, sps_len);
                    out_len += sps_len;
                    memcpy(enc->annexb_buf + out_len, start_code, 4);
                    out_len += 4;
                    memcpy(enc->annexb_buf + out_len, pps, pps_len);
                    out_len += pps_len;
                }
            }
        }
    }

    CMBlockBufferRef block = CMSampleBufferGetDataBuffer(sampleBuffer);
    if (!block) {
        objc_autoreleasePoolPop(arp);
        return;
    }
    size_t total_len = 0;
    char *data_ptr = NULL;
    if (CMBlockBufferGetDataPointer(block, 0, NULL, &total_len, &data_ptr) != noErr || !data_ptr) {
        objc_autoreleasePoolPop(arp);
        return;
    }

    size_t offset = 0;
    while (offset + 4 <= total_len) {
        uint32_t nal_len = ((uint32_t)(uint8_t)data_ptr[offset] << 24) |
                           ((uint32_t)(uint8_t)data_ptr[offset + 1] << 16) |
                           ((uint32_t)(uint8_t)data_ptr[offset + 2] << 8) |
                           ((uint32_t)(uint8_t)data_ptr[offset + 3]);
        offset += 4;
        if (nal_len == 0 || offset + nal_len > total_len) {
            break;
        }
        ensure_annexb_cap(enc, out_len + 4 + nal_len);
        if (!enc->annexb_buf) {
            objc_autoreleasePoolPop(arp);
            return;
        }
        memcpy(enc->annexb_buf + out_len, start_code, 4);
        out_len += 4;
        memcpy(enc->annexb_buf + out_len, data_ptr + offset, nal_len);
        out_len += nal_len;
        offset += nal_len;
    }

    if (out_len > 0) {
        CMTime pts = CMSampleBufferGetPresentationTimeStamp(sampleBuffer);
        int64_t pts_us = (pts.timescale > 0) ? (pts.value * 1000000LL / pts.timescale) : 0;
        enc->cb(enc->userdata, enc->annexb_buf, out_len, is_key, pts_us);
    }

    objc_autoreleasePoolPop(arp);
}

void *amuseic_hw_h264_create(
    int width,
    int height,
    int fps,
    int bitrate,
    AmuseicH264Callback cb,
    void *userdata) {
    void *arp = objc_autoreleasePoolPush();

    MacosH264Enc *enc = (MacosH264Enc *)calloc(1, sizeof(MacosH264Enc));
    if (!enc) {
        objc_autoreleasePoolPop(arp);
        return NULL;
    }
    enc->width = width;
    enc->height = height;
    enc->fps = fps > 0 ? fps : 30;
    enc->cb = cb;
    enc->userdata = userdata;

    CFDictionaryRef src_attrs = create_pixel_buffer_attrs(width, height);
    OSStatus st = VTCompressionSessionCreate(
        NULL,
        width,
        height,
        kCMVideoCodecType_H264,
        NULL,
        src_attrs,
        NULL,
        vt_output_callback,
        enc,
        &enc->session);
    if (st != noErr || !enc->session) {
        if (src_attrs) {
            CFRelease(src_attrs);
        }
        free(enc);
        objc_autoreleasePoolPop(arp);
        return NULL;
    }

    VTSessionSetProperty(enc->session, kVTCompressionPropertyKey_RealTime, kCFBooleanTrue);
    VTSessionSetProperty(enc->session, kVTCompressionPropertyKey_AllowFrameReordering, kCFBooleanFalse);
    VTSessionSetProperty(enc->session, kVTCompressionPropertyKey_ProfileLevel, kVTProfileLevel_H264_High_AutoLevel);
    VTSessionSetProperty(enc->session, kVTCompressionPropertyKey_H264EntropyMode, kVTH264EntropyMode_CABAC);

    CFNumberRef br = CFNumberCreate(NULL, kCFNumberIntType, &bitrate);
    VTSessionSetProperty(enc->session, kVTCompressionPropertyKey_AverageBitRate, br);
    CFRelease(br);

    int64_t limit_bytes = ((int64_t)bitrate / 8) * 12 / 10;
    double limit_secs = 1.0;
    CFNumberRef cf_lim_b = CFNumberCreate(NULL, kCFNumberSInt64Type, &limit_bytes);
    CFNumberRef cf_lim_s = CFNumberCreate(NULL, kCFNumberDoubleType, &limit_secs);
    const void *drl_vals[2] = {cf_lim_b, cf_lim_s};
    CFArrayRef drl = CFArrayCreate(NULL, drl_vals, 2, &kCFTypeArrayCallBacks);
    VTSessionSetProperty(enc->session, kVTCompressionPropertyKey_DataRateLimits, drl);
    CFRelease(drl);
    CFRelease(cf_lim_b);
    CFRelease(cf_lim_s);

    int max_kf = enc->fps * 4;
    CFNumberRef kf = CFNumberCreate(NULL, kCFNumberIntType, &max_kf);
    VTSessionSetProperty(enc->session, kVTCompressionPropertyKey_MaxKeyFrameInterval, kf);
    CFRelease(kf);

    double kf_dur = 4.0;
    CFNumberRef kfd = CFNumberCreate(NULL, kCFNumberDoubleType, &kf_dur);
    VTSessionSetProperty(enc->session, kVTCompressionPropertyKey_MaxKeyFrameIntervalDuration, kfd);
    CFRelease(kfd);

    CFNumberRef exp_fps = CFNumberCreate(NULL, kCFNumberIntType, &enc->fps);
    VTSessionSetProperty(enc->session, kVTCompressionPropertyKey_ExpectedFrameRate, exp_fps);
    CFRelease(exp_fps);

    int max_delay = 1;
    CFNumberRef mfd = CFNumberCreate(NULL, kCFNumberIntType, &max_delay);
    VTSessionSetProperty(enc->session, kVTCompressionPropertyKey_MaxFrameDelayCount, mfd);
    CFRelease(mfd);

    VTCompressionSessionPrepareToEncodeFrames(enc->session);

    if (!VTCompressionSessionGetPixelBufferPool(enc->session)) {
        CVPixelBufferPoolCreate(NULL, NULL, src_attrs, &enc->fallback_pool);
    }
    if (src_attrs) {
        CFRelease(src_attrs);
    }

    objc_autoreleasePoolPop(arp);
    return enc;
}

int amuseic_hw_h264_encode_frame(
    void *handle,
    const uint8_t *rgba,
    size_t len,
    int64_t pts_us) {
    MacosH264Enc *enc = (MacosH264Enc *)handle;
    if (!enc || !enc->session || !rgba) {
        return -1;
    }
    const size_t expected = (size_t)enc->width * (size_t)enc->height * 4;
    if (len < expected) {
        return -1;
    }

    void *arp = objc_autoreleasePoolPush();

    CVPixelBufferPoolRef pool = VTCompressionSessionGetPixelBufferPool(enc->session);
    if (!pool) {
        pool = enc->fallback_pool;
    }
    if (!pool) {
        objc_autoreleasePoolPop(arp);
        return -1;
    }

    CVPixelBufferRef pb = NULL;
    CVReturn cvr = CVPixelBufferPoolCreatePixelBuffer(NULL, pool, &pb);
    if (cvr != kCVReturnSuccess || !pb) {
        objc_autoreleasePoolPop(arp);
        return -1;
    }

    CVPixelBufferLockBaseAddress(pb, 0);
    uint8_t *dst_base = (uint8_t *)CVPixelBufferGetBaseAddress(pb);
    size_t dst_stride = CVPixelBufferGetBytesPerRow(pb);
    size_t src_stride = (size_t)enc->width * 4;

    if (dst_base) {
        if (dst_stride == src_stride) {
            memcpy(dst_base, rgba, expected);
        } else {
            for (int y = 0; y < enc->height; ++y) {
                memcpy(dst_base + (size_t)y * dst_stride, rgba + (size_t)y * src_stride, src_stride);
            }
        }
    }
    CVPixelBufferUnlockBaseAddress(pb, 0);

    CMTime pts = CMTimeMake(pts_us, 1000000);
    CMTime dur = CMTimeMake(1000000 / enc->fps, 1000000);
    OSStatus st = VTCompressionSessionEncodeFrame(
        enc->session,
        pb,
        pts,
        dur,
        NULL,
        NULL,
        NULL);
    CVPixelBufferRelease(pb);

    objc_autoreleasePoolPop(arp);
    return (st == noErr) ? 0 : -1;
}

void amuseic_hw_h264_destroy(void *handle) {
    MacosH264Enc *enc = (MacosH264Enc *)handle;
    if (!enc) {
        return;
    }
    void *arp = objc_autoreleasePoolPush();
    if (enc->session) {
        VTCompressionSessionCompleteFrames(enc->session, kCMTimeInvalid);
        VTCompressionSessionInvalidate(enc->session);
        CFRelease(enc->session);
    }
    if (enc->fallback_pool) {
        CVPixelBufferPoolFlush(enc->fallback_pool, kCVPixelBufferPoolFlushExcessBuffers);
        CVPixelBufferPoolRelease(enc->fallback_pool);
    }
    free(enc->annexb_buf);
    free(enc);
    objc_autoreleasePoolPop(arp);
}

typedef struct {
    AudioConverterRef converter;
    const int16_t *cur_pcm;
    uint32_t cur_frames;
    bool consumed;
} MacosAacEnc;

static OSStatus aac_input_proc(
    AudioConverterRef inAudioConverter,
    UInt32 *ioNumberDataPackets,
    AudioBufferList *ioData,
    AudioStreamPacketDescription **outDataPacketDescription,
    void *inUserData) {
    (void)inAudioConverter;
    (void)outDataPacketDescription;
    MacosAacEnc *enc = (MacosAacEnc *)inUserData;
    if (!enc || enc->consumed || !enc->cur_pcm || enc->cur_frames == 0) {
        *ioNumberDataPackets = 0;
        return noErr;
    }
    uint32_t take = enc->cur_frames;
    if (*ioNumberDataPackets < take) {
        take = *ioNumberDataPackets;
    }
    ioData->mNumberBuffers = 1;
    ioData->mBuffers[0].mNumberChannels = 2;
    ioData->mBuffers[0].mData = (void *)enc->cur_pcm;
    ioData->mBuffers[0].mDataByteSize = take * 4;
    *ioNumberDataPackets = take;
    enc->consumed = true;
    return noErr;
}

void *amuseic_hw_aac_create(int bitrate) {
    void *arp = objc_autoreleasePoolPush();
    MacosAacEnc *enc = (MacosAacEnc *)calloc(1, sizeof(MacosAacEnc));
    if (!enc) {
        objc_autoreleasePoolPop(arp);
        return NULL;
    }

    AudioStreamBasicDescription in_desc;
    memset(&in_desc, 0, sizeof(in_desc));
    in_desc.mSampleRate = 48000.0;
    in_desc.mFormatID = kAudioFormatLinearPCM;
    in_desc.mFormatFlags = kLinearPCMFormatFlagIsSignedInteger | kLinearPCMFormatFlagIsPacked;
    in_desc.mBytesPerPacket = 4;
    in_desc.mFramesPerPacket = 1;
    in_desc.mBytesPerFrame = 4;
    in_desc.mChannelsPerFrame = 2;
    in_desc.mBitsPerChannel = 16;

    AudioStreamBasicDescription out_desc;
    memset(&out_desc, 0, sizeof(out_desc));
    out_desc.mSampleRate = 48000.0;
    out_desc.mFormatID = kAudioFormatMPEG4AAC;
    out_desc.mChannelsPerFrame = 2;
    out_desc.mFramesPerPacket = 1024;

    OSStatus st = AudioConverterNew(&in_desc, &out_desc, &enc->converter);
    if (st != noErr || !enc->converter) {
        free(enc);
        objc_autoreleasePoolPop(arp);
        return NULL;
    }

    UInt32 br = (UInt32)(bitrate > 0 ? bitrate : 160000);
    AudioConverterSetProperty(enc->converter, kAudioConverterEncodeBitRate, sizeof(br), &br);
    objc_autoreleasePoolPop(arp);
    return enc;
}

int32_t amuseic_hw_aac_encode_1024(
    void *handle,
    const int16_t *pcm_1024_stereo,
    uint8_t *out_buf,
    uint32_t out_cap) {
    MacosAacEnc *enc = (MacosAacEnc *)handle;
    if (!enc || !enc->converter || !pcm_1024_stereo || !out_buf || out_cap == 0) {
        return -1;
    }

    void *arp = objc_autoreleasePoolPush();

    enc->cur_pcm = pcm_1024_stereo;
    enc->cur_frames = 1024;
    enc->consumed = false;

    AudioBufferList out_list;
    out_list.mNumberBuffers = 1;
    out_list.mBuffers[0].mNumberChannels = 2;
    out_list.mBuffers[0].mData = out_buf;
    out_list.mBuffers[0].mDataByteSize = out_cap;

    UInt32 out_packets = 1;
    AudioStreamPacketDescription pkt_desc;
    memset(&pkt_desc, 0, sizeof(pkt_desc));

    OSStatus st = AudioConverterFillComplexBuffer(
        enc->converter,
        aac_input_proc,
        enc,
        &out_packets,
        &out_list,
        &pkt_desc);

    enc->cur_pcm = NULL;
    int32_t res = (st == noErr && out_packets > 0) ? (int32_t)out_list.mBuffers[0].mDataByteSize : 0;
    objc_autoreleasePoolPop(arp);
    return res;
}

void amuseic_hw_aac_destroy(void *handle) {
    MacosAacEnc *enc = (MacosAacEnc *)handle;
    if (!enc) {
        return;
    }
    void *arp = objc_autoreleasePoolPush();
    if (enc->converter) {
        AudioConverterDispose(enc->converter);
    }
    free(enc);
    objc_autoreleasePoolPop(arp);
}

#endif
