#pragma once

#include <QtCore/QString>
#include <cstdint>

void amuseic_configure_macos_windows();

void amuseic_set_keep_awake(bool enabled);

// Sets native drag strip `index` (0 or 1) to a window-space rect; zero size hides it.
void amuseic_set_window_drag_strip(int32_t index, double x, double y, double width, double height);

void amuseic_set_cast_keep_awake(bool enabled);

QString amuseic_preferred_language();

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
);
