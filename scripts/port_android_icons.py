#!/usr/bin/env python3
"""Properly convert Apple Music Android vector drawables (XML) to clean SVGs.

Features:
- Resolves `@color/*` (light & night separately), `@android:color/*`,
  `res/color/*.xml` ColorStateLists, `?attr/*`, and `@dimen/*`.
- Converts Android `<gradient>` drawables (`@drawable/_..._res_0x...`) into
  SVG `<linearGradient>` / `<radialGradient>` definitions in `<defs>`.
- Correctly scopes `<clip-path>` inside `<group>` to all subsequent siblings.
- Converts Android `#AARRGGBB` hex colors to SVG `#RRGGBB` + opacity.
- Normalizes monochrome tintable UI icons to `fill="#ffffff"` (for `SvgIcon`
  tinting) with a tight, centered square `viewBox` (matching `assets/icons/`),
  while preserving wide wordmarks' aspect ratio and full-bleed illustrations'
  original canvas `viewBox` and colors.
"""

from __future__ import annotations

import math
import os
import re
import shutil
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

ANDROID_NS = "{http://schemas.android.com/apk/res/android}"

THIRD_PARTY_PREFIXES = (
    "abc_",
    "mtrl_",
    "material_",
    "design_",
    "exo_",
    "media3_",
    "glance_",
    "ic_m3_",
    "ic_clock_",
    "ic_keyboard_",
    "ic_search_black",
    "ic_clear_black",
    "ic_call_",
    "ic_arrow_back_black",
    "fingerprint_",
    "btn_checkbox_",
    "btn_radio_",
    "ic_mr_",
    "ic_media_route",
    "ic_audiotrack",
    "ic_checked_checkbox",
    "ic_unchecked_checkbox",
    "ic_vol_type",
    "ic_tv_",
    "ic_speaker_",
    "ic_dialog_close",
    "ic_launcher",
    "ic_os_logo",
)

ANDROID_BUILTIN_COLORS = {
    "@android:color/white": "#ffffffff",
    "@android:color/black": "#ff000000",
    "@android:color/transparent": "#00000000",
}

TINTABLE_COLOR_REFS = {
    "@color/color_primary",
    "@color/label_color",
    "@color/label_color_dark",
    "@color/label_color_light",
    "@color/button_b_text_color",
    "@color/button_b_text_color_dark",
    "@color/button_b_text_color_light",
    "@color/key_color",
    "@color/white",
    "@color/black",
    "@android:color/white",
    "@android:color/black",
    "?attr/colorControlNormal",
    "?android:attr/colorControlNormal",
    "?attr/colorControlActivated",
    "?attr/colorOutline",
    "#000000",
    "#ff000000",
    "#ffffff",
    "#ffffffff",
    "#000",
    "#fff",
}

# Curated, semantically grouped icon mapping: Android drawable XML stem ->
# clean `category/name.svg` path inside `assets/icons/`.
CURATED_ICON_MAP: dict[str, str] = {
    # actions/
    "ic_actionsheet_add": "actions/add.svg",
    "ic_actionsheet_add_to_playlist": "actions/add-to-playlist.svg",
    "actionsheet_musicbadgeplus": "actions/add-music.svg",
    "actionsheet_calendarbadgeplus": "actions/add-to-calendar.svg",
    "playlistcollaboration_camera_coverart": "actions/camera.svg",
    "copylink": "actions/copy-link.svg",
    "ic_actionsheet_createstation": "actions/create-station.svg",
    "ic_actionsheet_download": "actions/download.svg",
    "playlist_button_pencil": "actions/edit.svg",
    "ic_arrow_outward_28": "actions/external-arrow.svg",
    "ic_actionsheet_favorite": "actions/favorite.svg",
    "ic_navbar_favorite_selected": "actions/favorite-filled.svg",
    "actionsheet_line4horizontal": "actions/filter.svg",
    "actionsheet_eyeslash": "actions/hide.svg",
    "actionsheet_info": "actions/info.svg",
    "ic_actionsheet_lyrics_sharing": "actions/lyrics-share.svg",
    "ic_actionsheet_more": "actions/more.svg",
    "toolbar_new_playlist": "actions/new-playlist.svg",
    "actionsheet_photo": "actions/photo.svg",
    "actionsheet_pin": "actions/pin.svg",
    "ic_actionsheet_add_to_queue": "actions/play-later.svg",
    "ic_actionsheet_playnext": "actions/play-next.svg",
    "playlistcollaboration_qrcode": "actions/qr-code.svg",
    "playlistedit_redo": "actions/redo.svg",
    "quickactions_refresh": "actions/refresh.svg",
    "action_sheet_remove_from_playlist": "actions/remove-from-playlist.svg",
    "actionsheet_remove_playlist": "actions/remove-playlist.svg",
    "playlist_editing_quickaction_reorder": "actions/reorder.svg",
    "ic_actionsheet_report": "actions/report.svg",
    "ic_actionsheet_schedule": "actions/schedule.svg",
    "actionsheet_selectall": "actions/select-all.svg",
    "ic_actionsheet_share": "actions/share.svg",
    "playlistcollaboration_sharelink": "actions/share-link.svg",
    "actionsheet_show_artist": "actions/show-artist.svg",
    "ic_actionsheet_sort": "actions/sort.svg",
    "ic_sparkles": "actions/sparkles.svg",
    "action_sheet_suggest_less": "actions/suggest-less.svg",
    "action_sheet_thumbsdown_filled": "actions/suggest-less-filled.svg",
    "actionsheet_textquote": "actions/quote.svg",
    "ic_swipe_delete": "actions/trash.svg",
    "playlistedit_undo": "actions/undo.svg",
    "ic_actionsheet_unfavorite": "actions/unfavorite.svg",
    "actionsheet_pinslash": "actions/unpin.svg",
    # badges/
    "ic_disclosure_appledigitalmasters": "badges/digital-master.svg",
    "ic_nowplaying_dolby_atmos": "badges/dolby-atmos.svg",
    "ic_explicit_badge_widget": "badges/explicit.svg",
    "ic_nowplaying_lossless": "badges/lossless.svg",
    "ic_track_popular": "badges/popular.svg",
    # brand/
    "apple_intelligence": "brand/apple-intelligence.svg",
    "apple_logo": "brand/apple-mark.svg",
    "apple_music_wordmark": "brand/apple-music-logo.svg",
    "ic_navbar_classical": "brand/classical.svg",
    "app_icon_music_note_cropped_tight": "brand/music-note.svg",
    # library/
    "ic_library_link_icon_album": "library/albums.svg",
    "ic_library_link_icon_artists": "library/artists.svg",
    "ic_library_link_icon_compilations": "library/compilations.svg",
    "ic_library_link_icon_composers": "library/composers.svg",
    "ic_library_link_icon_downloads": "library/downloads.svg",
    "ic_library_link_icon_genres": "library/genres.svg",
    "ic_library_link_icon_madeforyou": "library/made-for-you.svg",
    "ic_library_link_icon_music_videos": "library/music-videos.svg",
    "ic_library_link_icon_playlists": "library/playlists.svg",
    "ic_library_link_icon_recentlyadded": "library/recently-added.svg",
    "ic_library_link_icon_songs": "library/songs.svg",
    "ic_library_link_icon_tv_movies": "library/tv-movies.svg",
    # nav/
    "ic_person_crop_circle_regular": "nav/account.svg",
    "actionsheet_ticket": "nav/concerts.svg",
    "ic_uitabbar_listennow": "nav/home.svg",
    "ic_uitabbar_library": "nav/library.svg",
    "ic_uitabbar_browse": "nav/new.svg",
    "ic_uitabbar_radio": "nav/radio.svg",
    "ic_search_magnifyingglass": "nav/search.svg",
    # placeholders/
    "ic_missingartwork_artist3_4_dark": "placeholders/artist.svg",
    "ic_missingartwork_folder3_4_dark": "placeholders/folder.svg",
    "ic_missingartwork_gear3_4_dark": "placeholders/gear.svg",
    "ic_missingartwork_movie3_4_dark": "placeholders/movie.svg",
    "ic_missingartwork_music3_4_dark": "placeholders/music.svg",
    "ic_missingartwork_musicvideo3_4_dark": "placeholders/music-video.svg",
    "ic_missingartwork_people3_4_dark": "placeholders/people.svg",
    "ic_missingartwork_playlist3_4_dark": "placeholders/playlist.svg",
    "ic_missingartwork_smartplaylist3_4_dark": "placeholders/smart-playlist.svg",
    # player/
    "ic_nowplaying_autoplay_no_padding": "player/autoplay.svg",
    "ic_nowplaying_autoplay_on": "player/autoplay-on.svg",
    "ic_nowplaying_fullscreen_cast": "player/cast.svg",
    "ic_nowplaying_fullscreen_cast_on": "player/cast-connected.svg",
    "ic_player_exit": "player/exit.svg",
    "ic_nowplaying_favorited": "player/favorite-on.svg",
    "ic_nowplaying_lyrics": "player/lyrics.svg",
    "ic_nowplaying_fforward": "player/next.svg",
    "ic_nowplaying_pause": "player/pause.svg",
    "ic_nowplaying_play": "player/play.svg",
    "ic_nowplaying_rewind": "player/previous.svg",
    "ic_nowplaying_queue": "player/queue.svg",
    "ic_nowplaying_repeat": "player/repeat.svg",
    "ic_nowplaying_repeatone": "player/repeat-one.svg",
    "ic_nowplaying_back30": "player/seek-back-30.svg",
    "ic_nowplaying_forward30": "player/seek-forward-30.svg",
    "ic_nowplaying_shuffle": "player/shuffle.svg",
    "ic_nowplaying_vocal": "player/sing.svg",
    "ic_nowplaying_sleeptimer": "player/sleep-timer.svg",
    "ic_nowplaying_stop": "player/stop.svg",
    "ic_video_player_subtitles": "player/subtitles.svg",
    "ic_navbar_translate_24x24": "player/translate.svg",
    "ic_nowplaying_translate_on": "player/translate-on.svg",
    "ic_video_player_volume_full": "player/volume.svg",
    "ic_video_player_volume_low": "player/volume-low.svg",
    "ic_video_player_volume_medium": "player/volume-medium.svg",
    "ic_video_player_volume_muted": "player/volume-mute.svg",
    # social/
    "addcollaborator": "social/add-collaborator.svg",
    "collab_pending": "social/collab-pending.svg",
    "collab_start": "social/collab-start.svg",
    "collab_manage": "social/collaborators.svg",
    "np_wrangler_people": "social/people.svg",
    "np_wrangler_monogram_person": "social/person.svg",
    "playlist_reactions_emoji": "social/reactions.svg",
    "np_wrangler_shareplay": "social/shareplay.svg",
    # status/
    "ic_actionsheet_check": "status/checkmark.svg",
    "ic_checkmark_circle_fill": "status/checkmark-circle.svg",
    "ic_actionitem_error": "status/download-error.svg",
    "ic_actionitem_pause": "status/download-paused.svg",
    "ic_actionitem_queued_download": "status/download-queued.svg",
    "ic_actionitem_downloaded": "status/downloaded.svg",
    "ic_actionitem_active_download_arrow": "status/downloading.svg",
    "ic_hide_pronunciation": "status/hide-pronunciation.svg",
    "ic_hide_translation": "status/hide-translation.svg",
    "ic_location_on": "status/location.svg",
    "lock": "status/lock.svg",
    "ic_passkey": "status/passkey.svg",
    "ic_password": "status/password.svg",
    "ic_privacy_icon": "status/privacy.svg",
    "ic_pronunciation": "status/pronunciation.svg",
    "ic_translation": "status/translation.svg",
    # ui/
    "ic_arrow_down_24dp": "ui/arrow-down.svg",
    "button_icon_arrowupward": "ui/arrow-up.svg",
    "ic_actionsheet_chevron_down": "ui/chevron-down.svg",
    "sf_chevron_backward_monochrome_medium_medium": "ui/chevron-left.svg",
    "actionsheet_chevronright": "ui/chevron-right.svg",
    "ic_actionsheet_chevron_up": "ui/chevron-up.svg",
    "ic_close": "ui/close.svg",
    "ic_nowplaying_drag_handle": "ui/drag-handle.svg",
    "library_pin_edit_mode_minus": "ui/minus.svg",
    "ic_xmark_circle_fill": "ui/xmark-circle.svg",
}

# Custom/hand-crafted icons that do not come from Android drawables, preserved
# in their semantic folders whenever the icon set is regenerated.
PRESERVED_CUSTOM_ICONS: dict[str, str] = {
    "app-icon.svg": "brand/app-icon.svg",
    "dolby.svg": "badges/dolby.svg",
    "expand.svg": "player/expand.svg",
    "folder.svg": "library/folder.svg",
    "lyrics-filled.svg": "player/lyrics-filled.svg",
    "miniplayer.svg": "player/miniplayer.svg",
    "queue-filled.svg": "player/queue-filled.svg",
    "plus-minus.svg": "ui/plus-minus.svg",
    "seek-back-10.svg": "player/seek-back-10.svg",
    "seek-forward-10.svg": "player/seek-forward-10.svg",
    "settings.svg": "nav/settings.svg",
    "target.svg": "ui/target.svg",
}


def load_color_map(res_dir: Path, night: bool = False) -> dict[str, str]:
    """Load `@color/*` definitions for light or night mode."""
    colors: dict[str, str] = dict(ANDROID_BUILTIN_COLORS)
    order = ["values/colors.xml"]
    if night:
        order.append("values-night/colors.xml")
    for sub in order:
        p = res_dir / sub
        if not p.exists():
            continue
        try:
            tree = ET.parse(p)
            for node in tree.getroot().findall("color"):
                name = node.attrib.get("name")
                val = (node.text or "").strip()
                if name and val:
                    colors[f"@color/{name}"] = val
        except ET.ParseError:
            pass

    # Also load default <item> from res/color/*.xml (and color-night/*.xml).
    c_dirs = ["color"] + (["color-night"] if night else [])
    for c_sub in c_dirs:
        c_dir = res_dir / c_sub
        if not c_dir.exists():
            continue
        for xml_f in c_dir.glob("*.xml"):
            key = f"@color/{xml_f.stem}"
            try:
                root = ET.parse(xml_f).getroot()
                default_color = None
                for item in root.findall("item"):
                    c_val = item.attrib.get(ANDROID_NS + "color")
                    if not c_val:
                        continue
                    # Prefer item with no state_* qualifiers (the default state).
                    has_state = any(
                        k.startswith(ANDROID_NS + "state_") for k in item.attrib
                    )
                    if not has_state:
                        default_color = c_val
                        break
                    if default_color is None:
                        default_color = c_val
                if default_color:
                    colors[key] = default_color
            except ET.ParseError:
                pass

    # Resolve chained references.
    for _ in range(6):
        changed = False
        for k, v in list(colors.items()):
            if v in colors and colors[v] != v:
                colors[k] = colors[v]
                changed = True
        if not changed:
            break
    return colors


def load_dimens(res_dir: Path) -> dict[str, float]:
    dimens: dict[str, float] = {}
    p = res_dir / "values" / "dimens.xml"
    if p.exists():
        try:
            tree = ET.parse(p)
            for node in tree.getroot().findall("dimen"):
                name = node.attrib.get("name")
                raw = (node.text or "").strip()
                m = re.match(r"^([+-]?\d+(?:\.\d+)?)", raw)
                if name and m:
                    dimens[f"@dimen/{name}"] = float(m.group(1))
        except ET.ParseError:
            pass
    return dimens


def parse_float(raw: str | None, dimens: dict[str, float], default: float = 0.0) -> float:
    if not raw:
        return default
    s = raw.strip()
    if s in dimens:
        return dimens[s]
    m = re.match(r"^([+-]?\d+(?:\.\d+)?)", s)
    return float(m.group(1)) if m else default


def fmt_num(val: float) -> str:
    s = f"{val:.3f}".rstrip("0").rstrip(".")
    return "0" if s in ("", "-0") else s


def parse_android_color(raw: str | None, colors: dict[str, str]) -> tuple[str | None, float]:
    """Return (hex_rgb_or_none_or_'none', alpha_0_to_1)."""
    if not raw:
        return None, 1.0
    val = raw.strip()
    for _ in range(6):
        if val in colors and colors[val] != val:
            val = colors[val].strip()
        else:
            break
    if val in ANDROID_BUILTIN_COLORS:
        val = ANDROID_BUILTIN_COLORS[val]
    if val.startswith("@color/") or val.startswith("?"):
        low = val.lower()
        if "quaternary" in low:
            return "#ffffff", 0.25
        if "tertiary" in low:
            return "#ffffff", 0.45
        if "secondary" in low:
            return "#ffffff", 0.7
        if "placeholder_background" in low or "background" in low:
            return "#262629", 1.0
        if "placeholder_stroke" in low:
            return "#8e8e93", 1.0
        return "#ffffff", 1.0
    if not val.startswith("#"):
        return None, 1.0
    h = val[1:]
    if len(h) == 3:
        r, g, b = (c * 2 for c in h)
        return f"#{r}{g}{b}".lower(), 1.0
    if len(h) == 4:
        a, r, g, b = (int(c * 2, 16) for c in h)
        return ("none", 0.0) if a == 0 else (f"#{r:02x}{g:02x}{b:02x}", round(a / 255.0, 4))
    if len(h) == 6:
        return f"#{h}".lower(), 1.0
    if len(h) == 8:
        a = int(h[0:2], 16)
        rgb = h[2:8].lower()
        return ("none", 0.0) if a == 0 else (f"#{rgb}", round(a / 255.0, 4))
    return None, 1.0


def xml_escape(s: str) -> str:
    return (
        s.replace("&", "&amp;")
        .replace('"', "&quot;")
        .replace("<", "&lt;")
        .replace(">", "&gt;")
    )


# ---------------------------------------------------------------------------
# 2D Affine Matrix & SVG Path Bounding Box Calculator
# ---------------------------------------------------------------------------

Matrix = tuple[float, float, float, float, float, float]  # (a, b, c, d, e, f)
IDENTITY: Matrix = (1.0, 0.0, 0.0, 1.0, 0.0, 0.0)


def mat_mul(m1: Matrix, m2: Matrix) -> Matrix:
    a1, b1, c1, d1, e1, f1 = m1
    a2, b2, c2, d2, e2, f2 = m2
    return (
        a1 * a2 + c1 * b2,
        b1 * a2 + d1 * b2,
        a1 * c2 + c1 * d2,
        b1 * c2 + d1 * d2,
        a1 * e2 + c1 * f2 + e1,
        b1 * e2 + d1 * f2 + f1,
    )


def mat_apply(m: Matrix, x: float, y: float) -> tuple[float, float]:
    a, b, c, d, e, f = m
    return (a * x + c * y + e, b * x + d * y + f)


def group_matrix(el: ET.Element, dimens: dict[str, float]) -> tuple[Matrix, str]:
    tx = parse_float(el.attrib.get(ANDROID_NS + "translateX"), dimens, 0.0)
    ty = parse_float(el.attrib.get(ANDROID_NS + "translateY"), dimens, 0.0)
    px = parse_float(el.attrib.get(ANDROID_NS + "pivotX"), dimens, 0.0)
    py = parse_float(el.attrib.get(ANDROID_NS + "pivotY"), dimens, 0.0)
    rot = parse_float(el.attrib.get(ANDROID_NS + "rotation"), dimens, 0.0)
    sx = parse_float(el.attrib.get(ANDROID_NS + "scaleX"), dimens, 1.0)
    sy = parse_float(el.attrib.get(ANDROID_NS + "scaleY"), dimens, 1.0)

    m = IDENTITY
    parts: list[str] = []
    if tx != 0.0 or ty != 0.0:
        m = mat_mul(m, (1.0, 0.0, 0.0, 1.0, tx, ty))
        parts.append(f"translate({fmt_num(tx)} {fmt_num(ty)})")
    has_pivot = (px != 0.0 or py != 0.0) and (rot != 0.0 or sx != 1.0 or sy != 1.0)
    if has_pivot:
        m = mat_mul(m, (1.0, 0.0, 0.0, 1.0, px, py))
        parts.append(f"translate({fmt_num(px)} {fmt_num(py)})")
    if rot != 0.0:
        rad = math.radians(rot)
        ca, sa = math.cos(rad), math.sin(rad)
        m = mat_mul(m, (ca, sa, -sa, ca, 0.0, 0.0))
        parts.append(f"rotate({fmt_num(rot)})")
    if sx != 1.0 or sy != 1.0:
        m = mat_mul(m, (sx, 0.0, 0.0, sy, 0.0, 0.0))
        parts.append(f"scale({fmt_num(sx)} {fmt_num(sy)})")
    if has_pivot:
        m = mat_mul(m, (1.0, 0.0, 0.0, 1.0, -px, -py))
        parts.append(f"translate({fmt_num(-px)} {fmt_num(-py)})")
    return m, " ".join(parts)


PATH_TOKEN_RE = re.compile(
    r"[MmZzLlHhVvCcSsQqTtAa]|[-+]?(?:\d*\.\d+|\d+\.?)(?:[eE][-+]?\d+)?"
)


def path_bbox(d: str, m: Matrix) -> tuple[float, float, float, float] | None:
    """Compute tight bounding box of an SVG path string under affine matrix `m`."""
    tokens = PATH_TOKEN_RE.findall(d)
    if not tokens:
        return None

    min_x = min_y = float("inf")
    max_x = max_y = float("-inf")

    def add_pt(x: float, y: float) -> None:
        nonlocal min_x, min_y, max_x, max_y
        tx, ty = mat_apply(m, x, y)
        if tx < min_x:
            min_x = tx
        if ty < min_y:
            min_y = ty
        if tx > max_x:
            max_x = tx
        if ty > max_y:
            max_y = ty

    def sample_cubic(x0: float, y0: float, x1: float, y1: float, x2: float, y2: float, x3: float, y3: float) -> None:
        for i in range(1, 17):
            t = i / 16.0
            mt = 1.0 - t
            x = mt**3 * x0 + 3 * mt**2 * t * x1 + 3 * mt * t**2 * x2 + t**3 * x3
            y = mt**3 * y0 + 3 * mt**2 * t * y1 + 3 * mt * t**2 * y2 + t**3 * y3
            add_pt(x, y)

    def sample_quad(x0: float, y0: float, x1: float, y1: float, x2: float, y2: float) -> None:
        for i in range(1, 13):
            t = i / 12.0
            mt = 1.0 - t
            x = mt**2 * x0 + 2 * mt * t * x1 + t**2 * x2
            y = mt**2 * y0 + 2 * mt * t * y1 + t**2 * y2
            add_pt(x, y)

    def sample_arc(x1: float, y1: float, rx: float, ry: float, phi_deg: float, large: int, sweep: int, x2: float, y2: float) -> None:
        if rx == 0 or ry == 0 or (x1 == x2 and y1 == y2):
            add_pt(x2, y2)
            return
        rx, ry = abs(rx), abs(ry)
        phi = math.radians(phi_deg % 360.0)
        cp, sp = math.cos(phi), math.sin(phi)
        dx2 = (x1 - x2) / 2.0
        dy2 = (y1 - y2) / 2.0
        x1p = cp * dx2 + sp * dy2
        y1p = -sp * dx2 + cp * dy2
        lam = (x1p * x1p) / (rx * rx) + (y1p * y1p) / (ry * ry)
        if lam > 1.0:
            s = math.sqrt(lam)
            rx *= s
            ry *= s
        num = max(0.0, rx * rx * ry * ry - rx * rx * y1p * y1p - ry * ry * x1p * x1p)
        den = rx * rx * y1p * y1p + ry * ry * x1p * x1p
        coef = math.sqrt(num / den) if den > 1e-12 else 0.0
        if large == sweep:
            coef = -coef
        cxp = coef * (rx * y1p / ry)
        cyp = coef * (-ry * x1p / rx)
        cx = cp * cxp - sp * cyp + (x1 + x2) / 2.0
        cy = sp * cxp + cp * cyp + (y1 + y2) / 2.0

        def vec_angle(ux: float, uy: float, vx: float, vy: float) -> float:
            dot = ux * vx + uy * vy
            n = math.hypot(ux, uy) * math.hypot(vx, vy)
            if n < 1e-12:
                return 0.0
            ang = math.acos(max(-1.0, min(1.0, dot / n)))
            return -ang if (ux * vy - uy * vx) < 0 else ang

        ux, uy = (x1p - cxp) / rx, (y1p - cyp) / ry
        vx, vy = (-x1p - cxp) / rx, (-y1p - cyp) / ry
        theta1 = vec_angle(1.0, 0.0, ux, uy)
        dtheta = vec_angle(ux, uy, vx, vy)
        if not sweep and dtheta > 0:
            dtheta -= 2.0 * math.pi
        elif sweep and dtheta < 0:
            dtheta += 2.0 * math.pi
        for i in range(1, 25):
            th = theta1 + dtheta * (i / 24.0)
            ct, st = math.cos(th), math.sin(th)
            px = cp * rx * ct - sp * ry * st + cx
            py = sp * rx * ct + cp * ry * st + cy
            add_pt(px, py)

    idx = 0
    n = len(tokens)
    cmd = ""
    cx = cy = sx = sy = 0.0
    last_ctrl_x = last_ctrl_y = 0.0
    last_cmd = ""

    def next_f() -> float:
        nonlocal idx
        v = float(tokens[idx])
        idx += 1
        return v

    while idx < n:
        tok = tokens[idx]
        if tok.isalpha():
            cmd = tok
            idx += 1
        elif not cmd:
            break

        try:
            if cmd in ("M", "m"):
                x, y = next_f(), next_f()
                if cmd == "m":
                    x += cx
                    y += cy
                cx, cy = sx, sy = x, y
                add_pt(cx, cy)
                cmd = "L" if cmd == "M" else "l"
            elif cmd in ("Z", "z"):
                cx, cy = sx, sy
                last_cmd = cmd
                cmd = ""
            elif cmd in ("L", "l"):
                x, y = next_f(), next_f()
                if cmd == "l":
                    x += cx
                    y += cy
                cx, cy = x, y
                add_pt(cx, cy)
            elif cmd in ("H", "h"):
                x = next_f()
                if cmd == "h":
                    x += cx
                cx = x
                add_pt(cx, cy)
            elif cmd in ("V", "v"):
                y = next_f()
                if cmd == "v":
                    y += cy
                cy = y
                add_pt(cx, cy)
            elif cmd in ("C", "c"):
                x1, y1, x2, y2, x, y = next_f(), next_f(), next_f(), next_f(), next_f(), next_f()
                if cmd == "c":
                    x1 += cx; y1 += cy; x2 += cx; y2 += cy; x += cx; y += cy
                sample_cubic(cx, cy, x1, y1, x2, y2, x, y)
                last_ctrl_x, last_ctrl_y = x2, y2
                cx, cy = x, y
            elif cmd in ("S", "s"):
                x2, y2, x, y = next_f(), next_f(), next_f(), next_f()
                if cmd == "s":
                    x2 += cx; y2 += cy; x += cx; y += cy
                if last_cmd in ("C", "c", "S", "s"):
                    x1, y1 = 2 * cx - last_ctrl_x, 2 * cy - last_ctrl_y
                else:
                    x1, y1 = cx, cy
                sample_cubic(cx, cy, x1, y1, x2, y2, x, y)
                last_ctrl_x, last_ctrl_y = x2, y2
                cx, cy = x, y
            elif cmd in ("Q", "q"):
                x1, y1, x, y = next_f(), next_f(), next_f(), next_f()
                if cmd == "q":
                    x1 += cx; y1 += cy; x += cx; y += cy
                sample_quad(cx, cy, x1, y1, x, y)
                last_ctrl_x, last_ctrl_y = x1, y1
                cx, cy = x, y
            elif cmd in ("T", "t"):
                x, y = next_f(), next_f()
                if cmd == "t":
                    x += cx; y += cy
                if last_cmd in ("Q", "q", "T", "t"):
                    x1, y1 = 2 * cx - last_ctrl_x, 2 * cy - last_ctrl_y
                else:
                    x1, y1 = cx, cy
                sample_quad(cx, cy, x1, y1, x, y)
                last_ctrl_x, last_ctrl_y = x1, y1
                cx, cy = x, y
            elif cmd in ("A", "a"):
                rx, ry, rot_a = next_f(), next_f(), next_f()
                large, sweep = int(next_f()), int(next_f())
                x, y = next_f(), next_f()
                if cmd == "a":
                    x += cx; y += cy
                sample_arc(cx, cy, rx, ry, rot_a, large, sweep, x, y)
                cx, cy = x, y
            else:
                break
            last_cmd = cmd
        except (IndexError, ValueError):
            break

    if min_x == float("inf"):
        return None
    return (min_x, min_y, max_x, max_y)


# ---------------------------------------------------------------------------
# Android <gradient> Drawable -> SVG <linearGradient>/<radialGradient>
# ---------------------------------------------------------------------------


def convert_gradient_drawable(
    drawable_ref: str,
    res_dir: Path,
    colors: dict[str, str],
    dimens: dict[str, float],
    grad_id: str,
    night: bool,
) -> str | None:
    name = drawable_ref.removeprefix("@drawable/")
    search_dirs = (
        [res_dir / "drawable-night", res_dir / "drawable"]
        if night
        else [res_dir / "drawable", res_dir / "drawable-notnight"]
    )
    grad_path = None
    for d in search_dirs:
        cand = d / f"{name}.xml"
        if cand.exists():
            grad_path = cand
            break
    if not grad_path:
        return None
    try:
        g_root = ET.parse(grad_path).getroot()
    except ET.ParseError:
        return None
    if g_root.tag.split("}")[-1] != "gradient":
        return None

    g_type = g_root.attrib.get(ANDROID_NS + "type", "linear").lower()
    stops: list[tuple[float, str, float]] = []
    for item in g_root.findall("item"):
        c_raw = item.attrib.get(ANDROID_NS + "color")
        off_raw = item.attrib.get(ANDROID_NS + "offset", "0")
        rgb, alpha = parse_android_color(c_raw, colors)
        if rgb and rgb != "none":
            stops.append((parse_float(off_raw, dimens, 0.0), rgb, alpha))
    if not stops:
        sc = g_root.attrib.get(ANDROID_NS + "startColor")
        cc = g_root.attrib.get(ANDROID_NS + "centerColor")
        ec = g_root.attrib.get(ANDROID_NS + "endColor")
        if sc:
            rgb, a = parse_android_color(sc, colors)
            if rgb and rgb != "none":
                stops.append((0.0, rgb, a))
        if cc:
            rgb, a = parse_android_color(cc, colors)
            if rgb and rgb != "none":
                stops.append((0.5, rgb, a))
        if ec:
            rgb, a = parse_android_color(ec, colors)
            if rgb and rgb != "none":
                stops.append((1.0, rgb, a))
    if not stops:
        return None

    stop_lines: list[str] = []
    for off, rgb, alpha in stops:
        op = f' stop-opacity="{fmt_num(alpha)}"' if alpha < 0.999 else ""
        stop_lines.append(f'      <stop offset="{fmt_num(off)}" stop-color="{rgb}"{op}/>')

    if g_type == "radial":
        cx = fmt_num(parse_float(g_root.attrib.get(ANDROID_NS + "centerX"), dimens, 0.0))
        cy = fmt_num(parse_float(g_root.attrib.get(ANDROID_NS + "centerY"), dimens, 0.0))
        r = fmt_num(parse_float(g_root.attrib.get(ANDROID_NS + "gradientRadius"), dimens, 1.0))
        return (
            f'    <radialGradient id="{grad_id}" gradientUnits="userSpaceOnUse" '
            f'cx="{cx}" cy="{cy}" r="{r}">\n'
            + "\n".join(stop_lines)
            + "\n    </radialGradient>"
        )
    else:
        x1 = fmt_num(parse_float(g_root.attrib.get(ANDROID_NS + "startX"), dimens, 0.0))
        y1 = fmt_num(parse_float(g_root.attrib.get(ANDROID_NS + "startY"), dimens, 0.0))
        x2 = fmt_num(parse_float(g_root.attrib.get(ANDROID_NS + "endX"), dimens, 0.0))
        y2 = fmt_num(parse_float(g_root.attrib.get(ANDROID_NS + "endY"), dimens, 0.0))
        return (
            f'    <linearGradient id="{grad_id}" gradientUnits="userSpaceOnUse" '
            f'x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}">\n'
            + "\n".join(stop_lines)
            + "\n    </linearGradient>"
        )


def is_monochrome_vector(root: ET.Element, colors: dict[str, str], dimens: dict[str, float]) -> bool:
    """True when every visible fill/stroke uses one monochrome tintable hue (ignoring alpha)."""
    visible_rgbs: set[str] = set()
    raw_colors: set[str] = set()
    for node in root.iter():
        if node.tag.split("}")[-1] != "path":
            continue
        for attr in ("fillColor", "strokeColor"):
            raw = node.attrib.get(ANDROID_NS + attr)
            if not raw:
                continue
            if raw.startswith("@drawable/"):
                return False
            rgb, alpha = parse_android_color(raw, colors)
            if rgb in (None, "none") or alpha == 0.0:
                continue
            eff_a = alpha
            a_attr = "fillAlpha" if attr == "fillColor" else "strokeAlpha"
            if ANDROID_NS + a_attr in node.attrib:
                eff_a *= parse_float(node.attrib[ANDROID_NS + a_attr], dimens, 1.0)
            if eff_a <= 0.001:
                continue
            visible_rgbs.add(rgb)
            raw_colors.add(raw.strip().lower())
    if len(visible_rgbs) != 1:
        return False
    only_rgb = next(iter(visible_rgbs))
    return only_rgb in ("#000000", "#ffffff") or all(r in TINTABLE_COLOR_REFS for r in raw_colors)


def convert_vector_xml(
    xml_path: Path,
    res_dir: Path,
    colors: dict[str, str],
    dimens: dict[str, float],
    night: bool,
) -> str | None:
    try:
        tree = ET.parse(xml_path)
    except ET.ParseError:
        return None
    root = tree.getroot()
    if root.tag.split("}")[-1] != "vector":
        return None

    vw = root.attrib.get(ANDROID_NS + "viewportWidth")
    vh = root.attrib.get(ANDROID_NS + "viewportHeight")
    if not vw or not vh:
        return None
    vw_num = parse_float(vw, dimens, 0.0)
    vh_num = parse_float(vh, dimens, 0.0)
    if vw_num <= 0.0 or vh_num <= 0.0:
        return None

    mono = is_monochrome_vector(root, colors, dimens)
    vec_alpha = root.attrib.get(ANDROID_NS + "alpha")
    defs: list[str] = []
    clip_counter = [0]
    grad_counter = [0]
    grad_cache: dict[str, str] = {}
    has_full_bg = [False]

    # Track overall visible geometry bounding box for tight viewBox cropping.
    bbox = [float("inf"), float("inf"), float("-inf"), float("-inf")]

    def union_bbox(b: tuple[float, float, float, float] | None, pad: float = 0.0) -> None:
        if not b:
            return
        x0, y0, x1, y1 = b
        x0 -= pad
        y0 -= pad
        x1 += pad
        y1 += pad
        if x0 < bbox[0]:
            bbox[0] = x0
        if y0 < bbox[1]:
            bbox[1] = y0
        if x1 > bbox[2]:
            bbox[2] = x1
        if y1 > bbox[3]:
            bbox[3] = y1

    def intersect_bbox(
        a: tuple[float, float, float, float] | None,
        b: tuple[float, float, float, float] | None,
    ) -> tuple[float, float, float, float] | None:
        if not a:
            return None
        if not b:
            return a
        x0 = max(a[0], b[0])
        y0 = max(a[1], b[1])
        x1 = min(a[2], b[2])
        y1 = min(a[3], b[3])
        if x0 >= x1 or y0 >= y1:
            return None
        return (x0, y0, x1, y1)

    def resolve_paint(raw: str | None) -> tuple[str | None, float]:
        if not raw:
            return None, 1.0
        if raw.startswith("@drawable/"):
            if raw in grad_cache:
                return f"url(#{grad_cache[raw]})", 1.0
            grad_counter[0] += 1
            gid = f"g{grad_counter[0]}"
            g_svg = convert_gradient_drawable(raw, res_dir, colors, dimens, gid, night)
            if g_svg:
                defs.append(g_svg)
                grad_cache[raw] = gid
                return f"url(#{gid})", 1.0
            return None, 1.0
        return parse_android_color(raw, colors)

    def render_children(
        parent: ET.Element,
        indent: str,
        cur_mat: Matrix,
        cur_clip_box: tuple[float, float, float, float] | None,
    ) -> list[str]:
        lines: list[str] = []
        open_clip_wrappers = 0
        active_clip_box = cur_clip_box

        for child in parent:
            tag = child.tag.split("}")[-1]
            cur_ind = indent + ("  " * open_clip_wrappers)

            if tag == "clip-path":
                d = child.attrib.get(ANDROID_NS + "pathData", "").strip()
                if d:
                    clip_counter[0] += 1
                    cid = f"cp{clip_counter[0]}"
                    defs.append(f'    <clipPath id="{cid}"><path d="{xml_escape(d)}"/></clipPath>')
                    lines.append(f'{cur_ind}<g clip-path="url(#{cid})">')
                    open_clip_wrappers += 1
                    cb = path_bbox(d, cur_mat)
                    active_clip_box = intersect_bbox(cb, active_clip_box) if active_clip_box else cb

            elif tag == "group":
                g_mat, transform = group_matrix(child, dimens)
                next_mat = mat_mul(cur_mat, g_mat)
                inner = render_children(child, cur_ind + "  ", next_mat, active_clip_box)
                if not inner:
                    continue
                if transform:
                    lines.append(f'{cur_ind}<g transform="{transform}">')
                    lines.extend(inner)
                    lines.append(f"{cur_ind}</g>")
                else:
                    # Unwrap redundant identity <g> (unless it held clip-paths, which already emit their own <g>).
                    for ln in inner:
                        lines.append(ln[2:] if ln.startswith("  ") else ln)

            elif tag == "path":
                d = child.attrib.get(ANDROID_NS + "pathData", "").strip()
                if not d:
                    continue
                p_attrs: list[str] = [f'd="{xml_escape(d)}"']

                raw_fill = child.attrib.get(ANDROID_NS + "fillColor")
                fill_paint, fill_a = resolve_paint(raw_fill)
                eff_fa = fill_a
                if ANDROID_NS + "fillAlpha" in child.attrib:
                    eff_fa *= parse_float(child.attrib[ANDROID_NS + "fillAlpha"], dimens, 1.0)
                has_visible_fill = False
                if fill_paint is None or fill_paint == "none" or eff_fa <= 0.001:
                    p_attrs.append('fill="none"')
                else:
                    has_visible_fill = True
                    out_fill = "#ffffff" if (mono and not fill_paint.startswith("url(")) else fill_paint
                    p_attrs.append(f'fill="{out_fill}"')
                    if eff_fa < 0.999:
                        p_attrs.append(f'fill-opacity="{fmt_num(eff_fa)}"')

                fill_type = child.attrib.get(ANDROID_NS + "fillType", "").lower()
                if fill_type == "evenodd":
                    p_attrs.append('fill-rule="evenodd"')

                raw_stroke = child.attrib.get(ANDROID_NS + "strokeColor")
                stroke_paint, stroke_a = resolve_paint(raw_stroke)
                eff_sa = stroke_a
                if ANDROID_NS + "strokeAlpha" in child.attrib:
                    eff_sa *= parse_float(child.attrib[ANDROID_NS + "strokeAlpha"], dimens, 1.0)
                stroke_w = child.attrib.get(ANDROID_NS + "strokeWidth")
                sw_val = parse_float(stroke_w, dimens, 0.0) if stroke_w else 0.0
                has_visible_stroke = False
                if stroke_paint and stroke_paint != "none" and eff_sa > 0.001 and sw_val > 0.0:
                    has_visible_stroke = True
                    out_stroke = (
                        "#ffffff" if (mono and not stroke_paint.startswith("url(")) else stroke_paint
                    )
                    p_attrs.append(f'stroke="{out_stroke}"')
                    p_attrs.append(f'stroke-width="{fmt_num(sw_val)}"')
                    if eff_sa < 0.999:
                        p_attrs.append(f'stroke-opacity="{fmt_num(eff_sa)}"')
                    cap = child.attrib.get(ANDROID_NS + "strokeLineCap")
                    if cap in ("butt", "round", "square"):
                        p_attrs.append(f'stroke-linecap="{cap}"')
                    join = child.attrib.get(ANDROID_NS + "strokeLineJoin")
                    if join in ("miter", "round", "bevel"):
                        p_attrs.append(f'stroke-linejoin="{join}"')

                if not has_visible_fill and not has_visible_stroke:
                    continue

                pb = path_bbox(d, cur_mat)
                if pb:
                    # Detect full-bleed background rectangle on multi-color/illustration cards.
                    pw = pb[2] - pb[0]
                    ph = pb[3] - pb[1]
                    if not mono and pw >= vw_num * 0.98 and ph >= vh_num * 0.98:
                        has_full_bg[0] = True
                    clipped_pb = intersect_bbox(pb, active_clip_box) if active_clip_box else pb
                    union_bbox(clipped_pb, pad=(sw_val * 0.5 if has_visible_stroke else 0.0))

                lines.append(f'{cur_ind}<path {" ".join(p_attrs)}/>')

        while open_clip_wrappers > 0:
            open_clip_wrappers -= 1
            cur_ind = indent + ("  " * open_clip_wrappers)
            lines.append(f"{cur_ind}</g>")

        return lines

    body = render_children(root, "  ", IDENTITY, None)
    if not body:
        return None

    # Compute proper viewBox:
    # - Full-bleed cards/illustrations keep original canvas viewBox.
    # - Wide/tall glyphs (aspect > 1.25) keep a tight rectangular viewBox (+2% margin)
    #   so rectangular SvgIcon slots (e.g. lossless 16x11, chevrons 14x8) do not shrink them.
    # - Near-square monochrome UI icons get a tight, centered square viewBox (+4% margin).
    vb_str = f"0 0 {fmt_num(vw_num)} {fmt_num(vh_num)}"
    if mono and not has_full_bg[0] and bbox[0] < float("inf"):
        bx0, by0, bx1, by1 = bbox
        bw = max(bx1 - bx0, 1e-3)
        bh = max(by1 - by0, 1e-3)
        aspect = max(bw / bh, bh / bw)
        if aspect > 1.25:
            pad = max(bw, bh) * 0.02
            vb_str = f"{fmt_num(bx0 - pad)} {fmt_num(by0 - pad)} {fmt_num(bw + 2 * pad)} {fmt_num(bh + 2 * pad)}"
        else:
            side = max(bw, bh) * 1.08  # ~4% padding on each side, matching assets/icons/
            cx = (bx0 + bx1) * 0.5
            cy = (by0 + by1) * 0.5
            vb_str = f"{fmt_num(cx - side * 0.5)} {fmt_num(cy - side * 0.5)} {fmt_num(side)} {fmt_num(side)}"

    svg_attrs = [
        'xmlns="http://www.w3.org/2000/svg"',
        f'viewBox="{vb_str}"',
    ]
    if mono:
        svg_attrs.append('fill="#ffffff"')
    if vec_alpha:
        va = parse_float(vec_alpha, dimens, 1.0)
        if va < 0.999:
            svg_attrs.append(f'opacity="{fmt_num(va)}"')

    out = [f'<svg {" ".join(svg_attrs)}>']
    if defs:
        out.append("  <defs>")
        out.extend(defs)
        out.append("  </defs>")
    out.extend(body)
    out.append("</svg>\n")
    return "\n".join(out)


def main() -> int:
    repo_root = Path(__file__).resolve().parent.parent
    res_dir = repo_root / "reference" / "resources" / "res"
    out_dir = repo_root / "assets" / "icons"

    if not res_dir.exists():
        print(f"Error: {res_dir} not found", file=sys.stderr)
        return 1

    colors_light = load_color_map(res_dir, night=False)
    colors_night = load_color_map(res_dir, night=True)
    dimens = load_dimens(res_dir)

    # Preserve custom non-Android SVGs (whether at flat root or already in subfolders).
    saved_custom: dict[str, str] = {}
    for old_flat, new_rel in PRESERVED_CUSTOM_ICONS.items():
        for cand in (out_dir / new_rel, out_dir / old_flat):
            if cand.exists():
                saved_custom[new_rel] = cand.read_text(encoding="utf-8")
                break

    # Index available Android vector drawables (preferring drawable-night over drawable).
    xml_by_stem: dict[str, tuple[Path, bool]] = {}
    for dirpath, _, filenames in os.walk(res_dir):
        rel_dir = Path(dirpath).relative_to(res_dir).as_posix()
        if not rel_dir.startswith("drawable"):
            continue
        is_night = "night" in rel_dir and "notnight" not in rel_dir
        for fn in sorted(filenames):
            if not fn.endswith(".xml"):
                continue
            stem = Path(fn).stem
            if stem not in CURATED_ICON_MAP:
                continue
            full = Path(dirpath) / fn
            try:
                head = full.read_text(encoding="utf-8", errors="ignore")[:300]
            except OSError:
                continue
            if "<vector" not in head:
                continue
            if stem not in xml_by_stem or is_night:
                xml_by_stem[stem] = (full, is_night)

    if out_dir.exists():
        shutil.rmtree(out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)

    written = 0
    missing: list[str] = []
    for stem, rel_out in sorted(CURATED_ICON_MAP.items(), key=lambda kv: kv[1]):
        if stem not in xml_by_stem:
            missing.append(stem)
            continue
        src, is_night = xml_by_stem[stem]
        svg = convert_vector_xml(src, res_dir, colors_night, dimens, night=True)
        if not svg:
            missing.append(stem)
            continue
        dest = out_dir / rel_out
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_text(svg, encoding="utf-8")
        written += 1

    preserved = 0
    for rel_out, content in sorted(saved_custom.items()):
        dest = out_dir / rel_out
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_text(content, encoding="utf-8")
        preserved += 1

    if missing:
        print(f"Warning: {len(missing)} curated stems not found: {missing}", file=sys.stderr)
    print(
        f"Organized {written} Android icons + {preserved} custom icons into "
        f"{out_dir.relative_to(repo_root)} ({written + preserved} total across "
        f"{len([d for d in out_dir.iterdir() if d.is_dir()])} folders)"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
