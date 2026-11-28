#include "macos_window.h"

#include <QtCore/QCoreApplication>
#include <QtCore/QLocale>
#include <QtGui/QGuiApplication>
#include <QtGui/QIcon>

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

    QIcon appIcon(QStringLiteral(":/icons/app-icon-macos.svg"));
    if (appIcon.isNull()) {
        appIcon = QIcon(QStringLiteral(":/icons/app-icon.svg"));
    }
    if (!appIcon.isNull()) {
        QGuiApplication::setWindowIcon(appIcon);
    }
}

void amuseic_configure_macos_windows() {
    amuseic_apply_app_metadata();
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
