#include "macos_window.h"

#include <QtCore/QCoreApplication>
#include <QtCore/QLibrary>
#include <QtCore/QLocale>
#include <QtGui/QGuiApplication>
#include <QtGui/QStyleHints>
#include <QtGui/QWindow>

#ifdef _WIN32
#include <windows.h>
#endif

using AmuseicMenuActionCallback = void (*)(const char *);

extern "C" void amuseic_set_menu_action_callback(AmuseicMenuActionCallback cb) {
    (void)cb;
}

static void amuseic_apply_app_metadata() {
    static bool applied = false;
    if (applied) {
        return;
    }
    applied = true;

    QCoreApplication::setApplicationName(QStringLiteral("Amuseic"));
    QCoreApplication::setOrganizationName(QStringLiteral("Amuseic"));
    QCoreApplication::setOrganizationDomain(QStringLiteral("com.amuseic.app"));
    QCoreApplication::setApplicationVersion(QStringLiteral("0.1.0"));
    QGuiApplication::setApplicationDisplayName(QStringLiteral("Amuseic"));
    QGuiApplication::setDesktopFileName(QStringLiteral("com.amuseic.app"));
}

#ifdef _WIN32
static void amuseic_apply_windows_dwm() {
    using DwmSetWindowAttributeFn = HRESULT(WINAPI *)(HWND, DWORD, LPCVOID, DWORD);
    static DwmSetWindowAttributeFn setAttr = []() -> DwmSetWindowAttributeFn {
        QLibrary dwm(QStringLiteral("dwmapi"));
        return reinterpret_cast<DwmSetWindowAttributeFn>(dwm.resolve("DwmSetWindowAttribute"));
    }();
    if (!setAttr) {
        return;
    }

    const BOOL darkMode = (QGuiApplication::styleHints()
        && QGuiApplication::styleHints()->colorScheme() == Qt::ColorScheme::Dark)
        ? TRUE
        : FALSE;

    // 20 = DWMWA_USE_IMMERSIVE_DARK_MODE (Win10 20H1+ / Win11), 19 = pre-20H1 fallback
    constexpr DWORD kDwmwaUseImmersiveDarkMode = 20;
    constexpr DWORD kDwmwaUseImmersiveDarkModeBefore20H1 = 19;

    HINSTANCE hInst = GetModuleHandleW(nullptr);
    static HICON bigIcon = hInst
        ? static_cast<HICON>(LoadImageW(
              hInst,
              MAKEINTRESOURCEW(1),
              IMAGE_ICON,
              GetSystemMetrics(SM_CXICON),
              GetSystemMetrics(SM_CYICON),
              LR_DEFAULTCOLOR))
        : nullptr;
    static HICON smallIcon = hInst
        ? static_cast<HICON>(LoadImageW(
              hInst,
              MAKEINTRESOURCEW(1),
              IMAGE_ICON,
              GetSystemMetrics(SM_CXSMICON),
              GetSystemMetrics(SM_CYSMICON),
              LR_DEFAULTCOLOR))
        : nullptr;

    for (QWindow *win : QGuiApplication::topLevelWindows()) {
        if (!win) {
            continue;
        }
        const WId wid = win->winId();
        if (!wid) {
            continue;
        }
        HWND hwnd = reinterpret_cast<HWND>(wid);
        if (FAILED(setAttr(hwnd, kDwmwaUseImmersiveDarkMode, &darkMode, sizeof(darkMode)))) {
            setAttr(hwnd, kDwmwaUseImmersiveDarkModeBefore20H1, &darkMode, sizeof(darkMode));
        }
        if (bigIcon) {
            SendMessageW(hwnd, WM_SETICON, ICON_BIG, reinterpret_cast<LPARAM>(bigIcon));
        }
        if (smallIcon) {
            SendMessageW(hwnd, WM_SETICON, ICON_SMALL, reinterpret_cast<LPARAM>(smallIcon));
        }
    }
}
#endif

void amuseic_configure_macos_windows() {
    amuseic_apply_app_metadata();
#ifdef _WIN32
    amuseic_apply_windows_dwm();
#endif
}

void amuseic_update_macos_menu_state(
    bool has_track,
    bool is_playing,
    bool is_shuffled,
    int32_t repeat_mode,
    bool autoplay_enabled,
    bool is_muted,
    bool lyrics_open,
    bool queue_open,
    bool miniplayer_open,
    bool track_is_favorited,
    bool has_album,
    bool has_artist,
    bool can_go_back,
    bool can_go_forward,
    bool is_authenticated,
    const QString &user_display_name
) {
    (void)has_track;
    (void)is_playing;
    (void)is_shuffled;
    (void)repeat_mode;
    (void)autoplay_enabled;
    (void)is_muted;
    (void)lyrics_open;
    (void)queue_open;
    (void)miniplayer_open;
    (void)track_is_favorited;
    (void)has_album;
    (void)has_artist;
    (void)can_go_back;
    (void)can_go_forward;
    (void)is_authenticated;
    (void)user_display_name;
}

QString amuseic_preferred_language() {
    const QStringList langs = QLocale::system().uiLanguages();
    if (!langs.isEmpty() && !langs.first().trimmed().isEmpty()) {
        return langs.first().trimmed();
    }
    return QLocale::system().bcp47Name();
}
