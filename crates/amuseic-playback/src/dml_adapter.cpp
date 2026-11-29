#ifdef _WIN32
#include <windows.h>
#include <dxgi.h>
#include <cstdint>
#include <cstring>

extern "C" int32_t amuseic_best_dml_adapter(char *name_buf, size_t name_len) {
    if (name_buf && name_len > 0) {
        name_buf[0] = '\0';
    }

    IDXGIFactory1 *factory = nullptr;
    if (FAILED(CreateDXGIFactory1(__uuidof(IDXGIFactory1), reinterpret_cast<void **>(&factory))) || !factory) {
        return 0;
    }

    int32_t best_idx = 0;
    bool found = false;
    SIZE_T best_vram = 0;
    SIZE_T best_shared = 0;
    WCHAR best_desc[128] = {};

    for (UINT i = 0;; ++i) {
        IDXGIAdapter1 *adapter = nullptr;
        HRESULT hr = factory->EnumAdapters1(i, &adapter);
        if (hr == DXGI_ERROR_NOT_FOUND || !adapter) {
            break;
        }
        if (SUCCEEDED(hr)) {
            DXGI_ADAPTER_DESC1 desc = {};
            if (SUCCEEDED(adapter->GetDesc1(&desc))) {
                if ((desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE) == 0) {
                    const bool better = !found
                        || desc.DedicatedVideoMemory > best_vram
                        || (desc.DedicatedVideoMemory == best_vram && desc.SharedSystemMemory > best_shared);
                    if (better) {
                        found = true;
                        best_idx = static_cast<int32_t>(i);
                        best_vram = desc.DedicatedVideoMemory;
                        best_shared = desc.SharedSystemMemory;
                        std::memcpy(best_desc, desc.Description, sizeof(best_desc));
                    }
                }
            }
            adapter->Release();
        }
    }

    factory->Release();

    if (found && name_buf && name_len > 1) {
        int written = WideCharToMultiByte(
            CP_UTF8,
            0,
            best_desc,
            -1,
            name_buf,
            static_cast<int>(name_len),
            nullptr,
            nullptr
        );
        if (written <= 0) {
            name_buf[0] = '\0';
        }
    }

    return best_idx;
}
#endif
