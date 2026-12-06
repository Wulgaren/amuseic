#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("macos_window.h");
        fn amuseic_configure_macos_windows();
        fn amuseic_set_keep_awake(enabled: bool);
        fn amuseic_preferred_language() -> QString;
        fn amuseic_update_macos_menu_state(
            has_track: bool,
            is_playing: bool,
            is_shuffled: bool,
            repeat_mode: i32,
            autoplay_enabled: bool,
            is_muted: bool,
            lyrics_open: bool,
            queue_open: bool,
            miniplayer_open: bool,
            track_is_favorited: bool,
            has_album: bool,
            has_artist: bool,
            can_go_back: bool,
            can_go_forward: bool,
            is_authenticated: bool,
            user_display_name: &QString,
        );
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, app_title)]
        #[qproperty(bool, is_playing)]
        #[qproperty(bool, is_shuffled)]
        #[qproperty(i32, repeat_mode)]
        #[qproperty(f64, volume)]
        #[qproperty(bool, is_muted)]
        #[qproperty(bool, lyrics_open)]
        #[qproperty(bool, queue_open)]
        #[qproperty(i32, i18n_revision)]
        #[qproperty(QString, active_locale)]
        type AppBridge = super::AppBridgeRust;

        #[qinvokable]
        fn set_app_language(self: Pin<&mut AppBridge>, locale_code: &QString);

        #[qinvokable]
        fn available_languages_json(self: &AppBridge) -> QString;

        #[qinvokable]
        fn translate(self: &AppBridge, key: &QString, vars_json: &QString) -> QString;

        #[qinvokable]
        fn plural(self: &AppBridge, base_key: &QString, count: i32, vars_json: &QString)
        -> QString;

        #[qinvokable]
        fn resolve_route(self: &AppBridge, path: &QString) -> QString;

        #[qinvokable]
        fn toggle_play(self: Pin<&mut AppBridge>);

        #[qinvokable]
        fn toggle_shuffle(self: Pin<&mut AppBridge>);

        #[qinvokable]
        fn cycle_repeat(self: Pin<&mut AppBridge>);

        #[qinvokable]
        fn toggle_mute(self: Pin<&mut AppBridge>);

        #[qinvokable]
        fn configure_window(self: &AppBridge);

        #[qinvokable]
        fn set_keep_awake(self: &AppBridge, enabled: bool);

        #[qinvokable]
        fn window_chrome_mode(self: &AppBridge) -> QString;

        #[qinvokable]
        fn update_macos_menu_state(
            self: &AppBridge,
            has_track: bool,
            is_playing: bool,
            is_shuffled: bool,
            repeat_mode: i32,
            autoplay_enabled: bool,
            is_muted: bool,
            lyrics_open: bool,
            queue_open: bool,
            miniplayer_open: bool,
            track_is_favorited: bool,
            has_album: bool,
            has_artist: bool,
            can_go_back: bool,
            can_go_forward: bool,
            is_authenticated: bool,
            user_display_name: &QString,
        );

        #[qsignal]
        fn menu_action(self: Pin<&mut AppBridge>, action_id: QString);

        #[qinvokable]
        fn load_settings_json(self: &AppBridge) -> QString;

        #[qinvokable]
        fn save_settings_json(self: &AppBridge, json: &QString);

        #[qinvokable]
        fn load_search_history_json(self: &AppBridge) -> QString;

        #[qinvokable]
        fn save_search_history_json(self: &AppBridge, json: &QString);

        #[qinvokable]
        fn clear_cache(self: &AppBridge);

        #[qinvokable]
        fn cached_video_url(self: &AppBridge, url: &QString) -> QString;
    }

    impl cxx_qt::Threading for AppBridge {}

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, current_path)]
        #[qproperty(bool, can_go_back)]
        #[qproperty(bool, can_go_forward)]
        type RouterBridge = super::RouterBridgeRust;

        #[qinvokable]
        fn navigate(self: Pin<&mut RouterBridge>, path: &QString) -> QString;

        #[qinvokable]
        fn go_back(self: Pin<&mut RouterBridge>) -> QString;

        #[qinvokable]
        fn go_forward(self: Pin<&mut RouterBridge>) -> QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(bool, is_authenticated)]
        #[qproperty(i32, authorization_status)]
        #[qproperty(bool, auth_busy)]
        #[qproperty(QString, auth_error)]
        #[qproperty(QString, storefront)]
        #[qproperty(QString, language)]
        #[qproperty(QString, user_display_name)]
        #[qproperty(QString, user_handle)]
        #[qproperty(QString, user_avatar_url)]
        #[qproperty(bool, has_subscription)]
        #[qproperty(QString, pins_json)]
        #[qproperty(QString, playlists_json)]
        #[qproperty(bool, max_pins_reached)]
        #[qproperty(i32, library_revision)]
        #[qproperty(QString, social_profile_editor_json)]
        #[qproperty(QString, social_badging_json)]
        #[qproperty(bool, social_busy)]
        #[qproperty(QString, social_status_message)]
        #[qproperty(i32, social_revision)]
        type AuthBridge = super::AuthBridgeRust;

        #[qinvokable]
        fn init_session(self: Pin<&mut AuthBridge>);

        #[qinvokable]
        fn launch_oauth_sign_in(self: Pin<&mut AuthBridge>);

        #[qinvokable]
        fn import_user_token(self: Pin<&mut AuthBridge>, token: &QString, storefront: &QString);

        #[qinvokable]
        fn sign_out(self: Pin<&mut AuthBridge>);

        #[qinvokable]
        fn set_locale(self: Pin<&mut AuthBridge>, storefront: &QString, language: &QString);

        #[qinvokable]
        fn refresh_pins(self: Pin<&mut AuthBridge>);

        #[qinvokable]
        fn pin_item(self: Pin<&mut AuthBridge>, item_id: &QString);

        #[qinvokable]
        fn unpin_item(self: Pin<&mut AuthBridge>, item_id: &QString);

        #[qinvokable]
        fn move_pin(self: Pin<&mut AuthBridge>, item_id: &QString, after_id: &QString);

        #[qinvokable]
        fn update_pin_action(self: Pin<&mut AuthBridge>, item_id: &QString, action: &QString);

        #[qinvokable]
        fn add_to_library(self: Pin<&mut AuthBridge>, kind: &QString, id: &QString);

        #[qinvokable]
        fn delete_from_library(self: Pin<&mut AuthBridge>, kind: &QString, id: &QString);

        #[qinvokable]
        fn toggle_favorite(
            self: Pin<&mut AuthBridge>,
            kind: &QString,
            id: &QString,
            favorited: bool,
        );

        #[qinvokable]
        fn suggest_less(self: Pin<&mut AuthBridge>, kind: &QString, id: &QString);

        #[qinvokable]
        fn add_to_playlist(
            self: Pin<&mut AuthBridge>,
            playlist_id: &QString,
            track_id: &QString,
            track_kind: &QString,
        );

        #[qinvokable]
        fn undo_suggest_less(self: Pin<&mut AuthBridge>, kind: &QString, id: &QString);

        #[qinvokable]
        fn create_playlist_with_item(
            self: Pin<&mut AuthBridge>,
            name: &QString,
            description: &QString,
            track_id: &QString,
            track_kind: &QString,
        );

        #[qinvokable]
        fn remove_from_playlist(
            self: Pin<&mut AuthBridge>,
            playlist_id: &QString,
            track_id: &QString,
        );

        #[qinvokable]
        fn update_playlist(
            self: Pin<&mut AuthBridge>,
            playlist_id: &QString,
            name: &QString,
            description: &QString,
            is_public: bool,
        );

        #[qinvokable]
        fn reorder_playlist_tracks(
            self: Pin<&mut AuthBridge>,
            playlist_id: &QString,
            from_index: i32,
            to_index: i32,
        );

        #[qinvokable]
        fn move_playlist_to_folder(
            self: Pin<&mut AuthBridge>,
            playlist_id: &QString,
            folder_id: &QString,
        );

        #[qinvokable]
        fn create_playlist_folder(self: Pin<&mut AuthBridge>, name: &QString);

        #[qinvokable]
        fn update_notification_settings(
            self: Pin<&mut AuthBridge>,
            artists_and_shows: bool,
            friends: bool,
        );

        #[qinvokable]
        fn follow_social_profile(self: Pin<&mut AuthBridge>, profile_id: &QString, follow: bool);

        #[qinvokable]
        fn cancel_follow_request(self: Pin<&mut AuthBridge>, profile_id: &QString);

        #[qinvokable]
        fn accept_follow_request(self: Pin<&mut AuthBridge>, profile_id: &QString);

        #[qinvokable]
        fn reject_follow_request(self: Pin<&mut AuthBridge>, profile_id: &QString);

        #[qinvokable]
        fn remove_follower(self: Pin<&mut AuthBridge>, profile_id: &QString);

        #[qinvokable]
        fn block_social_profile(self: Pin<&mut AuthBridge>, profile_id: &QString, block: bool);

        #[qinvokable]
        fn remove_recommended_friend(self: Pin<&mut AuthBridge>, profile_id: &QString);

        #[qinvokable]
        fn refresh_social_badging(self: Pin<&mut AuthBridge>, force_refresh: bool);

        #[qinvokable]
        fn load_social_profile_editor(self: Pin<&mut AuthBridge>);

        #[qinvokable]
        fn save_social_profile(
            self: Pin<&mut AuthBridge>,
            name: &QString,
            handle: &QString,
            is_private: bool,
            hide_listening_to: bool,
            shared_playlist_ids_json: &QString,
        );

        #[qinvokable]
        fn clear_max_pins_warning(self: Pin<&mut AuthBridge>);
    }

    impl cxx_qt::Threading for AuthBridge {}

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(bool, loading)]
        #[qproperty(QString, error_message)]
        #[qproperty(QString, route_kind)]
        #[qproperty(QString, title)]
        #[qproperty(QString, subtitle)]
        #[qproperty(QString, artist_id)]
        #[qproperty(QString, artwork_url)]
        #[qproperty(QString, hero_artwork_url)]
        #[qproperty(QString, logo_artwork_url)]
        #[qproperty(QString, video_url)]
        #[qproperty(QString, video_url_mobile)]
        #[qproperty(QString, bg_color)]
        #[qproperty(QString, key_color)]
        #[qproperty(bool, is_dark_ambient)]
        #[qproperty(QString, editorial_notes)]
        #[qproperty(QString, genre)]
        #[qproperty(QString, release_date)]
        #[qproperty(QString, copyright)]
        #[qproperty(QString, resource_id)]
        #[qproperty(QString, resource_kind)]
        #[qproperty(QString, catalog_id)]
        #[qproperty(QString, share_url)]
        #[qproperty(bool, in_library)]
        #[qproperty(bool, is_favorited)]
        #[qproperty(bool, can_edit)]
        #[qproperty(bool, is_public)]
        #[qproperty(QString, follow_state)]
        #[qproperty(bool, is_own_profile)]
        #[qproperty(bool, is_private_profile)]
        #[qproperty(bool, is_verified_profile)]
        #[qproperty(bool, hide_listening_to)]
        #[qproperty(i32, pending_followers_count)]
        #[qproperty(QString, concert_start_iso)]
        #[qproperty(QString, concert_timezone)]
        #[qproperty(QString, concert_venue_name)]
        #[qproperty(QString, concert_venue_address)]
        #[qproperty(QString, concert_ticket_url)]
        #[qproperty(QString, concert_ticket_provider)]
        #[qproperty(QString, concert_tickets_json)]
        #[qproperty(QString, concert_geo_hash)]
        #[qproperty(QString, concert_date_preset)]
        #[qproperty(QString, shelves_json)]
        #[qproperty(QString, tracks_json)]
        #[qproperty(QString, suggestions_json)]
        #[qproperty(QString, selected_artist_json)]
        #[qproperty(bool, selected_artist_loading)]
        type PageModel = super::PageModelRust;

        #[qinvokable]
        fn load_route(self: Pin<&mut PageModel>, path: &QString);

        #[qinvokable]
        fn load_suggestions(self: Pin<&mut PageModel>, term: &QString);

        #[qinvokable]
        fn clear_suggestions(self: Pin<&mut PageModel>);

        #[qinvokable]
        fn set_header_favorited(self: Pin<&mut PageModel>, favorited: bool);

        #[qinvokable]
        fn set_header_in_library(self: Pin<&mut PageModel>, in_lib: bool);

        #[qinvokable]
        fn set_header_follow_state(self: Pin<&mut PageModel>, state: &QString);

        #[qinvokable]
        fn set_track_item_favorited(self: Pin<&mut PageModel>, track_id: &QString, favorited: bool);

        #[qinvokable]
        fn apply_playlist_header_update(
            self: Pin<&mut PageModel>,
            title: &QString,
            description: &QString,
            is_public: bool,
        );

        #[qinvokable]
        fn apply_playlist_tracks_json(self: Pin<&mut PageModel>, tracks_json: &QString);

        #[qinvokable]
        fn refresh_playlist_suggestions(self: Pin<&mut PageModel>, playlist_id: &QString);

        #[qinvokable]
        fn load_library_artist_detail(self: Pin<&mut PageModel>, artist_id: &QString);

        #[qinvokable]
        fn resolve_track_route(
            self: Pin<&mut PageModel>,
            track_id: &QString,
            track_kind: &QString,
            target: &QString,
            fallback_term: &QString,
        );

        #[qinvokable]
        fn resolve_artist_route(self: Pin<&mut PageModel>, artist_name: &QString);

        #[qsignal]
        fn resolved_route(self: Pin<&mut PageModel>, route: QString);
    }

    impl cxx_qt::Threading for PageModel {}

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(bool, is_playing)]
        #[qproperty(bool, is_loading)]
        #[qproperty(bool, has_track)]
        #[qproperty(bool, is_preview)]
        #[qproperty(QString, audio_badge)]
        #[qproperty(QString, audio_detail)]
        #[qproperty(QString, audio_quality)]
        #[qproperty(bool, sing_available)]
        #[qproperty(bool, sing_enabled)]
        #[qproperty(bool, sing_downloading)]
        #[qproperty(f64, sing_download_progress)]
        #[qproperty(QString, sing_status)]
        #[qproperty(QString, sing_backend)]
        #[qproperty(QString, sing_model)]
        #[qproperty(f64, vocal_level)]
        #[qproperty(QString, track_id)]
        #[qproperty(QString, track_kind)]
        #[qproperty(QString, track_title)]
        #[qproperty(bool, track_is_explicit)]
        #[qproperty(QString, track_subtitle)]
        #[qproperty(QString, track_artist)]
        #[qproperty(QString, track_album)]
        #[qproperty(QString, track_artwork_url)]
        #[qproperty(QString, track_artwork_video_url)]
        #[qproperty(QString, track_artist_id)]
        #[qproperty(QString, track_album_id)]
        #[qproperty(bool, track_is_favorited)]
        #[qproperty(i64, position_ms)]
        #[qproperty(i64, duration_ms)]
        #[qproperty(f64, progress)]
        #[qproperty(bool, is_shuffled)]
        #[qproperty(i32, repeat_mode)]
        #[qproperty(bool, autoplay_enabled)]
        #[qproperty(f64, volume)]
        #[qproperty(bool, is_muted)]
        #[qproperty(bool, lyrics_open)]
        #[qproperty(bool, queue_open)]
        #[qproperty(i32, current_index)]
        #[qproperty(QString, queue_json)]
        #[qproperty(QString, history_json)]
        #[qproperty(QString, playback_error)]
        #[qproperty(bool, drm_cdm_loaded)]
        #[qproperty(QString, drm_device_info)]
        #[qproperty(bool, is_video)]
        #[qproperty(QString, video_url)]
        #[qproperty(QString, video_subtitles_json)]
        #[qproperty(QString, discord_rpc_status)]
        #[qproperty(QString, lastfm_status)]
        #[qproperty(QString, wrapper_status)]
        #[qproperty(QString, lastfm_pending_token)]
        #[qproperty(QString, lastfm_auth_url)]
        #[qproperty(QString, lastfm_session_key)]
        #[qproperty(QString, lastfm_username)]
        #[qproperty(QString, offline_stats_json)]
        #[qproperty(QString, offline_status_message)]
        #[qproperty(i32, offline_revision)]
        #[qproperty(bool, cast_connected)]
        #[qproperty(bool, cast_connecting)]
        #[qproperty(bool, cast_scanning)]
        #[qproperty(QString, cast_device_id)]
        #[qproperty(QString, cast_device_name)]
        #[qproperty(QString, cast_device_protocol)]
        #[qproperty(QString, cast_status_text)]
        #[qproperty(QString, cast_devices_json)]
        #[qproperty(QString, cast_stream_url)]
        #[qproperty(QString, cast_error)]
        #[qproperty(bool, cast_tv_visuals_active)]
        #[qproperty(bool, cast_ffmpeg_available)]
        #[qproperty(bool, cast_local_screen_enabled)]
        type PlayerBridge = super::PlayerBridgeRust;

        #[qinvokable]
        fn init_player(self: Pin<&mut PlayerBridge>);

        #[qinvokable]
        fn save_playback_state(self: &PlayerBridge);

        #[qinvokable]
        fn play_tracks_json(
            self: Pin<&mut PlayerBridge>,
            tracks_json: &QString,
            start_index: i32,
            shuffled: bool,
            container_id: &QString,
        );

        #[qinvokable]
        fn play_payload_json(self: Pin<&mut PlayerBridge>, payload_json: &QString, shuffled: bool);

        #[qinvokable]
        fn play_next_json(self: Pin<&mut PlayerBridge>, payload_json: &QString);

        #[qinvokable]
        fn play_later_json(self: Pin<&mut PlayerBridge>, payload_json: &QString);

        #[qinvokable]
        fn toggle_play(self: Pin<&mut PlayerBridge>);

        #[qinvokable]
        fn pause_playback(self: Pin<&mut PlayerBridge>);

        #[qinvokable]
        fn next_track(self: Pin<&mut PlayerBridge>);

        #[qinvokable]
        fn previous_track(self: Pin<&mut PlayerBridge>);

        #[qinvokable]
        fn seek_ms(self: Pin<&mut PlayerBridge>, pos_ms: i64);

        #[qinvokable]
        fn seek_fraction(self: Pin<&mut PlayerBridge>, fraction: f64);

        #[qinvokable]
        fn set_volume_level(self: Pin<&mut PlayerBridge>, volume: f64);

        #[qinvokable]
        fn toggle_mute(self: Pin<&mut PlayerBridge>);

        #[qinvokable]
        fn toggle_shuffle(self: Pin<&mut PlayerBridge>);

        #[qinvokable]
        fn cycle_repeat(self: Pin<&mut PlayerBridge>);

        #[qinvokable]
        fn toggle_autoplay(self: Pin<&mut PlayerBridge>);

        #[qinvokable]
        fn play_queue_index(self: Pin<&mut PlayerBridge>, index: i32);

        #[qinvokable]
        fn move_queue_item(self: Pin<&mut PlayerBridge>, from_idx: i32, to_idx: i32);

        #[qinvokable]
        fn remove_queue_item(self: Pin<&mut PlayerBridge>, index: i32);

        #[qinvokable]
        fn clear_queue(self: Pin<&mut PlayerBridge>);

        #[qinvokable]
        fn clear_history(self: Pin<&mut PlayerBridge>);

        #[qinvokable]
        fn load_preview_mock(self: Pin<&mut PlayerBridge>);

        #[qinvokable]
        fn import_wvd_path(self: Pin<&mut PlayerBridge>, path: &QString);

        #[qinvokable]
        fn clear_wvd(self: Pin<&mut PlayerBridge>);

        #[qinvokable]
        fn set_track_favorited(self: Pin<&mut PlayerBridge>, favorited: bool);

        #[qinvokable]
        fn close_video(self: Pin<&mut PlayerBridge>);

        #[qinvokable]
        fn create_station(self: Pin<&mut PlayerBridge>, seed_id: &QString, seed_kind: &QString);

        #[qinvokable]
        fn report_video_ended(self: Pin<&mut PlayerBridge>);

        #[qinvokable]
        fn sync_video_progress(self: Pin<&mut PlayerBridge>, position_ms: i64, duration_ms: i64);

        #[qinvokable]
        fn sync_video_playing(self: Pin<&mut PlayerBridge>, playing: bool);

        #[qsignal]
        fn video_seek_requested(self: Pin<&mut PlayerBridge>, position_ms: i64);

        #[qinvokable]
        fn select_audio_quality(self: Pin<&mut PlayerBridge>, quality: &QString);

        #[qinvokable]
        fn toggle_sing_mode(self: Pin<&mut PlayerBridge>);

        #[qinvokable]
        fn enable_sing_on_the_fly(self: Pin<&mut PlayerBridge>);

        #[qinvokable]
        fn disable_sing_on_the_fly(self: Pin<&mut PlayerBridge>, delete_cache: bool);

        #[qinvokable]
        fn select_sing_backend(self: Pin<&mut PlayerBridge>, backend: &QString);
        #[qinvokable]
        fn select_sing_model(self: Pin<&mut PlayerBridge>, model: &QString);

        #[qinvokable]
        fn adjust_vocal_level(self: Pin<&mut PlayerBridge>, level: f64);

        #[qinvokable]
        fn set_playback_transitions(
            self: Pin<&mut PlayerBridge>,
            gapless: bool,
            crossfade_mode: &QString,
            crossfade_seconds: i32,
        );

        #[qinvokable]
        fn set_museic_eq(self: Pin<&mut PlayerBridge>, config_json: &QString);

        #[qinvokable]
        fn set_listening_history(self: &PlayerBridge, enabled: bool);

        #[qinvokable]
        fn set_sound_check(self: &PlayerBridge, enabled: bool);

        #[qinvokable]
        fn update_integrations_config(self: Pin<&mut PlayerBridge>, config_json: &QString);

        #[qinvokable]
        fn start_lastfm_auth(
            self: Pin<&mut PlayerBridge>,
            api_key: &QString,
            api_secret: &QString,
        );

        #[qinvokable]
        fn complete_lastfm_auth(
            self: Pin<&mut PlayerBridge>,
            api_key: &QString,
            api_secret: &QString,
            token: &QString,
        );

        #[qinvokable]
        fn disconnect_lastfm(self: Pin<&mut PlayerBridge>);
        #[qinvokable]
        fn set_dolby_passthrough(self: &PlayerBridge, enabled: bool);

        #[qinvokable]
        fn refresh_offline_stats(self: Pin<&mut PlayerBridge>);

        #[qinvokable]
        fn set_song_cache_settings(self: Pin<&mut PlayerBridge>, enabled: bool, max_mb: i32);

        #[qinvokable]
        fn clear_song_cache(self: Pin<&mut PlayerBridge>);

        #[qinvokable]
        fn download_track_json(self: Pin<&mut PlayerBridge>, track_json: &QString);

        #[qinvokable]
        fn remove_offline_download(self: Pin<&mut PlayerBridge>, track_id: &QString);

        #[qinvokable]
        fn clear_all_offline_downloads(self: Pin<&mut PlayerBridge>);

        #[qinvokable]
        fn verify_offline_lease(self: Pin<&mut PlayerBridge>);

        #[qinvokable]
        fn download_tracks_json(self: Pin<&mut PlayerBridge>, tracks_json: &QString);

        #[qinvokable]
        fn download_container_json(self: Pin<&mut PlayerBridge>, payload_json: &QString);

        #[qinvokable]
        fn remove_album_offline_downloads(self: Pin<&mut PlayerBridge>, album_key: &QString);

        #[qinvokable]
        fn remove_tracks_offline_json(self: Pin<&mut PlayerBridge>, track_ids_json: &QString);

        #[qinvokable]
        fn scan_cast_devices(self: Pin<&mut PlayerBridge>);

        #[qinvokable]
        fn connect_cast_device(self: Pin<&mut PlayerBridge>, device_id: &QString);

        #[qinvokable]
        fn connect_cast_manual(
            self: Pin<&mut PlayerBridge>,
            protocol: &QString,
            host: &QString,
            port: i32,
            name: &QString,
        );

        #[qinvokable]
        fn disconnect_cast(self: Pin<&mut PlayerBridge>);

        #[qinvokable]
        fn set_cast_tv_visuals(self: Pin<&mut PlayerBridge>, enabled: bool);

        #[qinvokable]
        fn set_cast_tv_video_config(self: Pin<&mut PlayerBridge>, width: i32, height: i32, fps: i32, bitrate_kbps: i32);
    }

    impl cxx_qt::Threading for PlayerBridge {}

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(bool, loading)]
        #[qproperty(bool, has_lyrics)]
        #[qproperty(bool, is_synced)]
        #[qproperty(bool, is_word_synced)]
        #[qproperty(QString, song_id)]
        #[qproperty(QString, language)]
        #[qproperty(QString, timing_mode)]
        #[qproperty(bool, has_translations)]
        #[qproperty(bool, has_transliterations)]
        #[qproperty(bool, show_translation)]
        #[qproperty(bool, show_transliteration)]
        #[qproperty(bool, translation_loading)]
        #[qproperty(bool, transliteration_loading)]
        #[qproperty(bool, offline_romanization_enabled)]
        #[qproperty(QString, lines_json)]
        #[qproperty(QString, agents_json)]
        #[qproperty(QString, songwriters_json)]
        #[qproperty(QString, lyrics_source)]
        #[qproperty(QString, lyrics_source_url)]
        #[qproperty(QString, lyrics_curator)]
        #[qproperty(QString, lyrics_curator_url)]
        #[qproperty(QString, active_provider)]
        #[qproperty(bool, external_lyrics_enabled)]
        #[qproperty(bool, prefer_external_lyrics)]
        #[qproperty(QString, preferred_provider)]
        #[qproperty(QString, custom_kpoe_url)]
        #[qproperty(QString, error_message)]
        #[qproperty(i32, active_line_index)]
        #[qproperty(i32, active_word_index)]
        #[qproperty(f64, active_word_progress)]
        #[qproperty(i32, active_bg_word_index)]
        #[qproperty(bool, snippet_loading)]
        #[qproperty(QString, snippet_json)]
        #[qproperty(QString, snippet_error)]
        type LyricsBridge = super::LyricsBridgeRust;

        #[qinvokable]
        fn load_for_track(self: Pin<&mut LyricsBridge>, song_id: &QString);

        #[qinvokable]
        fn update_playback_position(self: Pin<&mut LyricsBridge>, pos_ms: i64);

        #[qinvokable]
        fn set_translation_enabled(self: Pin<&mut LyricsBridge>, enabled: bool);

        #[qinvokable]
        fn set_transliteration_enabled(self: Pin<&mut LyricsBridge>, enabled: bool);

        #[qinvokable]
        fn set_offline_romanizer_enabled(self: Pin<&mut LyricsBridge>, enabled: bool);

        #[qinvokable]
        fn reload_with_provider(self: Pin<&mut LyricsBridge>, provider: &QString);

        #[qinvokable]
        fn update_lyrics_config(self: Pin<&mut LyricsBridge>, config_json: &QString);

        #[qinvokable]
        fn clear_lyrics_cache(self: Pin<&mut LyricsBridge>);

        #[qinvokable]
        fn request_translation(self: Pin<&mut LyricsBridge>, force_reload: bool);

        #[qinvokable]
        fn request_transliteration(self: Pin<&mut LyricsBridge>, force_reload: bool);

        #[qinvokable]
        fn set_drawer_open(self: Pin<&mut LyricsBridge>, open: bool);

        #[qinvokable]
        fn fetch_snippet(
            self: Pin<&mut LyricsBridge>,
            song_id: &QString,
            ts_ms: i64,
            te_ms: i64,
            tk: &QString,
            fallback_lines_json: &QString,
            title: &QString,
            artist: &QString,
            album: &QString,
            artwork_url: &QString,
        );

        #[qinvokable]
        fn load_mock_ttml_sample(self: Pin<&mut LyricsBridge>);
    }

    impl cxx_qt::Threading for LyricsBridge {}
}

use amuseic_api::activity::PlayActivityClient;
use amuseic_api::client::AmpClient;
use amuseic_api::endpoints;
use amuseic_api::pins::{self, PinResultStatus, PollConfig};
use amuseic_core::i18n::I18nCatalog;
use amuseic_core::models::{LockupItem, PageData, PinItem, ShelfSection, TrackItem};
use amuseic_core::router::Route;
use amuseic_musickit::controller::{MusicKitController, PersistedPlaybackState, PlaybackSnapshot};
use amuseic_musickit::instance::{MusicKitConfig, MusicKitInstance};
use amuseic_musickit::storekit::{
    AuthorizationStatus, CredentialStore, KeychainWithFallbackStore, StoreKit,
};
use amuseic_playback::{NativeHlsBackend, PlaybackBackend, WvdDeviceInfo};
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::PathBuf;
use std::pin::Pin;
use std::process::Command;
use std::sync::{Arc, OnceLock, RwLock as StdRwLock};
use tokio::runtime::Runtime;

fn shared_runtime() -> &'static Runtime {
    static RT: OnceLock<Runtime> = OnceLock::new();
    RT.get_or_init(|| Runtime::new().expect("tokio runtime must start"))
}

fn shared_client() -> &'static Arc<AmpClient> {
    static CLIENT: OnceLock<Arc<AmpClient>> = OnceLock::new();
    CLIENT.get_or_init(|| {
        let client = Arc::new(AmpClient::new().expect("reqwest client must build"));
        let client_clone = Arc::clone(&client);
        let sk = Arc::clone(shared_storekit());
        let renewer: amuseic_api::client::TokenRenewer = Arc::new(move || {
            let sk = Arc::clone(&sk);
            Box::pin(async move { sk.renew_user_token().await.ok() })
        });
        shared_runtime().block_on(client_clone.set_user_token_renewer(Some(renewer)));
        client
    })
}

fn shared_storekit() -> &'static Arc<StoreKit> {
    static SK: OnceLock<Arc<StoreKit>> = OnceLock::new();
    SK.get_or_init(|| {
        let store: Arc<dyn CredentialStore> = Arc::new(KeychainWithFallbackStore::default());
        Arc::new(StoreKit::new("", store))
    })
}

fn shared_hls_backend() -> &'static Arc<NativeHlsBackend> {
    static BACKEND: OnceLock<Arc<NativeHlsBackend>> = OnceLock::new();
    BACKEND.get_or_init(|| {
        let _guard = shared_runtime().enter();
        let http = reqwest::Client::builder()
            .connect_timeout(std::time::Duration::from_secs(10))
            .read_timeout(std::time::Duration::from_secs(30))
            .user_agent("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Safari/605.1.15")
            .build()
            .unwrap_or_default();
        Arc::new(NativeHlsBackend::new(http))
    })
}

fn shared_cast_manager() -> &'static Arc<amuseic_playback::CastManager> {
    static CAST: OnceLock<Arc<amuseic_playback::CastManager>> = OnceLock::new();
    CAST.get_or_init(|| {
        let _guard = shared_runtime().enter();
        let http = reqwest::Client::builder()
            .connect_timeout(std::time::Duration::from_secs(10))
            .timeout(std::time::Duration::from_secs(20))
            .user_agent("AMuseic/0.1")
            .build()
            .unwrap_or_default();
        let tap = shared_hls_backend().cast_tap();
        Arc::new(amuseic_playback::CastManager::new(http, tap))
    })
}

fn shared_controller() -> &'static Arc<MusicKitController> {
    static CTRL: OnceLock<Arc<MusicKitController>> = OnceLock::new();
    CTRL.get_or_init(|| {
        let _guard = shared_runtime().enter();
        let (sf, _) = current_locale();
        let sk = Arc::clone(shared_storekit());
        let instance = Arc::clone(MusicKitInstance::configure(
            MusicKitConfig {
                storefront: sf,
                autoplay_enabled: true,
                ..Default::default()
            },
            sk,
        ));
        let backend: Arc<dyn PlaybackBackend> = Arc::clone(shared_hls_backend()) as Arc<dyn PlaybackBackend>;
        let http = reqwest::Client::builder()
            .connect_timeout(std::time::Duration::from_secs(10))
            .timeout(std::time::Duration::from_secs(20))
            .user_agent("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Safari/605.1.15")
            .build()
            .unwrap_or_default();
        let activity = PlayActivityClient::new(
            http,
            amuseic_api::activity::DEFAULT_PLAY_ACTIVITY_URL,
        );
        MusicKitController::new(instance, Arc::clone(shared_client()), backend, activity)
    })
}

#[derive(Debug, Clone)]
struct LocaleState {
    storefront: String,
    ui_language: String,
    language: String,
    supported_languages: Vec<String>,
    default_language: Option<String>,
}

fn fallback_storefront_languages(sf: &str) -> &'static [&'static str] {
    match sf {
        "id" => &["id", "en-GB"],
        "us" => &[
            "en-US", "es-MX", "ar", "ru", "zh-Hans-CN", "fr-FR", "ko", "pt-BR", "vi", "zh-Hant-TW",
        ],
        "gb" => &["en-GB"],
        "au" => &["en-AU"],
        "ca" => &["en-CA", "fr-CA"],
        "jp" => &["ja", "en-US"],
        "kr" => &["ko", "en-GB"],
        "cn" => &["zh-Hans-CN", "en-GB"],
        "hk" => &["zh-Hant-HK", "en-GB"],
        "tw" => &["zh-Hant-TW", "en-GB"],
        "fr" => &["fr-FR", "en-GB"],
        "de" => &["de-DE", "en-GB"],
        "ch" => &["de-CH", "fr-FR", "it", "en-GB"],
        "es" => &["es-ES", "en-GB"],
        "mx" => &["es-MX", "en-GB"],
        "it" => &["it", "en-GB"],
        "nl" => &["nl", "en-GB"],
        "br" => &["pt-BR", "en-GB"],
        "pt" => &["pt-PT", "en-GB"],
        "ru" => &["ru", "en-GB"],
        "kz" => &["ru", "en-GB"],
        "th" => &["th", "en-GB"],
        "vn" => &["vi", "en-GB"],
        "tr" => &["tr", "en-GB"],
        "ua" => &["uk", "en-GB"],
        "pl" => &["pl", "en-GB"],
        "se" => &["sv", "en-GB"],
        "dk" => &["da", "en-GB"],
        "fi" => &["fi", "en-GB"],
        "no" => &["nb", "en-GB"],
        "gr" => &["el", "en-GB"],
        "hu" => &["hu", "en-GB"],
        "cz" => &["cs", "en-GB"],
        "sa" => &["ar", "en-GB"],
        "il" => &["he", "en-GB"],
        "in" => &["en-GB", "hi"],
        "my" => &["ms", "en-GB"],
        _ => &["en-GB", "en-US"],
    }
}

fn normalize_amp_language(
    sf: &str,
    requested: &str,
    supported: &[String],
    default_lang: Option<&str>,
) -> String {
    let candidates: Vec<&str> = if !supported.is_empty() {
        supported.iter().map(String::as_str).collect()
    } else {
        fallback_storefront_languages(sf).to_vec()
    };

    let req = requested.trim();
    if !req.is_empty() {
        // 1. Exact match (case-insensitive)
        if let Some(exact) = candidates.iter().find(|t| t.eq_ignore_ascii_case(req)) {
            return (*exact).to_owned();
        }
        // 2. Match on primary language subtag (e.g. "en-US" -> "en-GB" on id, "fr" -> "fr-FR")
        let req_base = req.split(['-', '_']).next().unwrap_or(req);
        if let Some(by_base) = candidates
            .iter()
            .find(|t| t.split(['-', '_']).next().unwrap_or(t).eq_ignore_ascii_case(req_base))
        {
            return (*by_base).to_owned();
        }
    }

    if let Some(def) = default_lang.map(str::trim).filter(|s| !s.is_empty()) {
        return def.to_owned();
    }
    candidates
        .first()
        .copied()
        .unwrap_or("en-GB")
        .to_owned()
}

fn detect_system_locale() -> String {
    let mac_lang = qobject::amuseic_preferred_language().to_string();
    if !mac_lang.trim().is_empty() {
        return mac_lang.trim().to_owned();
    }
    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(val) = std::env::var(var) {
            let trimmed = val.trim();
            if !trimmed.is_empty() && trimmed != "C" && trimmed != "POSIX" {
                let base = trimmed
                    .split('.')
                    .next()
                    .unwrap_or(trimmed)
                    .split('@')
                    .next()
                    .unwrap_or(trimmed);
                if !base.is_empty() {
                    return base.to_owned();
                }
            }
        }
    }
    "en-GB".to_owned()
}

fn resolve_startup_locale() -> String {
    if let Some(path) = settings_file_path() {
        if let Ok(raw) = std::fs::read_to_string(path) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
                if let Some(lang) = val.get("appLanguage").and_then(|v| v.as_str()) {
                    let trimmed = lang.trim();
                    if !trimmed.is_empty() && !trimmed.eq_ignore_ascii_case("auto") {
                        return trimmed.to_owned();
                    }
                }
            }
        }
    }
    detect_system_locale()
}

fn resolve_startup_storefront(resolved_lang: &str) -> String {
    if let Some(path) = settings_file_path() {
        if let Ok(raw) = std::fs::read_to_string(path) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
                if let Some(sf) = val.get("authStorefront").and_then(|v| v.as_str()) {
                    let trimmed = sf.trim().to_ascii_lowercase();
                    if !trimmed.is_empty() {
                        return trimmed;
                    }
                }
            }
        }
    }
    match resolved_lang {
        "id" => "id",
        "ja" => "jp",
        "ko" => "kr",
        "zh-Hans-CN" => "cn",
        "zh-Hant-HK" => "hk",
        "zh-Hant-TW" => "tw",
        "en-GB" => "gb",
        "en-AU" => "au",
        "fr" => "fr",
        "fr-CA" => "ca",
        "de" => "de",
        "es-ES" => "es",
        "es" => "mx",
        "it" => "it",
        "nl" => "nl",
        "pt-BR" => "br",
        "pt-PT" => "pt",
        "ru" => "ru",
        "th" => "th",
        "vi" => "vn",
        "tr" => "tr",
        "uk" => "ua",
        "pl" => "pl",
        "sv" => "se",
        "da" => "dk",
        "fi" => "fi",
        "nb" => "no",
        "el" => "gr",
        "hu" => "hu",
        "cs" => "cz",
        "ar" => "sa",
        "he" => "il",
        "hi" => "in",
        "ms" => "my",
        _ => amuseic_core::DEFAULT_STOREFRONT,
    }
    .to_owned()
}

fn shared_locale() -> &'static StdRwLock<LocaleState> {
    static LOCALE: OnceLock<StdRwLock<LocaleState>> = OnceLock::new();
    LOCALE.get_or_init(|| {
        let initial = resolve_startup_locale();
        let resolved = I18nCatalog::for_locale(&initial)
            .map(|c| c.locale().to_owned())
            .unwrap_or_else(|_| "en-GB".to_owned());
        let storefront = resolve_startup_storefront(&resolved);
        let api_lang = normalize_amp_language(&storefront, &resolved, &[], None);
        StdRwLock::new(LocaleState {
            storefront,
            ui_language: resolved,
            language: api_lang,
            supported_languages: Vec::new(),
            default_language: None,
        })
    })
}

fn current_locale() -> (String, String) {
    let g = shared_locale().read().unwrap();
    (g.storefront.clone(), g.language.clone())
}

fn set_shared_locale(sf: &str, lang: &str) {
    let mut g = shared_locale().write().unwrap();
    let sf_changed = !sf.trim().is_empty() && g.storefront != sf.trim().to_ascii_lowercase();
    if !sf.trim().is_empty() {
        g.storefront = sf.trim().to_ascii_lowercase();
    }
    if sf_changed {
        g.supported_languages.clear();
        g.default_language = None;
    }
    if !lang.trim().is_empty() {
        g.ui_language = lang.trim().to_owned();
    }
    g.language = normalize_amp_language(
        &g.storefront,
        &g.ui_language,
        &g.supported_languages,
        g.default_language.as_deref(),
    );
}

async fn sync_storefront_supported_languages(client: &AmpClient) {
    let (_, lang) = current_locale();
    if let Ok(val) = amuseic_api::extended_endpoints::fetch_me_storefront(client, &lang).await {
        if let Some(attrs) = val
            .get("data")
            .and_then(|d| d.as_array())
            .and_then(|arr| arr.first())
            .and_then(|item| item.get("attributes"))
        {
            let supported: Vec<String> = attrs
                .get("supportedLanguageTags")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|x| x.as_str().map(ToOwned::to_owned))
                        .collect()
                })
                .unwrap_or_default();
            let default_lang = attrs
                .get("defaultLanguageTag")
                .and_then(|v| v.as_str())
                .map(ToOwned::to_owned);
            let mut g = shared_locale().write().unwrap();
            if !supported.is_empty() {
                g.supported_languages = supported;
            }
            if default_lang.is_some() {
                g.default_language = default_lang;
            }
            g.language = normalize_amp_language(
                &g.storefront,
                &g.ui_language,
                &g.supported_languages,
                g.default_language.as_deref(),
            );
        }
    }
}

fn session_boot_gate() -> &'static (std::sync::atomic::AtomicBool, tokio::sync::Notify) {
    static GATE: OnceLock<(std::sync::atomic::AtomicBool, tokio::sync::Notify)> = OnceLock::new();
    GATE.get_or_init(|| {
        (
            std::sync::atomic::AtomicBool::new(false),
            tokio::sync::Notify::new(),
        )
    })
}

fn mark_session_boot_ready() {
    let (done, notify) = session_boot_gate();
    done.store(true, std::sync::atomic::Ordering::Release);
    notify.notify_waiters();
}

async fn wait_for_session_boot() {
    let (done, notify) = session_boot_gate();
    if done.load(std::sync::atomic::Ordering::Acquire) {
        return;
    }
    let _ = tokio::time::timeout(std::time::Duration::from_secs(3), notify.notified()).await;
}

fn is_mock_auth_enabled() -> bool {
    std::env::var("AMUSEIC_MOCK_AUTH").is_ok_and(|v| v == "1" || v.eq_ignore_ascii_case("true"))
}

fn mock_auth_state() -> &'static StdRwLock<bool> {
    static MOCK_AUTH: OnceLock<StdRwLock<bool>> = OnceLock::new();
    MOCK_AUTH.get_or_init(|| StdRwLock::new(is_mock_auth_enabled()))
}

fn mock_pins_state() -> &'static StdRwLock<Vec<PinItem>> {
    static MOCK_PINS: OnceLock<StdRwLock<Vec<PinItem>>> = OnceLock::new();
    MOCK_PINS.get_or_init(|| {
        StdRwLock::new(vec![
            PinItem {
                id: "l.pin1".into(),
                kind: "library-albums".into(),
                title: "Random Access Memories".into(),
                subtitle: "Daft Punk".into(),
                artwork_url: String::new(),
                route_path: "/library/albums/l.pin1".into(),
                default_action: "play".into(),
                can_edit: true,
                is_explicit: false,
                position_id: "pos-1".into(),
            },
            PinItem {
                id: "p.pin2".into(),
                kind: "library-playlists".into(),
                title: "Late Night Focus".into(),
                subtitle: "Playlist".into(),
                artwork_url: String::new(),
                route_path: "/library/playlist/p.pin2".into(),
                default_action: "shuffle".into(),
                can_edit: true,
                is_explicit: false,
                position_id: "pos-2".into(),
            },
        ])
    })
}

fn settings_file_path() -> Option<std::path::PathBuf> {
    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            return Some(
                std::path::PathBuf::from(home)
                    .join("Library")
                    .join("Application Support")
                    .join("amuseic")
                    .join("settings.json"),
            );
        }
    }
    #[cfg(target_os = "windows")]
    {
        if let Ok(appdata) = std::env::var("APPDATA") {
            if !appdata.trim().is_empty() {
                return Some(
                    std::path::PathBuf::from(appdata)
                        .join("amuseic")
                        .join("settings.json"),
                );
            }
        }
        if let Ok(profile) = std::env::var("USERPROFILE") {
            if !profile.trim().is_empty() {
                return Some(
                    std::path::PathBuf::from(profile)
                        .join(".config")
                        .join("amuseic")
                        .join("settings.json"),
                );
            }
        }
    }
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.trim().is_empty() {
            return Some(
                std::path::PathBuf::from(xdg)
                    .join("amuseic")
                    .join("settings.json"),
            );
        }
    }
    std::env::var("HOME").ok().map(|h| {
        std::path::PathBuf::from(h)
            .join(".config")
            .join("amuseic")
            .join("settings.json")
    })
}


fn playback_state_file_path() -> Option<std::path::PathBuf> {
    settings_file_path().map(|p| p.with_file_name("playback_state.json"))
}

fn search_history_file_path() -> Option<std::path::PathBuf> {
    settings_file_path().map(|p| p.with_file_name("search_history.json"))
}

fn load_persisted_playback_state() -> Option<PersistedPlaybackState> {
    let path = playback_state_file_path()?;
    let raw = std::fs::read_to_string(&path).ok()?;
    serde_json::from_str(&raw).ok()
}

fn save_persisted_playback_state(state: &PersistedPlaybackState) {
    let Some(path) = playback_state_file_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string(state) {
        let _ = std::fs::write(&path, json);
    }
}

pub struct AppBridgeRust {
    app_title: QString,
    is_playing: bool,
    is_shuffled: bool,
    repeat_mode: i32,
    volume: f64,
    is_muted: bool,
    lyrics_open: bool,
    queue_open: bool,
    i18n_revision: i32,
    active_locale: QString,
    i18n: I18nCatalog,
}

impl Default for AppBridgeRust {
    fn default() -> Self {
        let initial = resolve_startup_locale();
        let i18n = I18nCatalog::for_locale(&initial)
            .unwrap_or_else(|_| I18nCatalog::en_gb().expect("bundled en-GB.json must load"));
        let active_locale = i18n.locale().to_owned();
        Self {
            app_title: QString::from("AMuseic"),
            is_playing: false,
            is_shuffled: false,
            repeat_mode: 0,
            volume: 0.8,
            is_muted: false,
            lyrics_open: false,
            queue_open: false,
            i18n_revision: 0,
            active_locale: QString::from(&active_locale),
            i18n,
        }
    }
}

impl qobject::AppBridge {
    pub fn set_app_language(mut self: Pin<&mut Self>, locale_code: &QString) {
        let raw = locale_code.to_string();
        let trimmed = raw.trim();
        let target = if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("auto") {
            detect_system_locale()
        } else {
            trimmed.to_owned()
        };
        if let Ok(catalog) = I18nCatalog::for_locale(&target) {
            let resolved = catalog.locale().to_owned();
            let (sf, _) = current_locale();
            set_shared_locale(&sf, &resolved);
            let (eff_sf, eff_lang) = current_locale();
            let client = Arc::clone(shared_client());
            let ctrl = Arc::clone(shared_controller());
            shared_runtime().spawn(async move {
                client.clear_cache().await;
                ctrl.set_locale(&eff_sf, &eff_lang).await;
            });
            self.as_mut().rust_mut().i18n = catalog;
            self.as_mut().set_active_locale(QString::from(&resolved));
            let next_rev = *self.i18n_revision() + 1;
            self.as_mut().set_i18n_revision(next_rev);
        }
    }

    pub fn available_languages_json(&self) -> QString {
        let items: Vec<serde_json::Value> = I18nCatalog::available_locales()
            .iter()
            .map(|(code, label)| serde_json::json!({ "value": code, "label": label }))
            .collect();
        QString::from(&serde_json::to_string(&items).unwrap_or_else(|_| "[]".to_owned()))
    }
    pub fn translate(&self, key: &QString, vars_json: &QString) -> QString {
        let key_str = key.to_string();
        if vars_json.is_empty() {
            return QString::from(&self.i18n.t(&key_str, &[]));
        }
        let vars_str = vars_json.to_string();
        if vars_str.trim().is_empty() {
            return QString::from(&self.i18n.t(&key_str, &[]));
        }
        let parsed: HashMap<String, String> = serde_json::from_str(&vars_str).unwrap_or_default();
        let pairs: Vec<(&str, &str)> = parsed
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        QString::from(&self.i18n.t(&key_str, &pairs))
    }

    pub fn plural(&self, base_key: &QString, count: i32, vars_json: &QString) -> QString {
        let key_str = base_key.to_string();
        let n = count.max(0) as usize;
        if vars_json.is_empty() {
            return QString::from(&self.i18n.plural(&key_str, n, &[]));
        }
        let vars_str = vars_json.to_string();
        if vars_str.trim().is_empty() {
            return QString::from(&self.i18n.plural(&key_str, n, &[]));
        }
        let parsed: HashMap<String, String> = serde_json::from_str(&vars_str).unwrap_or_default();
        let pairs: Vec<(&str, &str)> = parsed
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        QString::from(&self.i18n.plural(&key_str, n, &pairs))
    }

    pub fn resolve_route(&self, path: &QString) -> QString {
        let route = Route::parse(&path.to_string());
        QString::from(&route.canonical_path())
    }

    pub fn window_chrome_mode(&self) -> QString {
        #[cfg(target_os = "macos")]
        {
            return QString::from("macos");
        }
        #[cfg(not(target_os = "macos"))]
        {
            if std::env::var("AMUSEIC_NATIVE_WINDOW")
                .map(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes"))
                .unwrap_or(false)
            {
                return QString::from("native");
            }
            #[cfg(target_os = "windows")]
            {
                return QString::from("windows-expanded");
            }
            #[cfg(not(target_os = "windows"))]
            {
                let has_tiling_sock = std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some()
                    || std::env::var_os("SWAYSOCK").is_some()
                    || std::env::var_os("I3SOCK").is_some();
                let desktop = ["XDG_CURRENT_DESKTOP", "XDG_SESSION_DESKTOP", "DESKTOP_SESSION"]
                    .iter()
                    .filter_map(|k| std::env::var(k).ok())
                    .collect::<Vec<_>>()
                    .join(":")
                    .to_ascii_lowercase();
                let is_tiling_wm = has_tiling_sock
                    || [
                        "hyprland",
                        "sway",
                        "i3",
                        "bspwm",
                        "dwm",
                        "river",
                        "niri",
                        "awesome",
                        "qtile",
                        "xmonad",
                        "herbstluftwm",
                        "leftwm",
                    ]
                    .iter()
                    .any(|wm| desktop.split(':').any(|part| part.trim() == *wm));
                if is_tiling_wm {
                    return QString::from("linux-tiling");
                }
                return QString::from("linux-csd");
            }
        }
    }

    pub fn configure_window(&self) {
        use cxx_qt::Threading;
        static MENU_THREAD: std::sync::OnceLock<cxx_qt::CxxQtThread<qobject::AppBridge>> =
            std::sync::OnceLock::new();
        static MENU_CB_REGISTERED: std::sync::Once = std::sync::Once::new();

        unsafe extern "C" {
            fn amuseic_set_menu_action_callback(cb: extern "C" fn(*const std::ffi::c_char));
        }

        extern "C" fn on_macos_menu_action(action_id: *const std::ffi::c_char) {
            if action_id.is_null() {
                return;
            }
            let Ok(action) = unsafe { std::ffi::CStr::from_ptr(action_id) }.to_str() else {
                return;
            };
            let action = action.to_owned();
            if let Some(qt_thread) = MENU_THREAD.get() {
                let _ = qt_thread.queue(move |mut qobj| {
                    qobj.as_mut().menu_action(QString::from(&action));
                });
            }
        }

        let _ = MENU_THREAD.set(self.qt_thread());
        MENU_CB_REGISTERED.call_once(|| unsafe {
            amuseic_set_menu_action_callback(on_macos_menu_action);
        });
        qobject::amuseic_configure_macos_windows();
    }

    pub fn set_keep_awake(&self, enabled: bool) {
        qobject::amuseic_set_keep_awake(enabled);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update_macos_menu_state(
        &self,
        has_track: bool,
        is_playing: bool,
        is_shuffled: bool,
        repeat_mode: i32,
        autoplay_enabled: bool,
        is_muted: bool,
        lyrics_open: bool,
        queue_open: bool,
        miniplayer_open: bool,
        track_is_favorited: bool,
        has_album: bool,
        has_artist: bool,
        can_go_back: bool,
        can_go_forward: bool,
        is_authenticated: bool,
        user_display_name: &QString,
    ) {
        qobject::amuseic_update_macos_menu_state(
            has_track,
            is_playing,
            is_shuffled,
            repeat_mode,
            autoplay_enabled,
            is_muted,
            lyrics_open,
            queue_open,
            miniplayer_open,
            track_is_favorited,
            has_album,
            has_artist,
            can_go_back,
            can_go_forward,
            is_authenticated,
            user_display_name,
        );
    }

    pub fn load_settings_json(&self) -> QString {
        let Some(path) = settings_file_path() else {
            return QString::from("");
        };
        match std::fs::read_to_string(&path) {
            Ok(content) => QString::from(&content),
            Err(_) => QString::from(""),
        }
    }

    pub fn save_settings_json(&self, json: &QString) {
        let Some(path) = settings_file_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(&path, json.to_string());
    }

    pub fn load_search_history_json(&self) -> QString {
        let Some(path) = search_history_file_path() else {
            return QString::from("[]");
        };
        match std::fs::read_to_string(&path) {
            Ok(content) => QString::from(&content),
            Err(_) => QString::from("[]"),
        }
    }

    pub fn save_search_history_json(&self, json: &QString) {
        let Some(path) = search_history_file_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(&path, json.to_string());
    }

    pub fn clear_cache(&self) {
        unsafe extern "C" {
            fn amuseic_clear_image_cache();
        }
        unsafe {
            amuseic_clear_image_cache();
        }
        crate::animated_artwork_cache::clear_cache();
    }

    pub fn cached_video_url(&self, url: &QString) -> QString {
        let raw = url.to_string();
        QString::from(&crate::animated_artwork_cache::cached_url(
            &raw,
            shared_runtime().handle(),
        ))
    }

    pub fn toggle_play(self: Pin<&mut Self>) {
        let next = !*self.is_playing();
        self.set_is_playing(next);
    }

    pub fn toggle_shuffle(self: Pin<&mut Self>) {
        let next = !*self.is_shuffled();
        self.set_is_shuffled(next);
    }

    pub fn cycle_repeat(self: Pin<&mut Self>) {
        let next = (*self.repeat_mode() + 1) % 3;
        self.set_repeat_mode(next);
    }

    pub fn toggle_mute(self: Pin<&mut Self>) {
        let next = !*self.is_muted();
        self.set_is_muted(next);
    }
}


pub struct RouterBridgeRust {
    current_path: QString,
    can_go_back: bool,
    can_go_forward: bool,
    back_stack: Vec<String>,
    forward_stack: Vec<String>,
}

impl Default for RouterBridgeRust {
    fn default() -> Self {
        Self {
            current_path: QString::from("/new"),
            can_go_back: false,
            can_go_forward: false,
            back_stack: Vec::new(),
            forward_stack: Vec::new(),
        }
    }
}

impl qobject::RouterBridge {
    pub fn navigate(mut self: Pin<&mut Self>, path: &QString) -> QString {
        let resolved = Route::parse(&path.to_string()).canonical_path();
        let cur = self.current_path().to_string();
        if resolved != cur {
            let stack = &mut self.as_mut().rust_mut().back_stack;
            stack.push(cur);
            if stack.len() > 100 {
                let excess = stack.len() - 100;
                stack.drain(0..excess);
            }
            self.as_mut().rust_mut().forward_stack.clear();
            self.as_mut().set_current_path(QString::from(&resolved));
            self.as_mut().sync_flags();
        }
        QString::from(&resolved)
    }

    pub fn go_back(mut self: Pin<&mut Self>) -> QString {
        if let Some(prev) = self.as_mut().rust_mut().back_stack.pop() {
            let cur = self.current_path().to_string();
            self.as_mut().rust_mut().forward_stack.push(cur);
            self.as_mut().set_current_path(QString::from(&prev));
            self.as_mut().sync_flags();
            return QString::from(&prev);
        }
        self.current_path().clone()
    }

    pub fn go_forward(mut self: Pin<&mut Self>) -> QString {
        if let Some(next) = self.as_mut().rust_mut().forward_stack.pop() {
            let cur = self.current_path().to_string();
            self.as_mut().rust_mut().back_stack.push(cur);
            self.as_mut().set_current_path(QString::from(&next));
            self.as_mut().sync_flags();
            return QString::from(&next);
        }
        self.current_path().clone()
    }

    fn sync_flags(mut self: Pin<&mut Self>) {
        let back = !self.back_stack.is_empty();
        let fwd = !self.forward_stack.is_empty();
        self.as_mut().set_can_go_back(back);
        self.as_mut().set_can_go_forward(fwd);
    }
}


#[derive(Debug, Deserialize)]
struct AuthHelperOutput {
    status: String,
    #[serde(rename = "userToken")]
    user_token: Option<String>,
    restricted: Option<bool>,
    cid: Option<String>,
}

pub struct AuthBridgeRust {
    is_authenticated: bool,
    authorization_status: i32,
    auth_busy: bool,
    auth_error: QString,
    storefront: QString,
    language: QString,
    user_display_name: QString,
    user_handle: QString,
    user_avatar_url: QString,
    has_subscription: bool,
    pins_json: QString,
    playlists_json: QString,
    max_pins_reached: bool,
    library_revision: i32,
    social_profile_editor_json: QString,
    social_badging_json: QString,
    social_busy: bool,
    social_status_message: QString,
    social_revision: i32,
}

impl Default for AuthBridgeRust {
    fn default() -> Self {
        let (sf, lang) = current_locale();
        Self {
            is_authenticated: false,
            authorization_status: AuthorizationStatus::NotDetermined as i32,
            auth_busy: false,
            auth_error: QString::default(),
            storefront: QString::from(&sf),
            language: QString::from(&lang),
            user_display_name: QString::default(),
            user_handle: QString::default(),
            user_avatar_url: QString::default(),
            has_subscription: false,
            pins_json: QString::from("[]"),
            playlists_json: QString::from("[]"),
            max_pins_reached: false,
            library_revision: 0,
            social_profile_editor_json: QString::from("{}"),
            social_badging_json: QString::from("{}"),
            social_busy: false,
            social_status_message: QString::default(),
            social_revision: 0,
        }
    }
}

impl qobject::AuthBridge {
    pub fn init_session(self: Pin<&mut Self>) {
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        let sk = Arc::clone(shared_storekit());

        shared_runtime().spawn(async move {
            if is_mock_auth_enabled() {
                *mock_auth_state().write().unwrap() = true;
                mark_session_boot_ready();
                let pins = mock_pins_state().read().unwrap().clone();
                let playlists = mock_playlists_list();
                let pins_json = serde_json::to_string(&pins).unwrap_or_else(|_| "[]".into());
                let playlists_json =
                    serde_json::to_string(&playlists).unwrap_or_else(|_| "[]".into());
                let _ = qt_thread.queue(move |mut qobj| {
                    qobj.as_mut().set_is_authenticated(true);
                    qobj.as_mut()
                        .set_authorization_status(AuthorizationStatus::Authorized as i32);
                    qobj.as_mut().set_user_display_name(QString::from("Apple Account"));
                    qobj.as_mut().set_user_handle(QString::from("@amuseic"));
                    qobj.as_mut().set_user_avatar_url(QString::from(
                        "https://is1-ssl.mzstatic.com/image/thumb/vJ-FAXn5A8y33QNcOF80wg/120x120bb.jpg"
                    ));
                    qobj.as_mut().set_has_subscription(true);
                    qobj.as_mut().set_pins_json(QString::from(&pins_json));
                    qobj.as_mut().set_playlists_json(QString::from(&playlists_json));
                });
                return;
            }

            if let Ok(dev) = client.developer_token(false).await {
                sk.set_developer_token(dev).await;
                shared_controller().record_online_checkin();
            }
            let status = sk.authorization_status().await;
            let ut = sk.user_token().await;
            let (_, lang) = current_locale();

            if let Some(tok) = ut.filter(|_| status.is_authorized()) {
                let sf = sk.storefront_country_code().await;
                set_shared_locale(&sf, &lang);
                client.set_user_token(Some(tok)).await;
                sync_storefront_supported_languages(&client).await;
                let (eff_sf, eff_lang) = current_locale();
                shared_controller().set_locale(&eff_sf, &eff_lang).await;
                mark_session_boot_ready();

                let sf_imm = sf.clone();
                let _ = qt_thread.queue(move |mut qobj| {
                    qobj.as_mut().set_is_authenticated(true);
                    qobj.as_mut().set_authorization_status(status as i32);
                    qobj.as_mut().set_storefront(QString::from(&sf_imm));
                });

                let (cur_sf, lang) = current_locale();
                let (summary, pins_res, playlists_res, badging_res) = tokio::join!(
                    sk.me(),
                    pins::get_library_pins(&client, &lang),
                    endpoints::fetch_library_all_playlists(&client, &lang),
                    endpoints::fetch_resolved_social_badging_map(&client, &cur_sf, &lang, false),
                );
                let summary = summary.ok();
                let pins = pins_res.unwrap_or_default();
                let playlists = playlists_res
                    .ok()
                    .and_then(|p| p.shelves.into_iter().next())
                    .map(|s| s.items)
                    .unwrap_or_default();
                let social_badging = match badging_res {
                    Ok(v) => v,
                    Err(e) => {
                        log_error("social", &format!("Social badging fetch failed: {e}"));
                        serde_json::json!({})
                    }
                };
                let active_status = sk.authorization_status().await;
                let sf_after = sk.storefront_country_code().await;
                set_shared_locale(&sf_after, &lang);

                let pins_json = serde_json::to_string(&pins).unwrap_or_else(|_| "[]".into());
                let playlists_json =
                    serde_json::to_string(&playlists).unwrap_or_else(|_| "[]".into());
                let social_badging_json =
                    serde_json::to_string(&social_badging).unwrap_or_else(|_| "{}".into());
                let is_auth = active_status.is_authorized();

                let _ = qt_thread.queue(move |mut qobj| {
                    qobj.as_mut().set_is_authenticated(is_auth);
                    qobj.as_mut().set_authorization_status(active_status as i32);
                    qobj.as_mut().set_storefront(QString::from(&sf_after));
                    if let Some(s) = summary {
                        qobj.as_mut()
                            .set_user_display_name(QString::from(&s.display_name));
                        qobj.as_mut().set_user_handle(QString::from(&s.handle));
                        qobj.as_mut().set_user_avatar_url(QString::from(&s.avatar_url));
                        qobj.as_mut().set_has_subscription(s.subscription_active);
                    }
                    qobj.as_mut().set_pins_json(QString::from(&pins_json));
                    qobj.as_mut()
                        .set_playlists_json(QString::from(&playlists_json));
                    qobj.as_mut()
                        .set_social_badging_json(QString::from(&social_badging_json));
                });
            } else {
                mark_session_boot_ready();
            }
        });
    }

    pub fn launch_oauth_sign_in(mut self: Pin<&mut Self>) {
        self.as_mut().set_auth_busy(true);
        self.as_mut().set_auth_error(QString::default());
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        let sk = Arc::clone(shared_storekit());

        shared_runtime().spawn(async move {
            let dev_tok = client.developer_token(false).await.unwrap_or_default();
            sk.set_developer_token(&dev_tok).await;
            let auth_url = sk.authorize_url().await;

            let helper_res =
                tokio::task::spawn_blocking(move || run_auth_helper(&auth_url, &dev_tok))
                    .await
                    .unwrap_or_else(|e| Err(format!("Auth helper task panicked: {e}")));

            match helper_res {
                Ok(out) if out.status == "authorized" => {
                    if let Some(token) = out.user_token {
                        match sk
                            .apply_credentials(&token, out.restricted, out.cid.as_deref(), None)
                            .await
                        {
                            Ok(_) => {
                                hydrate_after_auth(client, sk, qt_thread).await;
                            }
                            Err(e) => {
                                queue_auth_error(qt_thread, e.to_string());
                            }
                        }
                    } else {
                        queue_auth_error(qt_thread, "Sign-in returned empty user token".into());
                    }
                }
                Ok(out) => {
                    let msg = match out.status.as_str() {
                        "declined" => "Sign in was declined.",
                        "unavailable" => "Apple Music authorization is currently unavailable.",
                        _ => "",
                    };
                    let msg = msg.to_owned();
                    let _ = qt_thread.queue(move |mut qobj| {
                        qobj.as_mut().set_auth_busy(false);
                        qobj.as_mut().set_auth_error(QString::from(&msg));
                    });
                }
                Err(err) => queue_auth_error(qt_thread, err),
            }
        });
    }

    pub fn import_user_token(mut self: Pin<&mut Self>, token: &QString, storefront: &QString) {
        let tok_str = token.to_string().trim().to_owned();
        let sf_str = storefront.to_string().trim().to_ascii_lowercase();
        if tok_str.is_empty() {
            self.as_mut()
                .set_auth_error(QString::from("Please enter a valid Media User Token."));
            return;
        }
        self.as_mut().set_auth_busy(true);
        self.as_mut().set_auth_error(QString::default());
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        let sk = Arc::clone(shared_storekit());

        shared_runtime().spawn(async move {
            let dev_tok = client.developer_token(false).await.unwrap_or_default();
            sk.set_developer_token(&dev_tok).await;
            let sf_opt = (!sf_str.is_empty()).then_some(sf_str.as_str());
            match sk.apply_credentials(&tok_str, None, None, sf_opt).await {
                Ok(_) => hydrate_after_auth(client, sk, qt_thread).await,
                Err(e) => queue_auth_error(qt_thread, e.to_string()),
            }
        });
    }

    pub fn sign_out(mut self: Pin<&mut Self>) {
        self.as_mut().set_auth_busy(true);
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        let sk = Arc::clone(shared_storekit());

        shared_runtime().spawn(async move {
            *mock_auth_state().write().unwrap() = false;
            sk.revoke_user_token().await;
            client.set_user_token(None).await;
            let _ = qt_thread.queue(move |mut qobj| {
                qobj.as_mut().set_auth_busy(false);
                qobj.as_mut().set_is_authenticated(false);
                qobj.as_mut()
                    .set_authorization_status(AuthorizationStatus::NotDetermined as i32);
                qobj.as_mut().set_user_display_name(QString::default());
                qobj.as_mut().set_user_handle(QString::default());
                qobj.as_mut().set_user_avatar_url(QString::default());
                qobj.as_mut().set_has_subscription(false);
                qobj.as_mut().set_pins_json(QString::from("[]"));
                qobj.as_mut().set_playlists_json(QString::from("[]"));
                qobj.as_mut().set_social_badging_json(QString::from("{}"));
                qobj.as_mut()
                    .set_social_profile_editor_json(QString::from("{}"));
                qobj.as_mut().set_social_status_message(QString::default());
                log_info("auth", "Signed out");
            });
        });
    }

    pub fn set_locale(mut self: Pin<&mut Self>, storefront: &QString, language: &QString) {
        let sf = storefront.to_string().trim().to_ascii_lowercase();
        let lang = language.to_string().trim().to_owned();
        if sf.is_empty() {
            return;
        }
        let effective_lang = if lang.is_empty() {
            "en-GB".to_owned()
        } else {
            lang
        };
        set_shared_locale(&sf, &effective_lang);
        let (eff_sf, eff_lang) = current_locale();
        self.as_mut().set_storefront(QString::from(&eff_sf));
        self.as_mut().set_language(QString::from(&eff_lang));

        let sk = Arc::clone(shared_storekit());
        let client = Arc::clone(shared_client());
        let ctrl = Arc::clone(shared_controller());
        shared_runtime().spawn(async move {
            sk.set_storefront_country_code(&eff_sf).await;
            client.clear_cache().await;
            ctrl.set_locale(&eff_sf, &eff_lang).await;
        });
    }

    pub fn refresh_pins(self: Pin<&mut Self>) {
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        shared_runtime().spawn(async move {
            if *mock_auth_state().read().unwrap() {
                let pins = mock_pins_state().read().unwrap().clone();
                let json = serde_json::to_string(&pins).unwrap_or_else(|_| "[]".into());
                let _ = qt_thread.queue(move |mut qobj| {
                    qobj.as_mut().set_pins_json(QString::from(&json));
                });
                return;
            }
            let (_, lang) = current_locale();
            if let Ok(pins) = pins::get_library_pins(&client, &lang).await {
                let json = serde_json::to_string(&pins).unwrap_or_else(|_| "[]".into());
                let _ = qt_thread.queue(move |mut qobj| {
                    qobj.as_mut().set_pins_json(QString::from(&json));
                });
            }
        });
    }

    pub fn pin_item(self: Pin<&mut Self>, item_id: &QString) {
        let id = item_id.to_string();
        if id.is_empty() {
            return;
        }
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        shared_runtime().spawn(async move {
            if *mock_auth_state().read().unwrap() {
                let mut pins = mock_pins_state().write().unwrap();
                if pins.len() >= 6 {
                    let json = serde_json::to_string(&*pins).unwrap_or_else(|_| "[]".into());
                    let _ = qt_thread.queue(move |mut qobj| {
                        qobj.as_mut().set_pins_json(QString::from(&json));
                        qobj.as_mut().set_max_pins_reached(true);
                    });
                    return;
                }
                if !pins.iter().any(|p| p.id == id) {
                    let next_pos = pins.len() + 1;
                    pins.push(PinItem {
                        id: id.clone(),
                        kind: "albums".into(),
                        title: format!("Pinned {id}"),
                        subtitle: "Library".into(),
                        artwork_url: String::new(),
                        route_path: format!("/album/{id}"),
                        default_action: "play".into(),
                        can_edit: true,
                        is_explicit: false,
                        position_id: format!("pos-{next_pos}"),
                    });
                }
                let json = serde_json::to_string(&*pins).unwrap_or_else(|_| "[]".into());
                let _ = qt_thread.queue(move |mut qobj| {
                    qobj.as_mut().set_pins_json(QString::from(&json));
                    log_info("pins", "Pinned to Library");
                });
                return;
            }
            let (_, lang) = current_locale();
            match pins::add_library_pin(&client, &lang, &id, PollConfig::default()).await {
                Ok(res) => {
                    let json = serde_json::to_string(&res.pins).unwrap_or_else(|_| "[]".into());
                    let max = res.status == PinResultStatus::MaxPins;
                    let _ = qt_thread.queue(move |mut qobj| {
                        qobj.as_mut().set_pins_json(QString::from(&json));
                        if max {
                            qobj.as_mut().set_max_pins_reached(true);
                        } else {
                            log_info("pins", "Pinned to Library");
                        }
                    });
                }
                Err(e) => log_error("pins", &format!("Pin failed: {e}")),
            }
        });
    }

    pub fn unpin_item(self: Pin<&mut Self>, item_id: &QString) {
        let id = item_id.to_string();
        if id.is_empty() {
            return;
        }
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        shared_runtime().spawn(async move {
            if *mock_auth_state().read().unwrap() {
                let mut pins = mock_pins_state().write().unwrap();
                pins.retain(|p| p.id != id);
                let json = serde_json::to_string(&*pins).unwrap_or_else(|_| "[]".into());
                let _ = qt_thread.queue(move |mut qobj| {
                    qobj.as_mut().set_pins_json(QString::from(&json));
                    log_info("pins", "Unpinned");
                });
                return;
            }
            let (_, lang) = current_locale();
            match pins::delete_library_pin(&client, &lang, &id, PollConfig::default()).await {
                Ok(res) => {
                    let json = serde_json::to_string(&res.pins).unwrap_or_else(|_| "[]".into());
                    let _ = qt_thread.queue(move |mut qobj| {
                        qobj.as_mut().set_pins_json(QString::from(&json));
                        log_info("pins", "Unpinned");
                    });
                }
                Err(e) => log_error("pins", &format!("Unpin failed: {e}")),
            }
        });
    }

    pub fn move_pin(self: Pin<&mut Self>, item_id: &QString, after_id: &QString) {
        let id = item_id.to_string();
        let after = after_id.to_string();
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        shared_runtime().spawn(async move {
            let (_, lang) = current_locale();
            let after_opt = (!after.is_empty()).then_some(after.as_str());
            if let Ok(res) =
                pins::move_library_pin(&client, &lang, &id, after_opt, PollConfig::default()).await
            {
                let json = serde_json::to_string(&res.pins).unwrap_or_else(|_| "[]".into());
                let _ = qt_thread.queue(move |mut qobj| {
                    qobj.as_mut().set_pins_json(QString::from(&json));
                });
            }
        });
    }

    pub fn update_pin_action(self: Pin<&mut Self>, item_id: &QString, action: &QString) {
        let id = item_id.to_string();
        let act = action.to_string();
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        shared_runtime().spawn(async move {
            let (_, lang) = current_locale();
            if let Ok(res) =
                pins::update_library_pin_action(&client, &lang, &id, &act, PollConfig::default())
                    .await
            {
                let json = serde_json::to_string(&res.pins).unwrap_or_else(|_| "[]".into());
                let _ = qt_thread.queue(move |mut qobj| {
                    qobj.as_mut().set_pins_json(QString::from(&json));
                });
            }
        });
    }

    pub fn add_to_library(self: Pin<&mut Self>, kind: &QString, id: &QString) {
        let kind_s = normalize_catalog_type(&kind.to_string());
        let id_s = id.to_string();
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        shared_runtime().spawn(async move {
            let (_, lang) = current_locale();
            match endpoints::add_to_library(&client, &lang, &kind_s, &id_s).await {
                Ok(()) => queue_library_mutated(qt_thread, "Added to Library".into()),
                Err(e) => log_error("library", &format!("Could not add to Library: {e}")),
            }
        });
    }

    pub fn delete_from_library(self: Pin<&mut Self>, kind: &QString, id: &QString) {
        let kind_s = kind.to_string();
        let id_s = id.to_string();
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        shared_runtime().spawn(async move {
            let (_, lang) = current_locale();
            match endpoints::delete_from_library(&client, &lang, &kind_s, &id_s).await {
                Ok(()) => queue_library_mutated(qt_thread, "Removed from Library".into()),
                Err(e) => log_error("library", &format!("Could not remove: {e}")),
            }
        });
    }

    pub fn toggle_favorite(self: Pin<&mut Self>, kind: &QString, id: &QString, favorited: bool) {
        let kind_s = kind.to_string();
        let id_s = id.to_string();
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        shared_runtime().spawn(async move {
            let (_, lang) = current_locale();
            match endpoints::set_favorite(&client, &lang, &kind_s, &id_s, favorited).await {
                Ok(()) => queue_library_mutated(
                    qt_thread,
                    if favorited {
                        "Favourited".into()
                    } else {
                        "Removed Favourite".into()
                    },
                ),
                Err(e) => log_error("library", &format!("Favourite update failed: {e}")),
            }
        });
    }

    pub fn suggest_less(self: Pin<&mut Self>, kind: &QString, id: &QString) {
        let kind_s = kind.to_string();
        let id_s = id.to_string();
        let client = Arc::clone(shared_client());
        shared_runtime().spawn(async move {
            let (_, lang) = current_locale();
            match endpoints::set_rating(&client, &lang, &kind_s, &id_s, Some(-1)).await {
                Ok(()) => log_info("ratings", "Updated preference: suggest less like this"),
                Err(e) => log_error("ratings", &format!("Could not update preference: {e}")),
            }
        });
    }

    pub fn add_to_playlist(
        self: Pin<&mut Self>,
        playlist_id: &QString,
        track_id: &QString,
        track_kind: &QString,
    ) {
        let pid = playlist_id.to_string();
        let tid = track_id.to_string();
        let tkind = track_kind.to_string();
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        shared_runtime().spawn(async move {
            let (_, lang) = current_locale();
            match endpoints::add_to_playlist(&client, &lang, &pid, &tid, &tkind).await {
                Ok(()) => queue_library_mutated(qt_thread, "Added to Playlist".into()),
                Err(e) => log_error("library", &format!("Add to Playlist failed: {e}")),
            }
        });
    }

    pub fn undo_suggest_less(self: Pin<&mut Self>, kind: &QString, id: &QString) {
        let kind_s = kind.to_string();
        let id_s = id.to_string();
        let client = Arc::clone(shared_client());
        shared_runtime().spawn(async move {
            let (_, lang) = current_locale();
            match endpoints::set_rating(&client, &lang, &kind_s, &id_s, None).await {
                Ok(()) => log_info("ratings", "Cleared suggest-less preference"),
                Err(e) => log_error("ratings", &format!("Could not undo suggest less: {e}")),
            }
        });
    }

    pub fn create_playlist_with_item(
        self: Pin<&mut Self>,
        name: &QString,
        description: &QString,
        track_id: &QString,
        track_kind: &QString,
    ) {
        let pl_name = name.to_string().trim().to_owned();
        if pl_name.is_empty() {
            return;
        }
        let pl_desc = description.to_string();
        let tid = track_id.to_string();
        let tkind = track_kind.to_string();
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        shared_runtime().spawn(async move {
            let (_, lang) = current_locale();
            match endpoints::create_playlist(&client, &lang, &pl_name, &pl_desc, false).await {
                Ok(val) => {
                    let new_pid = val
                        .pointer("/data/0/id")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or("")
                        .to_owned();
                    if !new_pid.is_empty() && !tid.is_empty() {
                        if let Err(e) =
                            endpoints::add_to_playlist(&client, &lang, &new_pid, &tid, &tkind).await
                        {
                            log_error(
                                "library",
                                &format!("Created playlist but failed to add item: {e}"),
                            );
                        }
                    }
                    if let Ok(pl_page) =
                        endpoints::fetch_library_all_playlists(&client, &lang).await
                    {
                        let items: Vec<amuseic_core::models::LockupItem> =
                            pl_page.shelves.into_iter().flat_map(|s| s.items).collect();
                        let pl_json = serde_json::to_string(&items).unwrap_or_else(|_| "[]".into());
                        let _ = qt_thread.queue(move |mut qobj| {
                            qobj.as_mut().set_playlists_json(QString::from(&pl_json));
                        });
                    }
                    queue_library_mutated(qt_thread, format!("Created playlist “{pl_name}”"));
                }
                Err(e) => log_error("library", &format!("Create playlist failed: {e}")),
            }
        });
    }

    pub fn remove_from_playlist(self: Pin<&mut Self>, playlist_id: &QString, track_id: &QString) {
        let pid = playlist_id.to_string();
        let tid = track_id.to_string();
        if pid.is_empty() || tid.is_empty() {
            return;
        }
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        shared_runtime().spawn(async move {
            let (_, lang) = current_locale();
            match amuseic_api::extended_endpoints::remove_library_playlist_tracks(
                &client,
                &lang,
                &pid,
                &[tid.as_str()],
            )
            .await
            {
                Ok(()) => queue_library_mutated(qt_thread, "Removed track from playlist".into()),
                Err(e) => log_error("library", &format!("Remove from playlist failed: {e}")),
            }
        });
    }

    pub fn update_playlist(
        self: Pin<&mut Self>,
        playlist_id: &QString,
        name: &QString,
        description: &QString,
        is_public: bool,
    ) {
        let pid = playlist_id.to_string().trim().to_owned();
        let pl_name = name.to_string().trim().to_owned();
        if pid.is_empty() || pl_name.is_empty() {
            return;
        }
        let pl_desc = description.to_string();
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        shared_runtime().spawn(async move {
            let (_, lang) = current_locale();
            match amuseic_api::extended_endpoints::update_library_playlist(
                &client,
                &lang,
                &pid,
                Some(&pl_name),
                Some(&pl_desc),
                Some(is_public),
            )
            .await
            {
                Ok(_) => {
                    if let Ok(pl_page) =
                        endpoints::fetch_library_all_playlists(&client, &lang).await
                    {
                        let items: Vec<amuseic_core::models::LockupItem> =
                            pl_page.shelves.into_iter().flat_map(|s| s.items).collect();
                        let pl_json =
                            serde_json::to_string(&items).unwrap_or_else(|_| "[]".into());
                        let _ = qt_thread.queue(move |mut qobj| {
                            qobj.as_mut().set_playlists_json(QString::from(&pl_json));
                        });
                    }
                    queue_library_mutated(qt_thread, format!("Updated playlist “{pl_name}”"));
                }
                Err(e) => log_error("library", &format!("Update playlist failed: {e}")),
            }
        });
    }

    pub fn reorder_playlist_tracks(
        self: Pin<&mut Self>,
        playlist_id: &QString,
        from_index: i32,
        to_index: i32,
    ) {
        let pid = playlist_id.to_string().trim().to_owned();
        if pid.is_empty() || from_index < 0 || to_index < 0 || from_index == to_index {
            return;
        }
        let from_idx = from_index as usize;
        let to_idx = to_index as usize;
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        shared_runtime().spawn(async move {
            let (_, lang) = current_locale();
            match amuseic_api::extended_endpoints::fetch_library_playlist_track_ids(
                &client, &lang, &pid,
            )
            .await
            {
                Ok(mut items) => {
                    if from_idx >= items.len() || to_idx >= items.len() {
                        return;
                    }
                    let moved = items.remove(from_idx);
                    items.insert(to_idx, moved);
                    let pairs: Vec<(&str, &str)> = items
                        .iter()
                        .map(|(id, kind)| (id.as_str(), kind.as_str()))
                        .collect();
                    match amuseic_api::extended_endpoints::reorder_library_playlist_tracks(
                        &client, &lang, &pid, &pairs,
                    )
                    .await
                    {
                        Ok(_) => queue_library_mutated(
                            qt_thread,
                            "Reordered playlist tracks".into(),
                        ),
                        Err(e) => log_error("library", &format!("Reorder playlist failed: {e}")),
                    }
                }
                Err(e) => log_error(
                    "library",
                    &format!("Fetch playlist track IDs for reorder failed: {e}"),
                ),
            }
        });
    }

    pub fn move_playlist_to_folder(
        self: Pin<&mut Self>,
        playlist_id: &QString,
        folder_id: &QString,
    ) {
        let pid = playlist_id.to_string().trim().to_owned();
        let fid = folder_id.to_string().trim().to_owned();
        if pid.is_empty() || fid.is_empty() {
            return;
        }
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        shared_runtime().spawn(async move {
            let (_, lang) = current_locale();
            match amuseic_api::extended_endpoints::move_library_playlist_to_folder(
                &client, &lang, &pid, &fid,
            )
            .await
            {
                Ok(_) => {
                    if let Ok(pl_page) =
                        endpoints::fetch_library_all_playlists(&client, &lang).await
                    {
                        let items: Vec<amuseic_core::models::LockupItem> =
                            pl_page.shelves.into_iter().flat_map(|s| s.items).collect();
                        let pl_json =
                            serde_json::to_string(&items).unwrap_or_else(|_| "[]".into());
                        let _ = qt_thread.queue(move |mut qobj| {
                            qobj.as_mut().set_playlists_json(QString::from(&pl_json));
                        });
                    }
                    queue_library_mutated(qt_thread, "Moved playlist to folder".into());
                }
                Err(e) => log_error("library", &format!("Move playlist to folder failed: {e}")),
            }
        });
    }

    pub fn create_playlist_folder(self: Pin<&mut Self>, name: &QString) {
        let folder_name = name.to_string().trim().to_owned();
        if folder_name.is_empty() {
            return;
        }
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        shared_runtime().spawn(async move {
            let (_, lang) = current_locale();
            match amuseic_api::extended_endpoints::create_library_playlist_folder(
                &client,
                &lang,
                &folder_name,
            )
            .await
            {
                Ok(_) => {
                    if let Ok(pl_page) =
                        endpoints::fetch_library_all_playlists(&client, &lang).await
                    {
                        let items: Vec<amuseic_core::models::LockupItem> =
                            pl_page.shelves.into_iter().flat_map(|s| s.items).collect();
                        let pl_json =
                            serde_json::to_string(&items).unwrap_or_else(|_| "[]".into());
                        let _ = qt_thread.queue(move |mut qobj| {
                            qobj.as_mut().set_playlists_json(QString::from(&pl_json));
                        });
                    }
                    queue_library_mutated(
                        qt_thread,
                        format!("Created folder “{folder_name}”"),
                    );
                }
                Err(e) => log_error("library", &format!("Create playlist folder failed: {e}")),
            }
        });
    }

    pub fn update_notification_settings(
        self: Pin<&mut Self>,
        artists_and_shows: bool,
        friends: bool,
    ) {
        let client = Arc::clone(shared_client());
        shared_runtime().spawn(async move {
            let (_, lang) = current_locale();
            if let Err(e) = amuseic_api::extended_endpoints::update_notification_settings(
                &client,
                &lang,
                artists_and_shows,
                friends,
            )
            .await
            {
                log_error("settings", &format!("Update notification settings failed: {e}"));
            }
        });
    }

    pub fn follow_social_profile(mut self: Pin<&mut Self>, profile_id: &QString, follow: bool) {
        let pid = profile_id.to_string();
        if pid.is_empty() {
            return;
        }
        self.as_mut().set_social_busy(true);
        self.as_mut().set_social_status_message(QString::default());
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        shared_runtime().spawn(async move {
            let (_, lang) = current_locale();
            let res = if follow {
                amuseic_api::extended_endpoints::follow_social_profiles(
                    &client,
                    &lang,
                    &[pid.as_str()],
                )
                .await
            } else {
                amuseic_api::extended_endpoints::unfollow_social_profile(&client, &lang, &pid).await
            };
            match res {
                Ok(()) => {
                    client.invalidate_cache_containing("/social").await;
                    queue_social_mutated(
                        qt_thread,
                        if follow {
                            "Followed profile".into()
                        } else {
                            "Unfollowed profile".into()
                        },
                    );
                }
                Err(e) => queue_social_error(qt_thread, format!("Social follow update failed: {e}")),
            }
        });
    }

    pub fn cancel_follow_request(mut self: Pin<&mut Self>, profile_id: &QString) {
        let pid = profile_id.to_string();
        if pid.is_empty() {
            return;
        }
        self.as_mut().set_social_busy(true);
        self.as_mut().set_social_status_message(QString::default());
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        shared_runtime().spawn(async move {
            let (_, lang) = current_locale();
            match amuseic_api::extended_endpoints::cancel_follow_request(&client, &lang, &pid).await {
                Ok(()) => {
                    client.invalidate_cache_containing("/social").await;
                    queue_social_mutated(qt_thread, "Cancelled follow request".into());
                }
                Err(e) => queue_social_error(qt_thread, format!("Cancel follow request failed: {e}")),
            }
        });
    }

    pub fn accept_follow_request(mut self: Pin<&mut Self>, profile_id: &QString) {
        let pid = profile_id.to_string();
        if pid.is_empty() {
            return;
        }
        self.as_mut().set_social_busy(true);
        self.as_mut().set_social_status_message(QString::default());
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        shared_runtime().spawn(async move {
            let (_, lang) = current_locale();
            match amuseic_api::extended_endpoints::accept_follow_request(&client, &lang, &pid).await {
                Ok(()) => {
                    client.invalidate_cache_containing("/social").await;
                    queue_social_mutated(qt_thread, "Accepted follow request".into());
                }
                Err(e) => queue_social_error(qt_thread, format!("Accept follow request failed: {e}")),
            }
        });
    }

    pub fn reject_follow_request(mut self: Pin<&mut Self>, profile_id: &QString) {
        let pid = profile_id.to_string();
        if pid.is_empty() {
            return;
        }
        self.as_mut().set_social_busy(true);
        self.as_mut().set_social_status_message(QString::default());
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        shared_runtime().spawn(async move {
            let (_, lang) = current_locale();
            match amuseic_api::extended_endpoints::reject_follow_request(&client, &lang, &pid).await {
                Ok(()) => {
                    client.invalidate_cache_containing("/social").await;
                    queue_social_mutated(qt_thread, "Declined follow request".into());
                }
                Err(e) => queue_social_error(qt_thread, format!("Decline follow request failed: {e}")),
            }
        });
    }

    pub fn remove_follower(mut self: Pin<&mut Self>, profile_id: &QString) {
        let pid = profile_id.to_string();
        if pid.is_empty() {
            return;
        }
        self.as_mut().set_social_busy(true);
        self.as_mut().set_social_status_message(QString::default());
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        shared_runtime().spawn(async move {
            let (_, lang) = current_locale();
            match amuseic_api::extended_endpoints::remove_follower(&client, &lang, &pid).await {
                Ok(()) => {
                    client.invalidate_cache_containing("/social").await;
                    queue_social_mutated(qt_thread, "Removed follower".into());
                }
                Err(e) => queue_social_error(qt_thread, format!("Remove follower failed: {e}")),
            }
        });
    }

    pub fn block_social_profile(mut self: Pin<&mut Self>, profile_id: &QString, block: bool) {
        let pid = profile_id.to_string();
        if pid.is_empty() {
            return;
        }
        self.as_mut().set_social_busy(true);
        self.as_mut().set_social_status_message(QString::default());
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        shared_runtime().spawn(async move {
            let (_, lang) = current_locale();
            let res = if block {
                amuseic_api::extended_endpoints::block_social_profile(&client, &lang, &pid).await
            } else {
                amuseic_api::extended_endpoints::unblock_social_profile(&client, &lang, &pid).await
            };
            match res {
                Ok(()) => {
                    client.invalidate_cache_containing("/social").await;
                    queue_social_mutated(
                        qt_thread,
                        if block {
                            "Blocked profile".into()
                        } else {
                            "Unblocked profile".into()
                        },
                    );
                }
                Err(e) => queue_social_error(qt_thread, format!("Social block update failed: {e}")),
            }
        });
    }

    pub fn remove_recommended_friend(mut self: Pin<&mut Self>, profile_id: &QString) {
        let pid = profile_id.to_string();
        if pid.is_empty() {
            return;
        }
        self.as_mut().set_social_busy(true);
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        shared_runtime().spawn(async move {
            let (_, lang) = current_locale();
            match amuseic_api::extended_endpoints::remove_recommended_friend(&client, &lang, &pid)
                .await
            {
                Ok(()) => {
                    client.invalidate_cache_containing("/social").await;
                    queue_social_mutated(qt_thread, "Removed recommended friend".into());
                }
                Err(e) => {
                    queue_social_error(qt_thread, format!("Remove recommended friend failed: {e}"))
                }
            }
        });
    }

    pub fn refresh_social_badging(self: Pin<&mut Self>, force_refresh: bool) {
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        shared_runtime().spawn(async move {
            let (sf, lang) = current_locale();
            if let Ok(map) =
                endpoints::fetch_resolved_social_badging_map(&client, &sf, &lang, force_refresh)
                    .await
            {
                let json = serde_json::to_string(&map).unwrap_or_else(|_| "{}".into());
                let _ = qt_thread.queue(move |mut qobj| {
                    qobj.as_mut()
                        .set_social_badging_json(QString::from(&json));
                });
            }
        });
    }

    pub fn load_social_profile_editor(mut self: Pin<&mut Self>) {
        self.as_mut().set_social_busy(true);
        self.as_mut().set_social_status_message(QString::default());
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        shared_runtime().spawn(async move {
            let (_, lang) = current_locale();
            match endpoints::fetch_social_profile_editor_data(&client, &lang).await {
                Ok(val) => {
                    let json = serde_json::to_string(&val).unwrap_or_else(|_| "{}".into());
                    let _ = qt_thread.queue(move |mut qobj| {
                        qobj.as_mut()
                            .set_social_profile_editor_json(QString::from(&json));
                        qobj.as_mut().set_social_busy(false);
                    });
                }
                Err(e) => queue_social_error(qt_thread, format!("Could not load profile editor: {e}")),
            }
        });
    }

    pub fn save_social_profile(
        mut self: Pin<&mut Self>,
        name: &QString,
        handle: &QString,
        is_private: bool,
        hide_listening_to: bool,
        shared_playlist_ids_json: &QString,
    ) {
        let clean_name = name.to_string().trim().to_owned();
        let clean_handle = handle.to_string().trim().trim_start_matches('@').to_owned();
        let shared_ids: Vec<String> =
            serde_json::from_str(&shared_playlist_ids_json.to_string()).unwrap_or_default();

        self.as_mut().set_social_busy(true);
        self.as_mut().set_social_status_message(QString::default());
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        shared_runtime().spawn(async move {
            let (_, lang) = current_locale();
            let mut attrs = serde_json::Map::new();
            if !clean_name.is_empty() {
                attrs.insert("name".into(), serde_json::Value::String(clean_name.clone()));
            }
            if !clean_handle.is_empty() {
                attrs.insert(
                    "handle".into(),
                    serde_json::Value::String(clean_handle.clone()),
                );
            }
            attrs.insert("isPrivate".into(), serde_json::Value::Bool(is_private));
            attrs.insert(
                "hideListeningTo".into(),
                serde_json::Value::Bool(hide_listening_to),
            );

            if let Err(e) = amuseic_api::extended_endpoints::update_me_social_profile(
                &client,
                &lang,
                serde_json::Value::Object(attrs),
                false,
            )
            .await
            {
                let mut err_msg = format!("Could not update profile: {e}");
                if let Ok(sug) =
                    amuseic_api::extended_endpoints::fetch_suggested_handles(&client, &lang).await
                {
                    if let Some(alt) = sug
                        .pointer("/results/suggestedHandles/0")
                        .and_then(serde_json::Value::as_str)
                    {
                        err_msg = format!("Handle unavailable. Try @{alt}");
                    }
                }
                queue_social_error(qt_thread, err_msg);
                return;
            }

            let id_refs: Vec<&str> = shared_ids.iter().map(String::as_str).collect();
            if let Err(e) = amuseic_api::extended_endpoints::update_shared_playlists(
                &client, &lang, &id_refs,
            )
            .await
            {
                queue_social_error(qt_thread, format!("Updated profile, but shared playlists failed: {e}"));
                return;
            }

            client.invalidate_cache_containing("/social").await;
            let _ = qt_thread.queue(move |mut qobj| {
                if !clean_name.is_empty() {
                    qobj.as_mut()
                        .set_user_display_name(QString::from(&clean_name));
                }
                if !clean_handle.is_empty() {
                    qobj.as_mut().set_user_handle(QString::from(&clean_handle));
                }
                qobj.as_mut().set_social_busy(false);
                qobj.as_mut()
                    .set_social_status_message(QString::from("Profile updated"));
                let next = qobj.as_ref().social_revision.wrapping_add(1);
                qobj.as_mut().set_social_revision(next);
            });
            log_info("social", "Updated social profile");
        });
    }

    pub fn clear_max_pins_warning(mut self: Pin<&mut Self>) {
        self.as_mut().set_max_pins_reached(false);
    }
}

async fn hydrate_after_auth(
    client: Arc<AmpClient>,
    sk: Arc<StoreKit>,
    qt_thread: cxx_qt::CxxQtThread<qobject::AuthBridge>,
) {
    if let Some(tok) = sk.user_token().await {
        client.set_user_token(Some(tok)).await;
    }
    let summary = sk.me().await.ok();
    let (_, lang) = current_locale();
    let sf = sk.storefront_country_code().await;
    set_shared_locale(&sf, &lang);
    sync_storefront_supported_languages(&client).await;
    let (sf, lang) = current_locale();
    shared_controller().set_locale(&sf, &lang).await;
    let pins = pins::get_library_pins(&client, &lang)
        .await
        .unwrap_or_default();
    let playlists = endpoints::fetch_library_all_playlists(&client, &lang)
        .await
        .ok()
        .and_then(|p| p.shelves.into_iter().next())
        .map(|s| s.items)
        .unwrap_or_default();
    let status = sk.authorization_status().await;

    let social_badging = endpoints::fetch_resolved_social_badging_map(&client, &sf, &lang, false)
        .await
        .unwrap_or_else(|_| serde_json::json!({}));
    let pins_json = serde_json::to_string(&pins).unwrap_or_else(|_| "[]".into());
    let playlists_json = serde_json::to_string(&playlists).unwrap_or_else(|_| "[]".into());
    let social_badging_json =
        serde_json::to_string(&social_badging).unwrap_or_else(|_| "{}".into());
    let is_auth = status.is_authorized();

    let _ = qt_thread.queue(move |mut qobj| {
        qobj.as_mut().set_auth_busy(false);
        qobj.as_mut().set_auth_error(QString::default());
        qobj.as_mut().set_is_authenticated(is_auth);
        qobj.as_mut().set_authorization_status(status as i32);
        qobj.as_mut().set_storefront(QString::from(&sf));
        if let Some(s) = summary {
            qobj.as_mut()
                .set_user_display_name(QString::from(&s.display_name));
            qobj.as_mut().set_user_handle(QString::from(&s.handle));
            qobj.as_mut()
                .set_user_avatar_url(QString::from(&s.avatar_url));
            qobj.as_mut().set_has_subscription(s.subscription_active);
        }
        qobj.as_mut().set_pins_json(QString::from(&pins_json));
        qobj.as_mut()
            .set_playlists_json(QString::from(&playlists_json));
        qobj.as_mut()
            .set_social_badging_json(QString::from(&social_badging_json));
        log_info("auth", "Signed in");
    });
}

fn log_error(scope: &str, msg: &str) {
    tracing::error!(target: "amuseic", scope = scope, "{msg}");
    eprintln!("[amuseic][ERROR][{scope}] {msg}");
}

fn log_info(scope: &str, msg: &str) {
    tracing::info!(target: "amuseic", scope = scope, "{msg}");
    eprintln!("[amuseic][INFO][{scope}] {msg}");
}

fn queue_auth_error(qt_thread: cxx_qt::CxxQtThread<qobject::AuthBridge>, msg: String) {
    log_error("auth", &msg);
    let _ = qt_thread.queue(move |mut qobj| {
        qobj.as_mut().set_auth_busy(false);
        qobj.as_mut().set_auth_error(QString::from(&msg));
    });
}

fn queue_library_mutated(qt_thread: cxx_qt::CxxQtThread<qobject::AuthBridge>, msg: String) {
    log_info("library", &msg);
    let _ = qt_thread.queue(move |mut qobj| {
        let next = qobj.as_ref().library_revision.wrapping_add(1);
        qobj.as_mut().set_library_revision(next);
    });
}

fn queue_social_mutated(qt_thread: cxx_qt::CxxQtThread<qobject::AuthBridge>, msg: String) {
    log_info("social", &msg);
    let _ = qt_thread.queue(move |mut qobj| {
        qobj.as_mut().set_social_busy(false);
        qobj.as_mut().set_social_status_message(QString::default());
        let next = qobj.as_ref().social_revision.wrapping_add(1);
        qobj.as_mut().set_social_revision(next);
    });
}

fn queue_social_error(qt_thread: cxx_qt::CxxQtThread<qobject::AuthBridge>, msg: String) {
    log_error("social", &msg);
    let _ = qt_thread.queue(move |mut qobj| {
        qobj.as_mut().set_social_busy(false);
        qobj.as_mut().set_social_status_message(QString::from(&msg));
    });
}

fn normalize_catalog_type(kind: &str) -> String {
    match kind {
        "library-albums" => "albums".into(),
        "library-songs" => "songs".into(),
        "library-playlists" => "playlists".into(),
        "library-music-videos" => "music-videos".into(),
        other => other.to_owned(),
    }
}

fn locate_auth_helper_bin() -> Option<PathBuf> {
    let bin_name = format!("amuseic-auth-helper{}", std::env::consts::EXE_SUFFIX);
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let candidate = dir.join(&bin_name);
            if candidate.exists() {
                return Some(candidate);
            }
        }
    }
    None
}

fn run_auth_helper(auth_url: &str, dev_token: &str) -> Result<AuthHelperOutput, String> {
    let output = if let Some(bin) = locate_auth_helper_bin() {
        let mut cmd = Command::new(bin);
        cmd.args(["--url", auth_url, "--dev-token", dev_token]);
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        cmd.output()
            .map_err(|e| format!("Failed to spawn amuseic-auth-helper: {e}"))?
    } else {
        let mut cmd = Command::new("cargo");
        cmd.args([
            "run",
            "-q",
            "-p",
            "amuseic-auth-helper",
            "--",
            "--url",
            auth_url,
            "--dev-token",
            dev_token,
        ]);
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        cmd.output()
            .map_err(|e| format!("Failed to run amuseic-auth-helper: {e}"))?
    };

    let stdout = String::from_utf8_lossy(&output.stdout);
    let last_line = stdout
        .lines()
        .rev()
        .find(|l| l.trim().starts_with('{'))
        .ok_or_else(|| {
            let stderr = String::from_utf8_lossy(&output.stderr);
            format!("Auth helper exited without JSON payload: {stderr}")
        })?;
    serde_json::from_str::<AuthHelperOutput>(last_line.trim())
        .map_err(|e| format!("Invalid auth helper JSON: {e}"))
}


pub struct PageModelRust {
    loading: bool,
    error_message: QString,
    route_kind: QString,
    title: QString,
    subtitle: QString,
    artist_id: QString,
    artwork_url: QString,
    hero_artwork_url: QString,
    logo_artwork_url: QString,
    video_url: QString,
    video_url_mobile: QString,
    bg_color: QString,
    key_color: QString,
    is_dark_ambient: bool,
    editorial_notes: QString,
    genre: QString,
    release_date: QString,
    copyright: QString,
    resource_id: QString,
    resource_kind: QString,
    catalog_id: QString,
    share_url: QString,
    in_library: bool,
    is_favorited: bool,
    can_edit: bool,
    is_public: bool,
    follow_state: QString,
    is_own_profile: bool,
    is_private_profile: bool,
    is_verified_profile: bool,
    hide_listening_to: bool,
    pending_followers_count: i32,
    concert_start_iso: QString,
    concert_timezone: QString,
    concert_venue_name: QString,
    concert_venue_address: QString,
    concert_ticket_url: QString,
    concert_ticket_provider: QString,
    concert_tickets_json: QString,
    concert_geo_hash: QString,
    concert_date_preset: QString,
    shelves_json: QString,
    tracks_json: QString,
    suggestions_json: QString,
    selected_artist_json: QString,
    selected_artist_loading: bool,
    active_request_id: u64,
    active_suggestion_id: u64,
    active_artist_detail_req_id: u64,
}

impl Default for PageModelRust {
    fn default() -> Self {
        Self {
            loading: false,
            error_message: QString::default(),
            route_kind: QString::from("new"),
            title: QString::default(),
            subtitle: QString::default(),
            artist_id: QString::default(),
            artwork_url: QString::default(),
            hero_artwork_url: QString::default(),
            logo_artwork_url: QString::default(),
            video_url: QString::default(),
            video_url_mobile: QString::default(),
            bg_color: QString::default(),
            key_color: QString::default(),
            is_dark_ambient: false,
            editorial_notes: QString::default(),
            genre: QString::default(),
            release_date: QString::default(),
            copyright: QString::default(),
            resource_id: QString::default(),
            resource_kind: QString::default(),
            catalog_id: QString::default(),
            share_url: QString::default(),
            in_library: false,
            is_favorited: false,
            can_edit: false,
            is_public: false,
            follow_state: QString::default(),
            is_own_profile: false,
            is_private_profile: false,
            is_verified_profile: false,
            hide_listening_to: false,
            pending_followers_count: 0,
            concert_start_iso: QString::default(),
            concert_timezone: QString::default(),
            concert_venue_name: QString::default(),
            concert_venue_address: QString::default(),
            concert_ticket_url: QString::default(),
            concert_ticket_provider: QString::default(),
            concert_tickets_json: QString::from("[]"),
            concert_geo_hash: QString::default(),
            concert_date_preset: QString::from("all"),
            shelves_json: QString::from("[]"),
            tracks_json: QString::from("[]"),
            suggestions_json: QString::from("[]"),
            selected_artist_json: QString::default(),
            selected_artist_loading: false,
            active_request_id: 0,
            active_suggestion_id: 0,
            active_artist_detail_req_id: 0,
        }
    }
}

fn apply_page_data_to_qt(
    mut qobj: Pin<&mut qobject::PageModel>,
    data: &PageData,
    shelves: &str,
    tracks: &str,
) {
    qobj.as_mut().set_title(QString::from(&data.title));
    qobj.as_mut().set_subtitle(QString::from(&data.subtitle));
    qobj.as_mut().set_artist_id(QString::from(&data.artist_id));
    qobj.as_mut().set_artwork_url(QString::from(&data.artwork_url));
    qobj.as_mut().set_hero_artwork_url(QString::from(&data.hero_artwork_url));
    qobj.as_mut().set_logo_artwork_url(QString::from(&data.logo_artwork_url));
    qobj.as_mut().set_video_url(QString::from(&data.video_url));
    qobj.as_mut().set_video_url_mobile(QString::from(&data.video_url_mobile));
    qobj.as_mut().set_bg_color(QString::from(&data.bg_color));
    qobj.as_mut().set_key_color(QString::from(&data.key_color));
    qobj.as_mut().set_is_dark_ambient(data.is_dark_ambient);
    qobj.as_mut().set_editorial_notes(QString::from(&data.editorial_notes));
    qobj.as_mut().set_genre(QString::from(&data.genre));
    qobj.as_mut().set_release_date(QString::from(&data.release_date));
    qobj.as_mut().set_copyright(QString::from(&data.copyright));
    qobj.as_mut().set_resource_id(QString::from(&data.resource_id));
    qobj.as_mut().set_resource_kind(QString::from(&data.resource_kind));
    qobj.as_mut().set_catalog_id(QString::from(&data.catalog_id));
    qobj.as_mut().set_share_url(QString::from(&data.share_url));
    qobj.as_mut().set_in_library(data.in_library);
    qobj.as_mut().set_is_favorited(data.is_favorited);
    qobj.as_mut().set_can_edit(data.can_edit);
    qobj.as_mut().set_is_public(data.is_public);
    qobj.as_mut()
        .set_follow_state(QString::from(&data.follow_state));
    qobj.as_mut().set_is_own_profile(data.is_own_profile);
    qobj.as_mut()
        .set_is_private_profile(data.is_private_profile);
    qobj.as_mut()
        .set_is_verified_profile(data.is_verified_profile);
    qobj.as_mut().set_hide_listening_to(data.hide_listening_to);
    qobj.as_mut()
        .set_pending_followers_count(data.pending_followers_count as i32);
    qobj.as_mut()
        .set_concert_start_iso(QString::from(&data.concert_start_iso));
    qobj.as_mut()
        .set_concert_timezone(QString::from(&data.concert_timezone));
    qobj.as_mut()
        .set_concert_venue_name(QString::from(&data.concert_venue_name));
    qobj.as_mut()
        .set_concert_venue_address(QString::from(&data.concert_venue_address));
    qobj.as_mut()
        .set_concert_ticket_url(QString::from(&data.concert_ticket_url));
    qobj.as_mut()
        .set_concert_ticket_provider(QString::from(&data.concert_ticket_provider));
    qobj.as_mut().set_concert_tickets_json(QString::from(
        if data.concert_tickets_json.is_empty() {
            "[]"
        } else {
            &data.concert_tickets_json
        },
    ));
    qobj.as_mut()
        .set_concert_geo_hash(QString::from(&data.concert_geo_hash));
    qobj.as_mut().set_concert_date_preset(QString::from(
        if data.concert_date_preset.is_empty() {
            "all"
        } else {
            &data.concert_date_preset
        },
    ));
    qobj.as_mut().set_shelves_json(QString::from(shelves));
    qobj.as_mut().set_tracks_json(QString::from(tracks));
}

impl qobject::PageModel {
    pub fn load_route(mut self: Pin<&mut Self>, path: &QString) {
        let path_str = path.to_string();
        let route = Route::parse(&path_str);
        let next_id = self.active_request_id.wrapping_add(1);
        let next_sug_id = self.active_suggestion_id.wrapping_add(1);
        self.as_mut().rust_mut().active_request_id = next_id;
        self.as_mut().rust_mut().active_suggestion_id = next_sug_id;
        self.as_mut().set_error_message(QString::default());
        self.as_mut().set_suggestions_json(QString::from("[]"));
        self.as_mut()
            .set_route_kind(QString::from(route_kind_name(&route)));

        self.as_mut().set_loading(true);
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());

        shared_runtime().spawn(async move {
            wait_for_session_boot().await;
            let (sf, lang) = current_locale();
            let is_mock = *mock_auth_state().read().unwrap();
            let has_user = client.has_user_token().await;

            let res: Result<PageData, String> = match route {
                Route::Home => {
                    if is_mock {
                        Ok(mock_home_page())
                    } else if has_user {
                        endpoints::fetch_home_recommendations(&client, &lang)
                            .await
                            .map_err(|e| e.to_string())
                    } else {
                        endpoints::fetch_home_upsell(&client, &sf, &lang)
                            .await
                            .map_err(|e| e.to_string())
                    }
                }
                Route::New => endpoints::fetch_new_page(&client, &sf, &lang)
                    .await
                    .map_err(|e| e.to_string()),
                Route::Grouping { id } => endpoints::fetch_grouping_by_id(&client, &sf, &lang, &id)
                    .await
                    .map_err(|e| e.to_string()),
                Route::Curator { id } => endpoints::fetch_curator(&client, &sf, &lang, &id)
                    .await
                    .map_err(|e| e.to_string()),
                Route::Room { id } => endpoints::fetch_room_page(&client, &sf, &lang, &id)
                    .await
                    .map_err(|e| e.to_string()),
                Route::MultiRoom { id } => {
                    endpoints::fetch_multiroom_page(&client, &sf, &lang, &id)
                        .await
                        .map_err(|e| e.to_string())
                }
                Route::RecommendationSeeAll { id } => {
                    endpoints::fetch_recommendations_see_all_page(&client, &lang, &id)
                        .await
                        .map_err(|e| e.to_string())
                }
                Route::ArtistSeeAll { id, section } => {
                    endpoints::fetch_artist_see_all_page(&client, &sf, &lang, &id, &section)
                        .await
                        .map_err(|e| e.to_string())
                }
                Route::Concerts {
                    geo_hash,
                    date_preset,
                } => endpoints::fetch_concerts_page(
                    &client,
                    &sf,
                    &lang,
                    geo_hash.as_deref(),
                    date_preset.as_deref(),
                )
                .await
                .map_err(|e| e.to_string()),
                Route::ConcertDetail { id } => {
                    endpoints::fetch_concert_detail_page(&client, &sf, &lang, &id)
                        .await
                        .map_err(|e| e.to_string())
                }
                Route::ArtistConcerts { id } => {
                    endpoints::fetch_artist_concerts_page(&client, &sf, &lang, &id, None)
                        .await
                        .map_err(|e| e.to_string())
                }
                Route::Charts { genre_id, .. } => {
                    endpoints::fetch_charts_page(&client, &sf, &lang, genre_id.as_deref())
                        .await
                        .map_err(|e| e.to_string())
                }
                Route::Song { id } => endpoints::fetch_song_to_album_page(&client, &sf, &lang, &id)
                    .await
                    .map_err(|e| e.to_string()),
                Route::Profile { handle } => {
                    endpoints::fetch_social_profile_page(&client, &sf, &lang, &handle)
                        .await
                        .map_err(|e| e.to_string())
                }
                Route::Credits { id } => endpoints::fetch_song_credits(&client, &sf, &lang, &id)
                    .await
                    .map_err(|e| e.to_string()),
                Route::LyricsSnippet {
                    id,
                    ts,
                    te,
                    tk,
                    lang: l_override,
                } => {
                    let eff_lang = l_override.as_deref().unwrap_or(&lang);
                    match endpoints::fetch_lyrics_snippet(&client, &sf, eff_lang, &id, ts, te, &tk)
                        .await
                    {
                        Ok(snip) => Ok(PageData {
                            title: if snip.song_name.is_empty() {
                                "Lyrics".into()
                            } else {
                                snip.song_name
                            },
                            subtitle: snip.artist_name,
                            artwork_url: snip.artwork_url,
                            editorial_notes: snip.snippet_lines.join("\n"),
                            share_url: snip.share_url,
                            ..Default::default()
                        }),
                        Err(e) => Err(e.to_string()),
                    }
                }
                Route::Radio => endpoints::fetch_radio_page(&client, &sf, &lang)
                    .await
                    .map_err(|e| e.to_string()),
                Route::LiveRadioSchedule { id } => {
                    endpoints::fetch_station_detail(&client, &sf, &lang, &id)
                        .await
                        .map_err(|e| e.to_string())
                }
                Route::SearchLanding => endpoints::fetch_search_landing(&client, &sf, &lang)
                    .await
                    .map_err(|e| e.to_string()),
                Route::SearchResults { term, scope } => {
                    if scope.as_deref() == Some("library") {
                        if is_mock {
                            Ok(mock_library_search_page(&term))
                        } else if has_user {
                            endpoints::fetch_library_search(&client, &lang, &term)
                                .await
                                .map_err(|e| e.to_string())
                        } else {
                            Ok(PageData {
                                title: format!("Results for “{term}”"),
                                subtitle: "Sign in to search Your Library".into(),
                                ..Default::default()
                            })
                        }
                    } else {
                        endpoints::fetch_search_results(&client, &sf, &lang, &term)
                            .await
                            .map_err(|e| e.to_string())
                    }
                }
                Route::Album { id } => endpoints::fetch_album(&client, &sf, &lang, &id)
                    .await
                    .map_err(|e| e.to_string()),
                Route::Playlist { id } => endpoints::fetch_playlist(&client, &sf, &lang, &id)
                    .await
                    .map_err(|e| e.to_string()),
                Route::Artist { id } => endpoints::fetch_artist(&client, &sf, &lang, &id)
                    .await
                    .map_err(|e| e.to_string()),
                Route::MusicVideo { id } => endpoints::fetch_music_video(&client, &sf, &lang, &id)
                    .await
                    .map_err(|e| e.to_string()),
                Route::LibraryRecentlyAdded => {
                    if is_mock {
                        Ok(mock_library_page("Recently Added"))
                    } else if has_user {
                        endpoints::fetch_library_recently_added(&client, &lang)
                            .await
                            .map_err(|e| e.to_string())
                    } else {
                        Ok(unauthenticated_library_page("Recently Added"))
                    }
                }
                Route::LibraryArtist { id } if id == "all" => {
                    if is_mock {
                        Ok(mock_library_page("Artists"))
                    } else if has_user {
                        endpoints::fetch_library_artists(&client, &lang, None)
                            .await
                            .map_err(|e| e.to_string())
                    } else {
                        Ok(unauthenticated_library_page("Artists"))
                    }
                }
                Route::LibraryArtist { id } => {
                    if has_user {
                        endpoints::fetch_library_artist_detail(&client, &lang, &id)
                            .await
                            .map_err(|e| e.to_string())
                    } else {
                        Ok(unauthenticated_library_page("Artist"))
                    }
                }
                Route::LibraryAlbums => {
                    if is_mock {
                        Ok(mock_library_page("Albums"))
                    } else if has_user {
                        endpoints::fetch_library_albums(&client, &lang, None)
                            .await
                            .map_err(|e| e.to_string())
                    } else {
                        Ok(unauthenticated_library_page("Albums"))
                    }
                }
                Route::LibraryAlbum { id } => {
                    if is_mock {
                        Ok(mock_library_album_detail(&id))
                    } else if has_user {
                        endpoints::fetch_library_album_detail_for_storefront(
                            &client, &sf, &lang, &id,
                        )
                        .await
                        .map_err(|e| e.to_string())
                    } else {
                        Ok(unauthenticated_library_page("Album"))
                    }
                }
                Route::LibrarySongs => {
                    if is_mock {
                        Ok(mock_library_songs_page())
                    } else if has_user {
                        endpoints::fetch_library_songs(&client, &lang, None)
                            .await
                            .map_err(|e| e.to_string())
                    } else {
                        Ok(unauthenticated_library_page("Songs"))
                    }
                }
                Route::LibraryDownloaded => {
                    let ctrl = shared_controller();
                    let tracks = ctrl.list_downloaded_tracks();
                    let stats = ctrl.offline_storage_stats();
                    let albums = group_downloaded_tracks_into_albums(&tracks);
                    let subtitle = if albums.is_empty() {
                        if stats.last_purged_count > 0 {
                            format!(
                                "{} downloaded track(s) expired after {} days offline. Reconnect to download again.",
                                stats.last_purged_count, stats.lease_days
                            )
                        } else {
                            "Encrypted offline songs stored locally. Connect to the internet at least once every 30 days to keep downloads active.".into()
                        }
                    } else {
                        format!(
                            "{} albums · {} songs · Encrypted · {}d / {}d",
                            albums.len(),
                            tracks.len(),
                            stats.days_remaining,
                            stats.lease_days
                        )
                    };
                    let shelves = if albums.is_empty() {
                        Vec::new()
                    } else {
                        vec![ShelfSection {
                            id: "downloaded-albums".into(),
                            title: "Downloaded".into(),
                            kind: "albums".into(),
                            items: albums,
                            ..Default::default()
                        }]
                    };
                    Ok(PageData {
                        title: "Downloaded".into(),
                        subtitle,
                        shelves,
                        ..Default::default()
                    })
                }
                Route::LibraryDownloadedAlbum { id } => {
                    let ctrl = shared_controller();
                    let tracks = ctrl.list_downloaded_tracks();
                    let mut album_tracks: Vec<TrackItem> = tracks
                        .into_iter()
                        .filter(|t| offline_album_key(t) == id)
                        .collect();
                    album_tracks.sort_by(|a, b| {
                        a.disc_number
                            .cmp(&b.disc_number)
                            .then_with(|| a.track_number.cmp(&b.track_number))
                            .then_with(|| a.title.cmp(&b.title))
                    });
                    let first = album_tracks.first();
                    let title = first
                        .map(|t| {
                            if !t.album_name.is_empty() {
                                t.album_name.clone()
                            } else {
                                t.title.clone()
                            }
                        })
                        .unwrap_or_else(|| "Downloaded".into());
                    let subtitle = first
                        .map(|t| t.artist_name.clone())
                        .unwrap_or_default();
                    let artwork_url = first
                        .map(|t| t.artwork_url.clone())
                        .unwrap_or_default();
                    let artist_id = first
                        .map(|t| t.artist_id.clone())
                        .unwrap_or_default();
                    Ok(PageData {
                        title,
                        subtitle,
                        artist_id,
                        artwork_url,
                        resource_id: id,
                        resource_kind: "downloaded-albums".into(),
                        in_library: true,
                        tracks: album_tracks,
                        ..Default::default()
                    })
                }
                Route::LibraryMadeForYou { sort } => {
                    if is_mock {
                        Ok(mock_library_page("Made for You"))
                    } else if has_user {
                        endpoints::fetch_library_made_for_you(&client, &lang, sort.as_deref())
                            .await
                            .map_err(|e| e.to_string())
                    } else {
                        Ok(unauthenticated_library_page("Made for You"))
                    }
                }
                Route::LibraryAllPlaylists => {
                    if is_mock {
                        Ok(mock_library_page("All Playlists"))
                    } else if has_user {
                        endpoints::fetch_library_all_playlists(&client, &lang)
                            .await
                            .map_err(|e| e.to_string())
                    } else {
                        Ok(unauthenticated_library_page("All Playlists"))
                    }
                }
                Route::LibraryPlaylistFolder { id } => {
                    if has_user {
                        endpoints::fetch_library_playlist_folder(&client, &lang, &id)
                            .await
                            .map_err(|e| e.to_string())
                    } else {
                        Ok(unauthenticated_library_page("Playlist Folder"))
                    }
                }
                Route::LibraryPlaylist { id } => {
                    if is_mock {
                        Ok(mock_library_playlist_detail(&id))
                    } else if has_user {
                        endpoints::fetch_library_playlist_detail_for_storefront(
                            &client, &sf, &lang, &id,
                        )
                        .await
                        .map_err(|e| e.to_string())
                    } else {
                        Ok(unauthenticated_library_page("Playlist"))
                    }
                }
                Route::LibraryMix { id } => {
                    if is_mock {
                        Ok(mock_library_songs_page())
                    } else if has_user {
                        endpoints::fetch_library_favorite_songs_mix_for_storefront(&client, &sf, &lang, &id)
                            .await
                            .map_err(|e| e.to_string())
                    } else {
                        Ok(unauthenticated_library_page("Favourite Songs"))
                    }
                }
                Route::LibraryMusicVideos => {
                    if is_mock {
                        Ok(unauthenticated_library_page("Music Videos"))
                    } else if has_user {
                        endpoints::fetch_library_music_videos(&client, &lang)
                            .await
                            .map_err(|e| e.to_string())
                    } else {
                        Ok(unauthenticated_library_page("Music Videos"))
                    }
                }
                other => {
                    log_info(
                        "router",
                        &format!(
                            "Unhandled route {}, loading browse fallback",
                            other.canonical_path()
                        ),
                    );
                    endpoints::fetch_new_page(&client, &sf, &lang)
                        .await
                        .map_err(|e| e.to_string())
                }
            };

            let prepared = res.map(|data| {
                let shelves = serde_json::to_string(&data.shelves).unwrap_or_else(|_| "[]".into());
                let tracks = serde_json::to_string(&data.tracks).unwrap_or_else(|_| "[]".into());
                (data, shelves, tracks)
            });

            let _ = qt_thread.queue(move |mut qobj| {
                if qobj.as_ref().active_request_id != next_id {
                    return;
                }
                match prepared {
                    Ok((data, shelves, tracks)) => {
                        apply_page_data_to_qt(qobj.as_mut(), &data, &shelves, &tracks);
                    }
                    Err(err) => {
                        log_error("page", &err);
                        qobj.as_mut().set_error_message(QString::from(&err));
                    }
                }
                qobj.as_mut().set_loading(false);
            });
        });
    }

    pub fn clear_suggestions(mut self: Pin<&mut Self>) {
        let next_sug_id = self.active_suggestion_id.wrapping_add(1);
        self.as_mut().rust_mut().active_suggestion_id = next_sug_id;
        self.as_mut().set_suggestions_json(QString::from("[]"));
    }

    pub fn set_header_favorited(mut self: Pin<&mut Self>, favorited: bool) {
        self.as_mut().set_is_favorited(favorited);
    }

    pub fn set_header_in_library(mut self: Pin<&mut Self>, in_lib: bool) {
        self.as_mut().set_in_library(in_lib);
    }

    pub fn set_header_follow_state(mut self: Pin<&mut Self>, state: &QString) {
        let s = state.to_string();
        self.as_mut().set_is_favorited(s == "following");
        self.as_mut().set_follow_state(QString::from(&s));
    }

    pub fn apply_playlist_header_update(
        mut self: Pin<&mut Self>,
        title: &QString,
        description: &QString,
        is_public: bool,
    ) {
        let t = title.to_string();
        let d = description.to_string();
        self.as_mut().set_title(QString::from(t.trim()));
        self.as_mut().set_editorial_notes(QString::from(&d));
        self.as_mut().set_is_public(is_public);
    }

    pub fn apply_playlist_tracks_json(mut self: Pin<&mut Self>, tracks_json: &QString) {
        let raw = tracks_json.to_string();
        self.as_mut().set_tracks_json(QString::from(&raw));
    }

    pub fn refresh_playlist_suggestions(self: Pin<&mut Self>, playlist_id: &QString) {
        let pid = playlist_id.to_string().trim().to_owned();
        if pid.is_empty() {
            return;
        }
        let existing_tracks: Vec<TrackItem> =
            serde_json::from_str(&self.tracks_json().to_string()).unwrap_or_default();
        let raw_shelves = self.shelves_json().to_string();
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        shared_runtime().spawn(async move {
            let (_, lang) = current_locale();
            if let Ok(sug_shelf) = endpoints::fetch_playlist_suggested_songs_shelf(
                &client,
                &lang,
                &pid,
                &existing_tracks,
            )
            .await
            {
                let mut shelves: Vec<ShelfSection> =
                    serde_json::from_str(&raw_shelves).unwrap_or_default();
                if let Some(pos) = shelves.iter().position(|s| s.kind == "suggested_songs") {
                    if sug_shelf.tracks.is_empty() {
                        shelves.remove(pos);
                    } else {
                        shelves[pos] = sug_shelf;
                    }
                } else if !sug_shelf.tracks.is_empty() {
                    shelves.push(sug_shelf);
                }
                if let Ok(updated) = serde_json::to_string(&shelves) {
                    let _ = qt_thread.queue(move |mut qobj| {
                        if qobj.resource_id().to_string() == pid {
                            qobj.as_mut().set_shelves_json(QString::from(&updated));
                        }
                    });
                }
            }
        });
    }

    pub fn load_library_artist_detail(mut self: Pin<&mut Self>, artist_id: &QString) {
        let aid = artist_id.to_string().trim().to_owned();
        if aid.is_empty() {
            return;
        }
        let req_id = self.active_artist_detail_req_id.wrapping_add(1);
        self.as_mut().rust_mut().active_artist_detail_req_id = req_id;
        self.as_mut().set_selected_artist_loading(true);
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        shared_runtime().spawn(async move {
            let (_, lang) = current_locale();
            let json = match endpoints::fetch_library_artist_detail(&client, &lang, &aid).await {
                Ok(page) => serde_json::to_string(&page).unwrap_or_else(|_| "{}".into()),
                Err(_) => "{}".into(),
            };
            let _ = qt_thread.queue(move |mut qobj| {
                if qobj.as_ref().active_artist_detail_req_id != req_id {
                    return;
                }
                qobj.as_mut().set_selected_artist_json(QString::from(&json));
                qobj.as_mut().set_selected_artist_loading(false);
            });
        });
    }

    pub fn set_track_item_favorited(mut self: Pin<&mut Self>, track_id: &QString, favorited: bool) {
        let tid = track_id.to_string();
        if tid.is_empty() {
            return;
        }
        let raw_tracks = self.tracks_json().to_string();
        if let Ok(mut tracks) = serde_json::from_str::<Vec<TrackItem>>(&raw_tracks) {
            let mut changed = false;
            for tr in &mut tracks {
                if tr.id == tid || (!tr.catalog_id.is_empty() && tr.catalog_id == tid) {
                    tr.is_favorited = favorited;
                    tr.rating = if favorited { 1 } else { 0 };
                    changed = true;
                }
            }
            if changed {
                if let Ok(updated) = serde_json::to_string(&tracks) {
                    self.as_mut().set_tracks_json(QString::from(&updated));
                }
            }
        }
        let raw_shelves = self.shelves_json().to_string();
        if let Ok(mut shelves) = serde_json::from_str::<Vec<ShelfSection>>(&raw_shelves) {
            let mut changed = false;
            for shelf in &mut shelves {
                for tr in &mut shelf.tracks {
                    if tr.id == tid || (!tr.catalog_id.is_empty() && tr.catalog_id == tid) {
                        tr.is_favorited = favorited;
                        tr.rating = if favorited { 1 } else { 0 };
                        changed = true;
                    }
                }
            }
            if changed {
                if let Ok(updated) = serde_json::to_string(&shelves) {
                    self.as_mut().set_shelves_json(QString::from(&updated));
                }
            }
        }
    }

    pub fn load_suggestions(mut self: Pin<&mut Self>, term: &QString) {
        let term_str = term.to_string().trim().to_owned();
        let req_id = self.active_suggestion_id.wrapping_add(1);
        self.as_mut().rust_mut().active_suggestion_id = req_id;
        if term_str.is_empty() {
            self.as_mut().set_suggestions_json(QString::from("[]"));
            return;
        }
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());

        shared_runtime().spawn(async move {
            let (sf, lang) = current_locale();
            let res =
                endpoints::fetch_search_suggestion_items(&client, &sf, &lang, &term_str).await;
            if let Ok(list) = res {
                let json = serde_json::to_string(&list).unwrap_or_else(|_| "[]".into());
                let _ = qt_thread.queue(move |mut qobj| {
                    if qobj.as_ref().active_suggestion_id != req_id {
                        return;
                    }
                    qobj.as_mut().set_suggestions_json(QString::from(&json));
                });
            }
        });
    }

    pub fn resolve_track_route(
        self: Pin<&mut Self>,
        track_id: &QString,
        track_kind: &QString,
        target: &QString,
        fallback_term: &QString,
    ) {
        let tid = track_id.to_string().trim().to_owned();
        let tkind = track_kind.to_string().trim().to_owned();
        let tgt = target.to_string().trim().to_ascii_lowercase();
        let fallback = fallback_term.to_string().trim().to_owned();
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        shared_runtime().spawn(async move {
            let (sf, lang) = current_locale();
            let (artist_id, album_id) =
                endpoints::fetch_track_relations(&client, &sf, &lang, &tid, &tkind).await;
            let route = if tgt == "album" {
                if !album_id.is_empty() {
                    if album_id.starts_with("l.") {
                        format!("/library/albums/{album_id}")
                    } else {
                        format!("/album/{album_id}")
                    }
                } else if !fallback.is_empty() {
                    format!("/search?term={fallback}")
                } else {
                    String::new()
                }
            } else if !artist_id.is_empty() {
                if artist_id.starts_with("r.") {
                    format!("/library/artist/{artist_id}")
                } else {
                    format!("/artist/{artist_id}")
                }
            } else if !fallback.is_empty() {
                format!("/search?term={fallback}")
            } else {
                String::new()
            };
            if !route.is_empty() {
                let _ = qt_thread.queue(move |mut qobj| {
                    qobj.as_mut().resolved_route(QString::from(&route));
                });
            }
        });
    }

    pub fn resolve_artist_route(self: Pin<&mut Self>, artist_name: &QString) {
        let name = artist_name.to_string().trim().to_owned();
        if name.is_empty() {
            return;
        }
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        shared_runtime().spawn(async move {
            let (sf, lang) = current_locale();
            let route = if let Some(aid) =
                endpoints::resolve_artist_id_by_name(&client, &sf, &lang, &name).await
            {
                format!("/artist/{aid}")
            } else {
                format!("/search?term={name}")
            };
            let _ = qt_thread.queue(move |mut qobj| {
                qobj.as_mut().resolved_route(QString::from(&route));
            });
        });
    }
}

fn route_kind_name(r: &Route) -> &'static str {
    match r {
        Route::Home => "home",
        Route::New
        | Route::Grouping { .. }
        | Route::Room { .. }
        | Route::MultiRoom { .. }
        | Route::RecommendationSeeAll { .. }
        | Route::ArtistSeeAll { .. }
        | Route::Charts { .. } => "new",
        Route::Concerts { .. } => "concerts",
        Route::ConcertDetail { .. } => "concert",
        Route::ArtistConcerts { .. } => "artist-concerts",
        Route::Curator { .. } => "curator",
        Route::Profile { .. } => "profile",
        Route::LyricsSnippet { .. } => "lyrics-snippet",
        Route::Credits { .. } => "credits",
        Route::Radio => "radio",
        Route::SearchLanding | Route::SearchResults { .. } => "search",
        Route::Album { .. }
        | Route::LibraryAlbum { .. }
        | Route::LibraryDownloadedAlbum { .. }
        | Route::Song { .. } => "album",
        Route::Playlist { .. } | Route::LibraryPlaylist { .. } | Route::LibraryMix { .. } => {
            "playlist"
        }
        Route::LiveRadioSchedule { .. } => "station",
        Route::MusicVideo { .. } => "music-video",
        Route::Artist { id } if id != "all" => "artist",
        Route::LibraryArtist { id } if id != "all" => "artist",
        _ => "library",
    }
}

fn offline_album_key(t: &TrackItem) -> String {
    let raw_aid = t.album_id.trim();
    if !raw_aid.is_empty()
        && raw_aid
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-' || b == b'_')
    {
        return raw_aid.to_owned();
    }
    let basis = if !t.album_name.trim().is_empty() {
        format!(
            "{}::{}",
            t.album_name.trim().to_ascii_lowercase(),
            t.artist_name.trim().to_ascii_lowercase()
        )
    } else {
        format!("single::{}", t.id)
    };
    let mut h: u64 = 0xcbf29ce484222325;
    for b in basis.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("alb-{h:016x}")
}

fn group_downloaded_tracks_into_albums(tracks: &[TrackItem]) -> Vec<LockupItem> {
    let mut order: Vec<String> = Vec::new();
    let mut map: std::collections::HashMap<String, Vec<&TrackItem>> =
        std::collections::HashMap::new();
    for t in tracks {
        let key = offline_album_key(t);
        if !map.contains_key(&key) {
            order.push(key.clone());
        }
        map.entry(key).or_default().push(t);
    }
    let mut albums = Vec::with_capacity(order.len());
    for key in order {
        if let Some(group) = map.get(&key) {
            if let Some(first) = group.first() {
                let title = if !first.album_name.trim().is_empty() {
                    first.album_name.clone()
                } else {
                    first.title.clone()
                };
                let subtitle = first.artist_name.clone();
                let artwork_url = group
                    .iter()
                    .find(|t| !t.artwork_url.is_empty())
                    .map(|t| t.artwork_url.clone())
                    .unwrap_or_default();
                let is_explicit = group.iter().any(|t| t.is_explicit);
                albums.push(LockupItem {
                    id: key.clone(),
                    kind: "downloaded-albums".into(),
                    title,
                    subtitle,
                    artwork_url,
                    route_path: format!("/library/downloaded/album/{key}"),
                    is_explicit,
                    aspect_ratio: "1:1".into(),
                    in_library: true,
                    ..Default::default()
                });
            }
        }
    }
    albums
}

fn unauthenticated_library_page(title: &str) -> PageData {
    PageData {
        title: title.to_owned(),
        subtitle: "Sign in to view your personalized library".into(),
        ..Default::default()
    }
}

fn mock_playlists_list() -> Vec<LockupItem> {
    vec![
        LockupItem {
            id: "p.pin2".into(),
            kind: "library-playlists".into(),
            title: "Late Night Focus".into(),
            subtitle: "Playlist".into(),
            route_path: "/library/playlist/p.pin2".into(),
            aspect_ratio: "square".into(),
            in_library: true,
            ..Default::default()
        },
        LockupItem {
            id: "p.pl2".into(),
            kind: "library-playlists".into(),
            title: "Electronic Essentials".into(),
            subtitle: "Playlist".into(),
            route_path: "/library/playlist/p.pl2".into(),
            aspect_ratio: "square".into(),
            in_library: true,
            ..Default::default()
        },
    ]
}

fn mock_home_page() -> PageData {
    PageData {
        title: "Home".into(),
        shelves: vec![
            ShelfSection {
                id: "home-top-picks".into(),
                title: "Top Picks for You".into(),
                kind: "powerswoosh".into(),
                hide_chevron: true,
                items: vec![
                    LockupItem {
                        id: "1506824657".into(),
                        kind: "albums".into(),
                        title: "Por Primera Vez".into(),
                        subtitle: "Camilo".into(),
                        eyebrow: "Listen Again".into(),
                        hero_artwork_url: "https://is1-ssl.mzstatic.com/image/thumb/Music125/v4/a5/62/6a/a5626ad3-8eca-1db3-fdac-2922982d1a9e/886448400929.jpg/450x600SHT.AMTPPS01.webp?l=en-GB".into(),
                        artwork_url: "https://is1-ssl.mzstatic.com/image/thumb/Music125/v4/a5/62/6a/a5626ad3-8eca-1db3-fdac-2922982d1a9e/886448400929.jpg/300x300bb.webp".into(),
                        bg_color: "#19130f".into(),
                        aspect_ratio: "tall".into(),
                        route_path: "/album/1506824657".into(),
                        ..Default::default()
                    },
                    LockupItem {
                        id: "pl.pm-01ed408c735a7f33da0f84983e4001bc".into(),
                        kind: "playlists".into(),
                        title: "Heavy Rotation".into(),
                        subtitle: "Bridgit Mendler, Prominent Band, J-Rocks, Nasyid Gontor and more".into(),
                        eyebrow: "Made for You".into(),
                        hide_title: true,
                        hero_artwork_url: "https://is1-ssl.mzstatic.com/image/thumb/Features/v4/ef/70/65/ef7065d4-3fe0-267a-120f-307d6075176d/11950a8d-60ab-4baf-8941-d7af0b1bd8b4.png/450x600sr.webp".into(),
                        artwork_url: "https://is1-ssl.mzstatic.com/image/thumb/Features/v4/34/00/93/3400936b-a57c-b446-5f61-3ad62516c170/24791cf4-c09d-4f62-a548-08839d984fbb.png/300x300cc.webp".into(),
                        bg_color: "#cb6900".into(),
                        route_path: "/playlist/pl.pm-01ed408c735a7f33da0f84983e4001bc".into(),
                        aspect_ratio: "tall".into(),
                        ..Default::default()
                    },
                    LockupItem {
                        id: "ra.358614488".into(),
                        kind: "stations".into(),
                        title: "Bridgit Mendler & Similar Artists".into(),
                        subtitle: "".into(),
                        eyebrow: "Featuring Bridgit Mendler".into(),
                        artwork_url: "https://is1-ssl.mzstatic.com/image/thumb/Features124/v4/b6/43/e5/b643e551-c0af-95a1-9b5a-0c76d3489e35/mzl.qlttpcid.jpg/296x296AM.RSMA04.webp?imgLeft=AMCArtistImages211%2Fv4%2F97%2F29%2Ff6%2F9729f658-0695-bcbf-b999-109132dd7aef%2Ffile_cropped.png&imgRight=AMCArtistImages221%2Fv4%2Fb8%2F94%2F67%2Fb8946780-17ee-7897-960b-4365afa4aeae%2Fami-identity-cc64ebed2010125d7f6cfc205f49983d-2025-06-11T16-08-39.460Z_cropped.png".into(),
                        bg_color: "#1a1916".into(),
                        route_path: "/station/ra.358614488".into(),
                        aspect_ratio: "chin".into(),
                        ..Default::default()
                    },
                    LockupItem {
                        id: "1833799253".into(),
                        kind: "albums".into(),
                        title: "Santri Indonesia - Single".into(),
                        subtitle: "Prominent Band".into(),
                        eyebrow: "More from Prominent Band".into(),
                        hero_artwork_url: "https://is1-ssl.mzstatic.com/image/thumb/Music221/v4/08/a2/93/08a29363-0b92-f9e6-13d4-4de798183ea5/artwork.jpg/450x600SHT.AMTPPS01.webp?l=en-GB".into(),
                        artwork_url: "https://is1-ssl.mzstatic.com/image/thumb/Music221/v4/08/a2/93/08a29363-0b92-f9e6-13d4-4de798183ea5/artwork.jpg/300x300bb.webp".into(),
                        bg_color: "#883114".into(),
                        route_path: "/album/1833799253".into(),
                        aspect_ratio: "tall".into(),
                        ..Default::default()
                    },
                    LockupItem {
                        id: "6835545591".into(),
                        kind: "albums".into(),
                        title: "Sebeeny - Single".into(),
                        subtitle: "TUL8TE".into(),
                        eyebrow: "New Release".into(),
                        hero_artwork_url: "https://is1-ssl.mzstatic.com/image/thumb/Music211/v4/27/8e/25/278e255b-a3a7-9a10-8a1f-ae8f5acfa8ef/cover.jpg/450x600SHT.AMTPPS01.webp?l=en-GB".into(),
                        artwork_url: "https://is1-ssl.mzstatic.com/image/thumb/Music211/v4/27/8e/25/278e255b-a3a7-9a10-8a1f-ae8f5acfa8ef/cover.jpg/300x300bb.webp".into(),
                        bg_color: "#255494".into(),
                        route_path: "/album/6835545591".into(),
                        aspect_ratio: "tall".into(),
                        ..Default::default()
                    },
                    LockupItem {
                        id: "ra.q-GAI6IGMxODAzZWRhYmVlMjJlZWMxYWJiNzBmZjc1N2FhOTVm".into(),
                        kind: "stations".into(),
                        title: "Discovery Station".into(),
                        subtitle: "".into(),
                        eyebrow: "Made for You".into(),
                        hero_artwork_url: "https://is1-ssl.mzstatic.com/image/thumb/Features/v4/c4/b7/c6/c4b7c6fe-d415-d431-205d-e0faf3c5ed18/0e9a45f5-5ceb-4319-be31-d873202aae52.png/450x600sr.webp".into(),
                        artwork_url: "https://is1-ssl.mzstatic.com/image/thumb/Features/v4/21/37/6d/21376d86-9cd3-8a84-59ae-7bd4714d70ca/9e12fd03-9adc-444e-b787-b0208f0148bf.png/300x300sr.webp".into(),
                        bg_color: "#451793".into(),
                        route_path: "/station/ra.q-GAI6IGMxODAzZWRhYmVlMjJlZWMxYWJiNzBmZjc1N2FhOTVm".into(),
                        aspect_ratio: "tall".into(),
                        ..Default::default()
                    },
                ],
                tracks: Vec::new(),
                ..Default::default()
            },
            ShelfSection {
                id: "home-recently-played".into(),
                title: "Recently Played".into(),
                kind: "lockup".into(),
                items: vec![
                    LockupItem {
                        id: "1823621944".into(),
                        kind: "albums".into(),
                        title: "All or Nothing".into(),
                        subtitle: "Prominent Band".into(),
                        artwork_url: "https://is1-ssl.mzstatic.com/image/thumb/Music211/v4/76/02/2f/76022f4f-a856-6605-1f08-cbfdf9287160/artwork.jpg/296x296bf.webp".into(),
                        route_path: "/album/1823621944".into(),
                        aspect_ratio: "square".into(),
                        ..Default::default()
                    },
                    LockupItem {
                        id: "1454404942".into(),
                        kind: "albums".into(),
                        title: "Qesset Hob".into(),
                        subtitle: "Ramy Ayach".into(),
                        artwork_url: "https://is1-ssl.mzstatic.com/image/thumb/Music114/v4/f8/bc/fe/f8bcfeb2-0c56-06f3-d2d8-b59aaf43ca8a/Qesset_Hob.jpg/296x296bf.webp".into(),
                        route_path: "/album/1454404942".into(),
                        aspect_ratio: "square".into(),
                        ..Default::default()
                    },
                    LockupItem {
                        id: "l.35fkGk".into(),
                        kind: "library-albums".into(),
                        title: "Por Primera Vez".into(),
                        subtitle: "Camilo".into(),
                        artwork_url: "https://is1-ssl.mzstatic.com/image/thumb/Music125/v4/a5/62/6a/a5626ad3-8eca-1db3-fdac-2922982d1a9e/886448400929.jpg/296x296bf.webp".into(),
                        route_path: "/library/albums/l.35fkGk".into(),
                        aspect_ratio: "square".into(),
                        in_library: true,
                        ..Default::default()
                    },
                    LockupItem {
                        id: "1440623290".into(),
                        kind: "albums".into(),
                        title: "Hello My Name Is... (Deluxe Version)".into(),
                        subtitle: "Bridgit Mendler".into(),
                        artwork_url: "https://is1-ssl.mzstatic.com/image/thumb/Music124/v4/9a/ae/0d/9aae0d53-58d9-5082-bc07-db4223758b6d/00050087287467.rgb.jpg/296x296bf.webp".into(),
                        route_path: "/album/1440623290".into(),
                        aspect_ratio: "square".into(),
                        ..Default::default()
                    },
                    LockupItem {
                        id: "p.KoKOWr2u3mRzJ1K".into(),
                        kind: "library-playlists".into(),
                        title: "Indonesian Music Today".into(),
                        subtitle: "Apple Music Indonesian Music".into(),
                        artwork_url: "https://is1-ssl.mzstatic.com/image/thumb/Features115/v4/bf/dd/8d/bfdd8d51-8402-9aa1-4633-ee85d182adff/U0MtTVMtV1ctSW5kb25lc2lhbl9NdXNpY19Ub2RheS1BREFNX0lEPTEwNDg0Nzg2MTYucG5n.png/296x296SC.DN02.webp".into(),
                        route_path: "/library/playlist/p.KoKOWr2u3mRzJ1K".into(),
                        aspect_ratio: "square".into(),
                        in_library: true,
                        ..Default::default()
                    },
                ],
                tracks: Vec::new(),
                ..Default::default()
            },
            ShelfSection {
                id: "home-more-from".into(),
                title: "Prominent Band".into(),
                header_eyebrow: "More From".into(),
                header_artwork_url: "https://is1-ssl.mzstatic.com/image/thumb/Music116/v4/e6/86/3c/e6863ce8-51dd-642b-36a8-b5f74a85218b/artwork.jpg/120x120ac.webp".into(),
                header_artwork_kind: "artists".into(),
                kind: "lockup".into(),
                items: vec![
                    LockupItem {
                        id: "1645760556".into(),
                        kind: "albums".into(),
                        title: "Tuk Jadi Pemenang (Ost. Super Camp) - Single".into(),
                        subtitle: "Prominent Band".into(),
                        artwork_url: "https://is1-ssl.mzstatic.com/image/thumb/Music122/v4/e2/34/8e/e2348e2a-b914-9486-3d0d-7c1e3e4e9bfe/artwork.jpg/296x296bf.webp".into(),
                        route_path: "/album/1645760556".into(),
                        aspect_ratio: "square".into(),
                        ..Default::default()
                    },
                    LockupItem {
                        id: "1833799253".into(),
                        kind: "albums".into(),
                        title: "Santri Indonesia - Single".into(),
                        subtitle: "Prominent Band".into(),
                        artwork_url: "https://is1-ssl.mzstatic.com/image/thumb/Music221/v4/08/a2/93/08a29363-0b92-f9e6-13d4-4de798183ea5/artwork.jpg/296x296bf.webp".into(),
                        route_path: "/album/1833799253".into(),
                        aspect_ratio: "square".into(),
                        ..Default::default()
                    },
                    LockupItem {
                        id: "6795882301".into(),
                        kind: "albums".into(),
                        title: "Instrumental Album (Acoustic Version)".into(),
                        subtitle: "Prominent Band".into(),
                        artwork_url: "https://is1-ssl.mzstatic.com/image/thumb/Music211/v4/b3/1c/2b/b31c2b61-419d-083c-a84f-690750c0f4fb/artwork.jpg/296x296bf.webp".into(),
                        route_path: "/album/6795882301".into(),
                        aspect_ratio: "square".into(),
                        ..Default::default()
                    },
                    LockupItem {
                        id: "1606548514".into(),
                        kind: "albums".into(),
                        title: "Tetap Bersamamu (Ost. Yudisium 593) - Single".into(),
                        subtitle: "Prominent Band".into(),
                        artwork_url: "https://is1-ssl.mzstatic.com/image/thumb/Music126/v4/85/9d/1a/859d1a44-5e63-1c63-9927-80c39f160644/artwork.jpg/296x296bf.webp".into(),
                        route_path: "/album/1606548514".into(),
                        aspect_ratio: "square".into(),
                        ..Default::default()
                    },
                    LockupItem {
                        id: "1885973347".into(),
                        kind: "albums".into(),
                        title: "Sang Terdepan (feat. Immortal FC) - Single".into(),
                        subtitle: "Prominent Band".into(),
                        artwork_url: "https://is1-ssl.mzstatic.com/image/thumb/Music221/v4/73/bd/99/73bd9993-d3f4-f11e-08bc-9789667f1c67/artwork.jpg/296x296bf.webp".into(),
                        route_path: "/album/1885973347".into(),
                        aspect_ratio: "square".into(),
                        ..Default::default()
                    },
                ],
                tracks: Vec::new(),
                ..Default::default()
            },
            ShelfSection {
                id: "home-circle-artists".into(),
                title: "More Like Daft Punk".into(),
                kind: "circle_lockup".into(),
                items: vec![
                    LockupItem {
                        id: "5468295".into(),
                        kind: "artists".into(),
                        title: "Daft Punk".into(),
                        subtitle: "Artist".into(),
                        route_path: "/artist/5468295".into(),
                        aspect_ratio: "circle".into(),
                        ..Default::default()
                    },
                    LockupItem {
                        id: "29457249".into(),
                        kind: "artists".into(),
                        title: "Justice".into(),
                        subtitle: "Artist".into(),
                        route_path: "/artist/29457249".into(),
                        aspect_ratio: "circle".into(),
                        ..Default::default()
                    },
                    LockupItem {
                        id: "412778295".into(),
                        kind: "artists".into(),
                        title: "Disclosure".into(),
                        subtitle: "Artist".into(),
                        route_path: "/artist/412778295".into(),
                        aspect_ratio: "circle".into(),
                        ..Default::default()
                    },
                    LockupItem {
                        id: "312095".into(),
                        kind: "artists".into(),
                        title: "Kavinsky".into(),
                        subtitle: "Artist".into(),
                        route_path: "/artist/312095".into(),
                        aspect_ratio: "circle".into(),
                        ..Default::default()
                    },
                    LockupItem {
                        id: "651789".into(),
                        kind: "artists".into(),
                        title: "M83".into(),
                        subtitle: "Artist".into(),
                        route_path: "/artist/651789".into(),
                        aspect_ratio: "circle".into(),
                        ..Default::default()
                    },
                ],
                tracks: Vec::new(),
                ..Default::default()
            },
        ],
        ..Default::default()
    }
}

fn mock_library_page(title: &str) -> PageData {
    PageData {
        title: title.to_owned(),
        shelves: vec![ShelfSection {
            id: format!("mock-{}", title.to_ascii_lowercase().replace(' ', "-")),
            title: title.to_owned(),
            kind: "lockup".into(),
            items: vec![
                LockupItem {
                    id: "l.pin1".into(),
                    kind: "library-albums".into(),
                    title: "Random Access Memories".into(),
                    subtitle: "Daft Punk".into(),
                    route_path: "/library/albums/l.pin1".into(),
                    aspect_ratio: "square".into(),
                    in_library: true,
                    ..Default::default()
                },
                LockupItem {
                    id: "p.pin2".into(),
                    kind: "library-playlists".into(),
                    title: "Late Night Focus".into(),
                    subtitle: "Playlist".into(),
                    route_path: "/library/playlist/p.pin2".into(),
                    aspect_ratio: "square".into(),
                    in_library: true,
                    ..Default::default()
                },
            ],
            tracks: Vec::new(),
            ..Default::default()
        }],
        ..Default::default()
    }
}

fn mock_library_songs_page() -> PageData {
    PageData {
        title: "Songs".into(),
        tracks: vec![
            TrackItem {
                id: "s.1".into(),
                track_number: 1,
                disc_number: 1,
                title: "Get Lucky".into(),
                artist_name: "Daft Punk".into(),
                album_name: "Random Access Memories".into(),
                duration_ms: 248000,
                kind: "library-songs".into(),
                in_library: true,
                ..Default::default()
            },
            TrackItem {
                id: "s.2".into(),
                track_number: 2,
                disc_number: 1,
                title: "Instant Crush".into(),
                artist_name: "Daft Punk".into(),
                album_name: "Random Access Memories".into(),
                duration_ms: 337000,
                kind: "library-songs".into(),
                in_library: true,
                ..Default::default()
            },
        ],
        ..Default::default()
    }
}

fn mock_library_album_detail(id: &str) -> PageData {
    let mut p = mock_library_songs_page();
    p.title = "Random Access Memories".into();
    p.subtitle = "Daft Punk".into();
    p.genre = "Electronic".into();
    p.release_date = "2013-05-17".into();
    p.resource_id = id.to_owned();
    p.resource_kind = "library-albums".into();
    p.in_library = true;
    p
}

fn mock_library_playlist_detail(id: &str) -> PageData {
    let mut p = mock_library_songs_page();
    p.title = "Late Night Focus".into();
    p.subtitle = "Your Library".into();
    p.resource_id = id.to_owned();
    p.resource_kind = "library-playlists".into();
    p.in_library = true;
    p
}

fn mock_library_search_page(term: &str) -> PageData {
    let mut p = mock_library_page(&format!("Results for “{term}”"));
    p.subtitle = "Your Library".into();
    p
}


pub struct PlayerBridgeRust {
    is_playing: bool,
    is_loading: bool,
    has_track: bool,
    is_preview: bool,
    audio_badge: QString,
    audio_detail: QString,
    audio_quality: QString,
    sing_available: bool,
    sing_enabled: bool,
    sing_downloading: bool,
    sing_download_progress: f64,
    sing_status: QString,
    sing_backend: QString,
    sing_model: QString,
    vocal_level: f64,
    track_id: QString,
    track_kind: QString,
    track_title: QString,
    track_is_explicit: bool,
    track_subtitle: QString,
    track_artist: QString,
    track_album: QString,
    track_artwork_url: QString,
    track_artwork_video_url: QString,
    track_artist_id: QString,
    track_album_id: QString,
    track_is_favorited: bool,
    position_ms: i64,
    duration_ms: i64,
    progress: f64,
    is_shuffled: bool,
    repeat_mode: i32,
    autoplay_enabled: bool,
    volume: f64,
    is_muted: bool,
    lyrics_open: bool,
    queue_open: bool,
    current_index: i32,
    queue_json: QString,
    history_json: QString,
    playback_error: QString,
    drm_cdm_loaded: bool,
    drm_device_info: QString,
    is_video: bool,
    video_url: QString,
    video_subtitles_json: QString,
    discord_rpc_status: QString,
    lastfm_status: QString,
    wrapper_status: QString,
    lastfm_pending_token: QString,
    lastfm_auth_url: QString,
    lastfm_session_key: QString,
    lastfm_username: QString,
    offline_stats_json: QString,
    offline_status_message: QString,
    offline_revision: i32,
    cast_connected: bool,
    cast_connecting: bool,
    cast_scanning: bool,
    cast_device_id: QString,
    cast_device_name: QString,
    cast_device_protocol: QString,
    cast_status_text: QString,
    cast_devices_json: QString,
    cast_stream_url: QString,
    cast_error: QString,
    cast_tv_visuals_active: bool,
    cast_ffmpeg_available: bool,
    cast_local_screen_enabled: bool,
    last_video_seek_seq: u64,
}

impl Default for PlayerBridgeRust {
    fn default() -> Self {
        Self {
            is_playing: false,
            is_loading: false,
            has_track: false,
            is_preview: false,
            audio_badge: QString::default(),
            audio_detail: QString::default(),
            audio_quality: QString::from("aac"),
            sing_available: false,
            sing_enabled: false,
            sing_downloading: false,
            sing_download_progress: 0.0,
            sing_status: QString::from("Off"),
            sing_backend: QString::from("onnx_gpu"),
            sing_model: QString::from(amuseic_playback::SingModelKind::default_for_platform().as_str_key()),
            vocal_level: 0.15,
            track_id: QString::default(),
            track_kind: QString::default(),
            track_title: QString::default(),
            track_is_explicit: false,
            track_subtitle: QString::default(),
            track_artist: QString::default(),
            track_album: QString::default(),
            track_artwork_url: QString::default(),
            track_artwork_video_url: QString::default(),
            track_artist_id: QString::default(),
            track_album_id: QString::default(),
            track_is_favorited: false,
            position_ms: 0,
            duration_ms: 0,
            progress: 0.0,
            is_shuffled: false,
            repeat_mode: 0,
            autoplay_enabled: true,
            volume: 0.8,
            is_muted: false,
            lyrics_open: false,
            queue_open: false,
            current_index: -1,
            queue_json: QString::from("[]"),
            history_json: QString::from("[]"),
            playback_error: QString::default(),
            drm_cdm_loaded: false,
            drm_device_info: QString::default(),
            is_video: false,
            video_url: QString::default(),
            video_subtitles_json: QString::from("[]"),
            discord_rpc_status: QString::from("Disabled"),
            lastfm_status: QString::from("Disabled"),
            wrapper_status: QString::from("Not configured"),
            lastfm_pending_token: QString::default(),
            lastfm_auth_url: QString::default(),
            lastfm_session_key: QString::default(),
            lastfm_username: QString::default(),
            offline_stats_json: QString::from("{}"),
            offline_status_message: QString::default(),
            offline_revision: 0,
            cast_connected: false,
            cast_connecting: false,
            cast_scanning: false,
            cast_device_id: QString::default(),
            cast_device_name: QString::default(),
            cast_device_protocol: QString::default(),
            cast_status_text: QString::default(),
            cast_devices_json: QString::from("[]"),
            cast_stream_url: QString::default(),
            cast_error: QString::default(),
            cast_tv_visuals_active: false,
            cast_ffmpeg_available: amuseic_playback::cast::is_ffmpeg_available(),
            cast_local_screen_enabled: is_local_cast_flag_enabled(),
            last_video_seek_seq: 0,
        }
    }
}

fn format_wvd_info(info: &WvdDeviceInfo) -> String {
    let label = [info.company_name.as_str(), info.model_name.as_str()]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if label.is_empty() {
        format!("Widevine L{}", info.security_level)
    } else {
        format!("Widevine L{} ({label})", info.security_level)
    }
}

fn resolve_cast_inputs(
    snap: &PlaybackSnapshot,
) -> (
    amuseic_playback::CastTrackMetadata,
    Option<amuseic_playback::CastDirectSource>,
    bool,
) {
    let meta = amuseic_playback::CastTrackMetadata {
        title: snap.track_title.clone(),
        artist: snap.track_artist.clone(),
        album: snap.track_album.clone(),
        artwork_url: snap.track_artwork_url.clone(),
        duration_ms: snap.duration_ms,
        is_video: snap.is_video,
    };
    if snap.is_video && !snap.video_url.trim().is_empty() {
        let lan_ip = amuseic_playback::cast::detect_lan_ipv4();
        let lan_url = snap
            .video_url
            .replace("http://127.0.0.1:", &format!("http://{lan_ip}:"))
            .replace("http://localhost:", &format!("http://{lan_ip}:"));
        let ctype = if lan_url.contains(".m3u8") {
            "application/vnd.apple.mpegurl"
        } else {
            "video/mp4"
        };
        return (
            meta,
            Some(amuseic_playback::CastDirectSource::DirectUrl {
                url: lan_url,
                content_type: ctype.to_owned(),
                is_live: false,
            }),
            false,
        );
    }
    let backend = shared_hls_backend();
    let sing_on = backend.sing_engine().is_enabled();
    let direct_source = if sing_on {
        None
    } else {
        backend.current_cast_source()
    };
    (meta, direct_source, sing_on)
}

fn apply_cast_status_to_qt(
    qt_thread: &cxx_qt::CxxQtThread<qobject::PlayerBridge>,
    st: amuseic_playback::CastStatus,
) {
    let _ = qt_thread.queue(move |mut qobj| {
        qobj.as_mut().set_cast_connected(st.connected);
        qobj.as_mut().set_cast_connecting(st.connecting);
        qobj.as_mut().set_cast_scanning(st.scanning);
        qobj.as_mut().set_cast_device_id(QString::from(&st.device_id));
        qobj.as_mut().set_cast_device_name(QString::from(&st.device_name));
        qobj.as_mut()
            .set_cast_device_protocol(QString::from(&st.protocol));
        qobj.as_mut().set_cast_status_text(QString::from(&st.state));
        qobj.as_mut().set_cast_stream_url(QString::from(&st.stream_url));
        qobj.as_mut().set_cast_error(QString::from(&st.error));
        qobj.as_mut().set_cast_tv_visuals_active(st.tv_visuals_active);
    });
}

fn spawn_cast_sing_refresh() {
    let cast = Arc::clone(shared_cast_manager());
    if !cast.is_active() {
        return;
    }
    let ctrl = Arc::clone(shared_controller());
    shared_runtime().spawn(async move {
        let snap = ctrl.snapshot().await;
        let (meta, direct_source, sing_on) = resolve_cast_inputs(&snap);
        cast.update_track(meta, direct_source, sing_on, snap.position_ms)
            .await;
    });
}

fn push_snapshot_to_qt(
    qt_thread: &cxx_qt::CxxQtThread<qobject::PlayerBridge>,
    snap: PlaybackSnapshot,
) {
    {
        let cast = Arc::clone(shared_cast_manager());
        if cast.is_active() {
            let (meta, direct_source, sing_on) = resolve_cast_inputs(&snap);
            let is_playing = snap.is_playing;
            let pos_ms = snap.position_ms;
            let qt_cast = qt_thread.clone();
            shared_runtime().spawn(async move {
                let prev_tv = cast.is_tv_visuals_active();
                cast.update_track(meta, direct_source, sing_on, pos_ms).await;
                cast.set_playing(is_playing).await;
                if cast.is_tv_visuals_active() != prev_tv {
                    let st = cast.status().await;
                    apply_cast_status_to_qt(&qt_cast, st);
                }
            });
        }
    }
    {
        let (sf, _) = current_locale();
        let track_snap = crate::integrations::TrackSnapshot {
            has_track: snap.has_track,
            is_playing: snap.is_playing,
            track_id: snap.track_id.clone(),
            title: snap.track_title.clone(),
            artist: snap.track_artist.clone(),
            album: snap.track_album.clone(),
            artwork_url: snap.track_artwork_url.clone(),
            position_ms: snap.position_ms,
            duration_ms: snap.duration_ms,
            storefront: sf,
        };
        let qt_int = qt_thread.clone();
        shared_runtime().spawn(async move {
            let (d_st, l_st) = crate::integrations::shared_integrations()
                .on_playback_tick(track_snap)
                .await;
            if d_st.is_some() || l_st.is_some() {
                let _ = qt_int.queue(move |mut qobj| {
                    if let Some(ds) = d_st {
                        let q = QString::from(&ds);
                        if qobj.discord_rpc_status() != &q {
                            qobj.as_mut().set_discord_rpc_status(q);
                        }
                    }
                    if let Some(ls) = l_st {
                        let q = QString::from(&ls);
                        if qobj.lastfm_status() != &q {
                            qobj.as_mut().set_lastfm_status(q);
                        }
                    }
                });
            }
        });
    }
    let queue_json = serde_json::to_string(&snap.queue).unwrap_or_else(|_| "[]".into());
    let history_json = serde_json::to_string(&snap.history).unwrap_or_else(|_| "[]".into());
    let qt_thread_fav = qt_thread.clone();
    let qt_thread_artvid = qt_thread.clone();
    let _ = qt_thread.queue(move |mut qobj| {
        let new_tid = QString::from(&snap.track_id);
        let track_changed = qobj.track_id() != &new_tid;
        qobj.as_mut().set_is_playing(snap.is_playing);
        qobj.as_mut().set_is_loading(snap.is_loading);
        qobj.as_mut().set_has_track(snap.has_track);
        qobj.as_mut().set_is_preview(snap.is_preview);
        let sing_eng = shared_hls_backend().sing_engine();
        let eff_badge = if snap.audio_badge.is_empty() && sing_eng.is_enabled() {
            "Sing"
        } else {
            snap.audio_badge.as_str()
        };
        qobj.as_mut().set_audio_badge(QString::from(eff_badge));
        qobj.as_mut()
            .set_audio_detail(QString::from(&snap.audio_detail));
        qobj.as_mut()
            .set_audio_quality(QString::from(&snap.audio_quality));
        qobj.as_mut().set_track_id(new_tid);
        qobj.as_mut()
            .set_track_kind(QString::from(&snap.track_kind));
        qobj.as_mut()
            .set_track_title(QString::from(&snap.track_title));
        qobj.as_mut().set_track_is_explicit(snap.track_is_explicit);
        qobj.as_mut()
            .set_track_subtitle(QString::from(&snap.track_subtitle));
        qobj.as_mut()
            .set_track_artist(QString::from(&snap.track_artist));
        qobj.as_mut()
            .set_track_album(QString::from(&snap.track_album));
        qobj.as_mut()
            .set_track_artwork_url(QString::from(&snap.track_artwork_url));
        qobj.as_mut()
            .set_track_artist_id(QString::from(&snap.track_artist_id));
        qobj.as_mut()
            .set_track_album_id(QString::from(&snap.track_album_id));
        let synced_snap_pos = shared_cast_manager().sync_position_ms(snap.position_ms);
        let synced_snap_prog = if snap.duration_ms > 0 {
            (synced_snap_pos as f64 / snap.duration_ms as f64).clamp(0.0, 1.0)
        } else {
            snap.progress
        };
        qobj.as_mut().set_position_ms(synced_snap_pos as i64);
        qobj.as_mut().set_duration_ms(snap.duration_ms as i64);
        qobj.as_mut().set_progress(synced_snap_prog);
        qobj.as_mut().set_is_shuffled(snap.is_shuffled);
        qobj.as_mut().set_repeat_mode(snap.repeat_mode);
        qobj.as_mut().set_autoplay_enabled(snap.autoplay_enabled);
        qobj.as_mut().set_volume(snap.volume);
        qobj.as_mut().set_is_muted(snap.is_muted);
        qobj.as_mut().set_current_index(snap.current_index);
        let queue_q = QString::from(&queue_json);
        if qobj.queue_json() != &queue_q {
            qobj.as_mut().set_queue_json(queue_q);
        }
        let history_q = QString::from(&history_json);
        if qobj.history_json() != &history_q {
            qobj.as_mut().set_history_json(history_q);
        }
        qobj.as_mut().set_is_video(snap.is_video);
        qobj.as_mut().set_video_url(QString::from(&snap.video_url));
        qobj.as_mut()
            .set_video_subtitles_json(QString::from(&snap.video_subtitles_json));
        if snap.is_video && snap.video_seek_seq != qobj.rust().last_video_seek_seq {
            qobj.as_mut().rust_mut().last_video_seek_seq = snap.video_seek_seq;
            qobj.as_mut().video_seek_requested(snap.video_seek_ms as i64);
        }
        if !snap.status_notice.is_empty() {
            let notice = QString::from(&snap.status_notice);
            if qobj.playback_error() != &notice {
                qobj.as_mut().set_playback_error(notice);
            }
        }
        if track_changed {
            qobj.as_mut().set_track_is_favorited(false);
            qobj.as_mut()
                .set_track_artwork_video_url(QString::default());
            let tid = snap.track_id.clone();
            let tkind = snap.track_kind.clone();
            let talb = snap.track_album_id.clone();
            let tart = snap.track_artist_id.clone();
            if !tid.is_empty() {
                if tart.is_empty() || talb.is_empty() {
                    let tid_rel = tid.clone();
                    let tkind_rel = tkind.clone();
                    let qt_thread_rel = qt_thread_fav.clone();
                    shared_runtime().spawn(async move {
                        let client = Arc::clone(shared_client());
                        let (sf, lang) = current_locale();
                        let (aid, albid) = endpoints::fetch_track_relations(
                            &client, &sf, &lang, &tid_rel, &tkind_rel,
                        )
                        .await;
                        if !aid.is_empty() || !albid.is_empty() {
                            let expected = QString::from(&tid_rel);
                            let _ = qt_thread_rel.queue(move |mut q| {
                                if q.track_id() == &expected {
                                    if !aid.is_empty() && q.track_artist_id().is_empty() {
                                        q.as_mut().set_track_artist_id(QString::from(&aid));
                                    }
                                    if !albid.is_empty() && q.track_album_id().is_empty() {
                                        q.as_mut().set_track_album_id(QString::from(&albid));
                                    }
                                }
                            });
                        }
                    });
                }
                let tid_fav = tid.clone();
                let tkind_fav = tkind.clone();
                shared_runtime().spawn(async move {
                    let client = Arc::clone(shared_client());
                    let (sf, lang) = current_locale();
                    let fav = endpoints::fetch_track_favorite_state(
                        &client, &sf, &lang, &tkind_fav, &tid_fav,
                    )
                    .await;
                    let expected = QString::from(&tid_fav);
                    let _ = qt_thread_fav.queue(move |mut q| {
                        if q.track_id() == &expected {
                            q.as_mut().set_track_is_favorited(fav);
                        }
                    });
                });
                shared_runtime().spawn(async move {
                    static ART_VIDEO_CACHE: OnceLock<StdRwLock<HashMap<String, String>>> =
                        OnceLock::new();
                    let cache = ART_VIDEO_CACHE.get_or_init(|| StdRwLock::new(HashMap::new()));
                    let cache_key = if !talb.is_empty() {
                        talb.clone()
                    } else {
                        tid.clone()
                    };
                    let cached = cache.read().ok().and_then(|m| m.get(&cache_key).cloned());
                    let video_url = match cached {
                        Some(v) => v,
                        None => {
                            let client = Arc::clone(shared_client());
                            let (sf, lang) = current_locale();
                            let v = endpoints::fetch_track_editorial_video(
                                &client, &sf, &lang, &tid, &talb, &tkind,
                            )
                            .await;
                            if let Ok(mut m) = cache.write() {
                                if m.len() >= 256 {
                                    if let Some(evict_key) = m.keys().next().cloned() {
                                        m.remove(&evict_key);
                                    }
                                }
                                m.insert(cache_key, v.clone());
                            }
                            v
                        }
                    };
                    if !video_url.is_empty() {
                        let expected = QString::from(&tid);
                        let vq = QString::from(&video_url);
                        let _ = qt_thread_artvid.queue(move |mut q| {
                            if q.track_id() == &expected {
                                q.as_mut().set_track_artwork_video_url(vq);
                            }
                        });
                    }
                });
            }
        }
    });
}

fn parse_track_from_payload(val: &serde_json::Value) -> Option<TrackItem> {
    if let Ok(t) = serde_json::from_value::<TrackItem>(val.clone()) {
        if !t.id.is_empty() || !t.preview_url.is_empty() {
            return Some(t);
        }
    }
    None
}

async fn resolve_tracks_from_payload_json(
    payload_str: &str,
    sf: &str,
    lang: &str,
) -> Result<(Vec<TrackItem>, Option<String>), String> {
    let val: serde_json::Value =
        serde_json::from_str(payload_str).map_err(|e| format!("invalid payload: {e}"))?;
    let kind = val
        .get("kind")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_owned();
    let id = val
        .get("id")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_owned();

    let has_full_track_fields = val.get("preview_url").and_then(|v| v.as_str()).is_some()
        || val.get("track_number").is_some();
    if has_full_track_fields {
        if let Some(t) = parse_track_from_payload(&val) {
            if !t.preview_url.is_empty() || !t.id.is_empty() {
                return Ok((vec![t], None));
            }
        }
    }

    if !id.is_empty() && kind == "downloaded-albums" {
        let mut album_tracks: Vec<TrackItem> = shared_controller()
            .list_downloaded_tracks()
            .into_iter()
            .filter(|t| offline_album_key(t) == id)
            .collect();
        album_tracks.sort_by(|a, b| {
            a.disc_number
                .cmp(&b.disc_number)
                .then_with(|| a.track_number.cmp(&b.track_number))
                .then_with(|| a.title.cmp(&b.title))
        });
        return Ok((album_tracks, Some(id)));
    }

    if !id.is_empty() && !kind.is_empty() {
        let tracks = endpoints::fetch_container_tracks(shared_client(), sf, lang, &kind, &id)
            .await
            .map_err(|e| e.to_string())?;
        return Ok((tracks, Some(id)));
    }
    Err("missing playable id or track payload".into())
}

fn spawn_batch_track_downloads(
    qt_thread: cxx_qt::CxxQtThread<qobject::PlayerBridge>,
    ctrl: Arc<MusicKitController>,
    tracks: Vec<TrackItem>,
) {
    shared_runtime().spawn(async move {
        let pending: Vec<TrackItem> = tracks
            .into_iter()
            .filter(|t| {
                !matches!(
                    t.kind.as_str(),
                    "music-videos" | "library-music-videos" | "uploaded-videos" | "stations"
                ) && !ctrl.offline_storage().is_track_downloaded(&t.id, &t.catalog_id)
            })
            .collect();

        if pending.is_empty() {
            let stats = serde_json::to_string(&ctrl.offline_storage_stats())
                .unwrap_or_else(|_| "{}".into());
            let _ = qt_thread.queue(move |mut q| {
                q.as_mut().set_offline_stats_json(QString::from(&stats));
                q.as_mut()
                    .set_offline_status_message(QString::from("Album is already downloaded"));
            });
            return;
        }

        struct PollDoneGuard(Arc<std::sync::atomic::AtomicBool>);
        impl Drop for PollDoneGuard {
            fn drop(&mut self) {
                self.0.store(true, std::sync::atomic::Ordering::Relaxed);
            }
        }
        let poll_done = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let _poll_guard = PollDoneGuard(Arc::clone(&poll_done));
        let poll_done_bg = Arc::clone(&poll_done);
        let ctrl_poll = Arc::clone(&ctrl);
        let qt_poll = qt_thread.clone();
        tokio::spawn(async move {
            let mut prev = String::new();
            while !poll_done_bg.load(std::sync::atomic::Ordering::Relaxed) {
                let json = serde_json::to_string(&ctrl_poll.offline_storage_stats())
                    .unwrap_or_else(|_| "{}".into());
                if json != prev {
                    prev = json.clone();
                    let _ = qt_poll.queue(move |mut q| {
                        q.as_mut().set_offline_stats_json(QString::from(&json));
                    });
                }
                tokio::time::sleep(std::time::Duration::from_millis(200)).await;
            }
        });

        let sem = Arc::new(tokio::sync::Semaphore::new(2));
        let mut handles = Vec::with_capacity(pending.len());
        for track in pending {
            let sem_c = Arc::clone(&sem);
            let ctrl_c = Arc::clone(&ctrl);
            handles.push(tokio::spawn(async move {
                let _permit = sem_c.acquire_owned().await;
                ctrl_c.download_track_for_offline(track).await.is_ok()
            }));
        }

        let mut ok_count = 0usize;
        let mut fail_count = 0usize;
        for h in handles {
            match h.await {
                Ok(true) => ok_count += 1,
                _ => fail_count += 1,
            }
        }
        poll_done.store(true, std::sync::atomic::Ordering::Relaxed);

        let stats_done = serde_json::to_string(&ctrl.offline_storage_stats())
            .unwrap_or_else(|_| "{}".into());
        let msg = if fail_count == 0 {
            format!("Downloaded {ok_count} song(s)")
        } else if ok_count == 0 {
            format!("Album download failed ({fail_count} song(s))")
        } else {
            format!("Downloaded {ok_count} song(s), {fail_count} failed")
        };
        let _ = qt_thread.queue(move |mut q| {
            q.as_mut()
                .set_offline_stats_json(QString::from(&stats_done));
            q.as_mut().set_offline_status_message(QString::from(&msg));
            let rev = *q.offline_revision() + 1;
            q.as_mut().set_offline_revision(rev);
        });
    });
}

impl qobject::PlayerBridge {
    pub fn init_player(mut self: Pin<&mut Self>) {
        static PLAYER_INIT: std::sync::atomic::AtomicBool =
            std::sync::atomic::AtomicBool::new(false);
        if PLAYER_INIT
            .compare_exchange(
                false,
                true,
                std::sync::atomic::Ordering::AcqRel,
                std::sync::atomic::Ordering::Acquire,
            )
            .is_err()
        {
            return;
        }
        let ctrl = Arc::clone(shared_controller());
        if let Some(dir) = amuseic_playback::widevine_cdm::default_wvd_config_path()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        {
            if let Ok(saved) = std::fs::read_to_string(dir.join("audio_quality.txt")) {
                let parsed = amuseic_playback::AudioQuality::from_str_key(&saved);
                self.as_mut()
                    .set_audio_quality(QString::from(parsed.as_str_key()));
                let ctrl_q = Arc::clone(&ctrl);
                shared_runtime().spawn(async move {
                    ctrl_q.set_audio_quality(parsed).await;
                });
            }
        }
        let sing_eng = shared_hls_backend().sing_engine();
        self.as_mut().set_sing_available(sing_eng.is_available());
        self.as_mut().set_sing_enabled(sing_eng.is_enabled());
        self.as_mut()
            .set_vocal_level(f64::from(sing_eng.vocal_level()));
        if let Some(info) = shared_hls_backend().cdm().device_info() {
            self.as_mut().set_drm_cdm_loaded(true);
            self.as_mut()
                .set_drm_device_info(QString::from(&format_wvd_info(&info)));
        }
        if let Some(settings_path) = settings_file_path() {
            if let Ok(raw) = std::fs::read_to_string(&settings_path) {
                if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
                    let cache_enabled = val
                        .get("songCacheEnabled")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(true);
                    let cache_max_mb = val
                        .get("songCacheMaxMb")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(512);
                    ctrl.set_song_cache_config(
                        cache_enabled,
                        cache_max_mb.saturating_mul(1024 * 1024),
                    );
                }
            }
        }
        let purged = ctrl.enforce_offline_lease();
        let initial_stats_json = serde_json::to_string(&ctrl.offline_storage_stats())
            .unwrap_or_else(|_| "{}".into());
        self.as_mut()
            .set_offline_stats_json(QString::from(&initial_stats_json));
        if purged > 0 {
            self.as_mut().set_offline_status_message(QString::from(&format!(
                "{purged} offline download(s) expired after 30 days offline."
            )));
        }
        let qt_thread_cast = self.qt_thread();
        let ctrl_cast = Arc::clone(&ctrl);
        shared_runtime().spawn(async move {
            let mut rx = shared_cast_manager().subscribe_remote_events();
            loop {
                match rx.recv().await {
                    Ok(ev) => {
                        let cast = Arc::clone(shared_cast_manager());
                        if !cast.is_active() {
                            continue;
                        }
                        match ev {
                            amuseic_playback::CastRemoteEvent::Paused => {
                                cast.sync_remote_state(Some(false), None).await;
                                if ctrl_cast.snapshot().await.is_playing {
                                    let _ = ctrl_cast.pause().await;
                                }
                            }
                            amuseic_playback::CastRemoteEvent::Playing => {
                                cast.sync_remote_state(Some(true), None).await;
                                if !ctrl_cast.snapshot().await.is_playing {
                                    let _ = ctrl_cast.play().await;
                                }
                            }
                            amuseic_playback::CastRemoteEvent::Seeked(pos_ms) => {
                                let _ = ctrl_cast.seek_ms(pos_ms).await;
                            }
                            amuseic_playback::CastRemoteEvent::VolumeChanged { level, muted } => {
                                cast.sync_remote_state(None, Some((level, muted))).await;
                                let snap = ctrl_cast.snapshot().await;
                                if (snap.volume as f32 - level).abs() > 0.02 {
                                    let _ = ctrl_cast.set_volume(level).await;
                                }
                                if snap.is_muted != muted {
                                    let _ = ctrl_cast.toggle_mute().await;
                                }
                            }
                            amuseic_playback::CastRemoteEvent::Disconnected => {
                                let st = cast.disconnect().await;
                                apply_cast_status_to_qt(&qt_thread_cast, st);
                            }
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                }
            }
        });
        let qt_thread_cast_pos = self.qt_thread();
        let ctrl_cast_pos = Arc::clone(&ctrl);
        shared_runtime().spawn(async move {
            let mut last_pushed_ms: Option<u64> = None;
            loop {
                let cast = shared_cast_manager();
                if !cast.is_active() {
                    last_pushed_ms = None;
                    tokio::time::sleep(std::time::Duration::from_millis(2000)).await;
                    continue;
                }
                tokio::time::sleep(std::time::Duration::from_millis(250)).await;
                let Some(remote_ms) = cast.remote_position_ms() else {
                    last_pushed_ms = None;
                    continue;
                };
                let snap = ctrl_cast_pos.snapshot().await;
                if !snap.has_track || (!snap.is_playing && last_pushed_ms == Some(remote_ms)) {
                    continue;
                }
                last_pushed_ms = Some(remote_ms);
                let dur = if snap.duration_ms > 0 {
                    snap.duration_ms
                } else {
                    cast.remote_duration_ms()
                };
                let clamped = if dur > 0 { remote_ms.min(dur) } else { remote_ms };
                let prog = if dur > 0 {
                    (clamped as f64 / dur as f64).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                if snap.is_video {
                    ctrl_cast_pos.sync_video_progress(clamped, dur).await;
                }
                let _ = qt_thread_cast_pos.queue(move |mut qobj| {
                    qobj.as_mut().set_position_ms(clamped as i64);
                    if dur > 0 {
                        qobj.as_mut().set_duration_ms(dur as i64);
                    }
                    qobj.as_mut().set_progress(prog);
                });
            }
        });
        let qt_thread = self.qt_thread();
        let qt_thread_pos = self.qt_thread();
        let ctrl_pos = Arc::clone(&ctrl);
        shared_runtime().spawn(async move {
            let mut pos_rx = ctrl_pos.subscribe_position_ticks();
            let mut last_persisted = std::time::Instant::now();
            loop {
                match pos_rx.recv().await {
                    Ok(tick) => {
                        let synced_pos = shared_cast_manager().sync_position_ms(tick.position_ms);
                        let synced_prog = if tick.duration_ms > 0 {
                            (synced_pos as f64 / tick.duration_ms as f64).clamp(0.0, 1.0)
                        } else {
                            tick.progress
                        };
                        let _ = qt_thread_pos.queue(move |mut qobj| {
                            qobj.as_mut().set_position_ms(synced_pos as i64);
                            if tick.duration_ms > 0 {
                                qobj.as_mut().set_duration_ms(tick.duration_ms as i64);
                            }
                            qobj.as_mut().set_progress(synced_prog);
                        });
                        if last_persisted.elapsed() >= std::time::Duration::from_secs(5) {
                            last_persisted = std::time::Instant::now();
                            let state = ctrl_pos.export_persisted_state().await;
                            save_persisted_playback_state(&state);
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                }
            }
        });
        shared_runtime().spawn(async move {
            let (sf, lang) = current_locale();
            ctrl.set_locale(&sf, &lang).await;
            if let Some(saved) = load_persisted_playback_state() {
                ctrl.restore_persisted_state(saved).await;
            }
            push_snapshot_to_qt(&qt_thread, ctrl.snapshot().await);

            let mut rx = ctrl.subscribe_snapshots();
            loop {
                match rx.recv().await {
                    Ok(snap) => {
                        push_snapshot_to_qt(&qt_thread, snap);
                        let state = ctrl.export_persisted_state().await;
                        save_persisted_playback_state(&state);
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                }
            }
        });
    }

    pub fn save_playback_state(&self) {
        let ctrl = Arc::clone(shared_controller());
        let state = shared_runtime().block_on(async move { ctrl.export_persisted_state().await });
        save_persisted_playback_state(&state);
    }

    pub fn play_tracks_json(
        mut self: Pin<&mut Self>,
        tracks_json: &QString,
        start_index: i32,
        shuffled: bool,
        container_id: &QString,
    ) {
        self.as_mut().set_playback_error(QString::default());
        let raw = tracks_json.to_string();
        let cid_str = container_id.to_string();
        let qt_thread = self.qt_thread();
        let ctrl = Arc::clone(shared_controller());
        shared_runtime().spawn(async move {
            wait_for_session_boot().await;
            let tracks: Vec<TrackItem> = match serde_json::from_str(&raw) {
                Ok(t) => t,
                Err(err) => {
                    let msg = format!("Invalid tracks list: {err}");
                    let _ = qt_thread
                        .queue(move |mut q| q.as_mut().set_playback_error(QString::from(&msg)));
                    return;
                }
            };
            let (sf, lang) = current_locale();
            ctrl.set_locale(&sf, &lang).await;
            let cid = (!cid_str.trim().is_empty()).then_some(cid_str);
            if let Err(err) = ctrl
                .play_tracks(tracks, start_index.max(0) as usize, shuffled, cid)
                .await
            {
                let _ = qt_thread
                    .queue(move |mut q| q.as_mut().set_playback_error(QString::from(&err)));
            }
        });
    }

    pub fn play_payload_json(mut self: Pin<&mut Self>, payload_json: &QString, shuffled: bool) {
        self.as_mut().set_playback_error(QString::default());
        let raw = payload_json.to_string();
        let qt_thread = self.qt_thread();
        let ctrl = Arc::clone(shared_controller());
        shared_runtime().spawn(async move {
            wait_for_session_boot().await;
            let (sf, lang) = current_locale();
            ctrl.set_locale(&sf, &lang).await;
            match resolve_tracks_from_payload_json(&raw, &sf, &lang).await {
                Ok((tracks, cid)) => {
                    if let Err(err) = ctrl.play_tracks(tracks, 0, shuffled, cid).await {
                        let _ = qt_thread
                            .queue(move |mut q| q.as_mut().set_playback_error(QString::from(&err)));
                    }
                }
                Err(err) => {
                    let _ = qt_thread
                        .queue(move |mut q| q.as_mut().set_playback_error(QString::from(&err)));
                }
            }
        });
    }

    pub fn play_next_json(self: Pin<&mut Self>, payload_json: &QString) {
        let raw = payload_json.to_string();
        let ctrl = Arc::clone(shared_controller());
        shared_runtime().spawn(async move {
            let (sf, lang) = current_locale();
            ctrl.set_locale(&sf, &lang).await;
            if let Ok((tracks, _)) = resolve_tracks_from_payload_json(&raw, &sf, &lang).await {
                ctrl.play_next_tracks(tracks, false).await;
            }
        });
    }

    pub fn play_later_json(self: Pin<&mut Self>, payload_json: &QString) {
        let raw = payload_json.to_string();
        let ctrl = Arc::clone(shared_controller());
        shared_runtime().spawn(async move {
            let (sf, lang) = current_locale();
            ctrl.set_locale(&sf, &lang).await;
            if let Ok((tracks, _)) = resolve_tracks_from_payload_json(&raw, &sf, &lang).await {
                ctrl.play_later_tracks(tracks).await;
            }
        });
    }

    pub fn create_station(mut self: Pin<&mut Self>, seed_id: &QString, seed_kind: &QString) {
        self.as_mut().set_playback_error(QString::default());
        let sid = seed_id.to_string();
        let skind = seed_kind.to_string();
        if sid.is_empty() {
            return;
        }
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        let ctrl = Arc::clone(shared_controller());
        shared_runtime().spawn(async move {
            wait_for_session_boot().await;
            let (sf, lang) = current_locale();
            ctrl.set_locale(&sf, &lang).await;
            let seeds = vec![(sid.clone(), skind.clone(), None)];
            match endpoints::create_continuous_station(&client, &lang, &seeds).await {
                Ok((station_id, mut tracks)) => {
                    if tracks.is_empty() {
                        if let Some(ref st_id) = station_id {
                            if let Ok(next_tracks) =
                                endpoints::fetch_station_next_tracks(&client, &lang, st_id).await
                            {
                                tracks = next_tracks;
                            }
                        }
                    }
                    if tracks.is_empty() {
                        let msg = format!("Create station returned no tracks for {skind}/{sid}");
                        log_error("playback", &msg);
                        let _ = qt_thread.queue(move |mut q| {
                            q.as_mut().set_playback_error(QString::from(&msg));
                        });
                    } else if let Err(err) = ctrl.play_tracks(tracks, 0, false, station_id).await {
                        log_error("playback", &err);
                        let _ = qt_thread.queue(move |mut q| {
                            q.as_mut().set_playback_error(QString::from(&err));
                        });
                    }
                }
                Err(e) => {
                    let msg = format!("Create station failed: {e}");
                    log_error("playback", &msg);
                    let _ = qt_thread.queue(move |mut q| {
                        q.as_mut().set_playback_error(QString::from(&msg));
                    });
                }
            }
        });
    }

    pub fn toggle_play(self: Pin<&mut Self>) {
        let ctrl = Arc::clone(shared_controller());
        shared_runtime().spawn(async move {
            let _ = ctrl.toggle_play().await;
        });
    }

    pub fn pause_playback(self: Pin<&mut Self>) {
        let ctrl = Arc::clone(shared_controller());
        shared_runtime().spawn(async move {
            let _ = ctrl.pause().await;
        });
    }

    pub fn next_track(self: Pin<&mut Self>) {
        let ctrl = Arc::clone(shared_controller());
        shared_runtime().spawn(async move {
            let _ = ctrl.next().await;
        });
    }

    pub fn previous_track(self: Pin<&mut Self>) {
        let ctrl = Arc::clone(shared_controller());
        shared_runtime().spawn(async move {
            let _ = ctrl.previous().await;
        });
    }

    pub fn seek_ms(self: Pin<&mut Self>, pos_ms: i64) {
        let ctrl = Arc::clone(shared_controller());
        let cast = Arc::clone(shared_cast_manager());
        let target = pos_ms.max(0) as u64;
        shared_runtime().spawn(async move {
            let _ = ctrl.seek_ms(target).await;
            cast.seek(target).await;
        });
    }

    pub fn seek_fraction(self: Pin<&mut Self>, fraction: f64) {
        let ctrl = Arc::clone(shared_controller());
        let cast = Arc::clone(shared_cast_manager());
        shared_runtime().spawn(async move {
            let local_dur = ctrl.snapshot().await.duration_ms;
            let dur = if local_dur > 0 {
                local_dur
            } else {
                cast.remote_duration_ms()
            };
            if dur > 0 {
                let target = ((dur as f64) * fraction.clamp(0.0, 1.0)).round() as u64;
                let _ = ctrl.seek_ms(target).await;
                cast.seek(target).await;
            }
        });
    }

    pub fn set_volume_level(self: Pin<&mut Self>, volume: f64) {
        let ctrl = Arc::clone(shared_controller());
        let cast = Arc::clone(shared_cast_manager());
        shared_runtime().spawn(async move {
            let _ = ctrl.set_volume(volume as f32).await;
            cast.set_volume(volume as f32).await;
        });
    }

    pub fn toggle_mute(self: Pin<&mut Self>) {
        let ctrl = Arc::clone(shared_controller());
        let cast = Arc::clone(shared_cast_manager());
        shared_runtime().spawn(async move {
            let _ = ctrl.toggle_mute().await;
            let snap = ctrl.snapshot().await;
            cast.set_muted(snap.is_muted).await;
        });
    }

    pub fn toggle_shuffle(self: Pin<&mut Self>) {
        let ctrl = Arc::clone(shared_controller());
        shared_runtime().spawn(async move {
            ctrl.toggle_shuffle().await;
        });
    }

    pub fn cycle_repeat(self: Pin<&mut Self>) {
        let ctrl = Arc::clone(shared_controller());
        shared_runtime().spawn(async move {
            ctrl.cycle_repeat().await;
        });
    }

    pub fn toggle_autoplay(self: Pin<&mut Self>) {
        let ctrl = Arc::clone(shared_controller());
        shared_runtime().spawn(async move {
            ctrl.toggle_autoplay().await;
        });
    }

    pub fn play_queue_index(self: Pin<&mut Self>, index: i32) {
        if index < 0 {
            return;
        }
        let ctrl = Arc::clone(shared_controller());
        shared_runtime().spawn(async move {
            let _ = ctrl.play_queue_index(index as usize).await;
        });
    }

    pub fn move_queue_item(self: Pin<&mut Self>, from_idx: i32, to_idx: i32) {
        if from_idx < 0 || to_idx < 0 {
            return;
        }
        let ctrl = Arc::clone(shared_controller());
        shared_runtime().spawn(async move {
            ctrl.move_queue_item(from_idx as usize, to_idx as usize)
                .await;
        });
    }

    pub fn remove_queue_item(self: Pin<&mut Self>, index: i32) {
        if index < 0 {
            return;
        }
        let ctrl = Arc::clone(shared_controller());
        shared_runtime().spawn(async move {
            ctrl.remove_queue_item(index as usize).await;
        });
    }

    pub fn clear_queue(self: Pin<&mut Self>) {
        let ctrl = Arc::clone(shared_controller());
        shared_runtime().spawn(async move {
            ctrl.clear_upcoming_queue().await;
        });
    }

    pub fn clear_history(self: Pin<&mut Self>) {
        let ctrl = Arc::clone(shared_controller());
        shared_runtime().spawn(async move {
            ctrl.clear_history().await;
        });
    }

    pub fn load_preview_mock(mut self: Pin<&mut Self>) {
        let sample_queue = serde_json::json!([
            {
                "id": "1506824657-1",
                "kind": "songs",
                "title": "Por Primera Vez",
                "artist_name": "Camilo",
                "album_name": "Por Primera Vez",
                "artwork_url": "https://is1-ssl.mzstatic.com/image/thumb/Music125/v4/a5/62/6a/a5626ad3-8eca-1db3-fdac-2922982d1a9e/886448400929.jpg/600x600bb.webp",
                "duration_ms": 182000
            },
            {
                "id": "1833799253-1",
                "kind": "songs",
                "title": "Santri Indonesia",
                "artist_name": "Prominent Band",
                "album_name": "Santri Indonesia - Single",
                "artwork_url": "https://is1-ssl.mzstatic.com/image/thumb/Music221/v4/08/a2/93/08a29363-0b92-f9e6-13d4-4de798183ea5/artwork.jpg/600x600bb.webp",
                "duration_ms": 214000
            },
            {
                "id": "6835545591-1",
                "kind": "songs",
                "title": "Sebeeny",
                "artist_name": "TUL8TE",
                "album_name": "Sebeeny - Single",
                "artwork_url": "https://is1-ssl.mzstatic.com/image/thumb/Music211/v4/27/8e/25/278e255b-a3a7-9a10-8a1f-ae8f5acfa8ef/cover.jpg/600x600bb.webp",
                "duration_ms": 195000
            }
        ]);
        self.as_mut().set_has_track(true);
        self.as_mut().set_is_playing(true);
        self.as_mut().set_is_preview(true);
        self.as_mut().set_audio_badge(QString::from("PREVIEW"));
        self.as_mut().set_track_id(QString::from("1506824657-1"));
        self.as_mut().set_track_kind(QString::from("songs"));
        self.as_mut()
            .set_track_title(QString::from("Por Primera Vez"));
        self.as_mut()
            .set_track_subtitle(QString::from("Camilo · Por Primera Vez"));
        self.as_mut().set_track_artist(QString::from("Camilo"));
        self.as_mut()
            .set_track_album(QString::from("Por Primera Vez"));
        self.as_mut().set_track_artwork_url(QString::from(
            "https://is1-ssl.mzstatic.com/image/thumb/Music125/v4/a5/62/6a/a5626ad3-8eca-1db3-fdac-2922982d1a9e/886448400929.jpg/600x600bb.webp",
        ));
        self.as_mut().set_position_ms(14000);
        self.as_mut().set_duration_ms(30000);
        self.as_mut().set_progress(14000.0 / 30000.0);
        self.as_mut().set_current_index(0);
        self.as_mut()
            .set_queue_json(QString::from(&sample_queue.to_string()));
        self.as_mut().set_history_json(QString::from("[]"));
    }

    pub fn import_wvd_path(mut self: Pin<&mut Self>, path: &QString) {
        let raw = path.to_string();
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            self.as_mut()
                .set_playback_error(QString::from("Enter a path to a .wvd device file"));
            return;
        }
        let src = std::path::Path::new(trimmed);
        let bytes = match std::fs::read(src) {
            Ok(b) => b,
            Err(err) => {
                self.as_mut()
                    .set_playback_error(QString::from(&format!("Unable to read .wvd: {err}")));
                return;
            }
        };
        let cdm = shared_hls_backend().cdm();
        match cdm.load_wvd_bytes(&bytes) {
            Ok(info) => {
                if let Some(cfg) = amuseic_playback::widevine_cdm::default_wvd_config_path() {
                    if let Some(parent) = cfg.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    let _ = std::fs::write(&cfg, &bytes);
                }
                self.as_mut().set_playback_error(QString::default());
                self.as_mut().set_drm_cdm_loaded(true);
                self.as_mut()
                    .set_drm_device_info(QString::from(&format_wvd_info(&info)));
            }
            Err(err) => {
                self.as_mut()
                    .set_playback_error(QString::from(&err.to_string()));
            }
        }
    }

    pub fn clear_wvd(mut self: Pin<&mut Self>) {
        shared_hls_backend().cdm().clear();
        if let Some(cfg) = amuseic_playback::widevine_cdm::default_wvd_config_path() {
            let _ = std::fs::remove_file(cfg);
        }
        self.as_mut().set_drm_cdm_loaded(false);
        self.as_mut().set_drm_device_info(QString::default());
    }

    pub fn set_track_favorited(mut self: Pin<&mut Self>, favorited: bool) {
        self.as_mut().set_track_is_favorited(favorited);
    }

    pub fn close_video(self: Pin<&mut Self>) {
        let ctrl = Arc::clone(shared_controller());
        shared_runtime().spawn(async move {
            ctrl.close_video().await;
        });
    }

    pub fn report_video_ended(self: Pin<&mut Self>) {
        let ctrl = Arc::clone(shared_controller());
        shared_runtime().spawn(async move {
            ctrl.report_video_ended().await;
        });
    }

    pub fn sync_video_progress(mut self: Pin<&mut Self>, position_ms: i64, duration_ms: i64) {
        let pos = position_ms.max(0) as u64;
        let dur = duration_ms.max(0) as u64;
        self.as_mut().set_position_ms(pos as i64);
        if dur > 0 {
            self.as_mut().set_duration_ms(dur as i64);
            self.as_mut()
                .set_progress((pos as f64 / dur as f64).clamp(0.0, 1.0));
        }
        let ctrl = Arc::clone(shared_controller());
        shared_runtime().spawn(async move {
            ctrl.sync_video_progress(pos, dur).await;
        });
    }

    pub fn sync_video_playing(self: Pin<&mut Self>, playing: bool) {
        let ctrl = Arc::clone(shared_controller());
        shared_runtime().spawn(async move {
            ctrl.sync_video_playing(playing).await;
        });
    }

    pub fn select_audio_quality(self: Pin<&mut Self>, quality: &QString) {
        let parsed = amuseic_playback::AudioQuality::from_str_key(&quality.to_string());
        if let Some(dir) = amuseic_playback::widevine_cdm::default_wvd_config_path()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        {
            let _ = std::fs::create_dir_all(&dir);
            let _ = std::fs::write(dir.join("audio_quality.txt"), parsed.as_str_key());
        }
        let ctrl = Arc::clone(shared_controller());
        shared_runtime().spawn(async move {
            ctrl.set_audio_quality(parsed).await;
        });
    }

    pub fn select_sing_backend(mut self: Pin<&mut Self>, backend: &QString) {
        let key = match backend.to_string().trim().to_ascii_lowercase().as_str() {
            #[cfg(target_os = "macos")]
            "ane" => "ane",
            "onnx_cpu" | "cpu" => "onnx_cpu",
            _ => "onnx_gpu",
        };
        if self.sing_backend().to_string() == key {
            return;
        }
        let mode = amuseic_playback::SingBackendMode::from_str_key(key);
        shared_hls_backend().set_sing_backend_mode(mode);
        self.as_mut().set_sing_backend(QString::from(key));

        let was_available = *self.sing_available();
        if was_available {
            shared_hls_backend().clear_sing_model();
            self.as_mut().set_sing_enabled(false);
            self.as_mut().set_sing_available(false);
            if self.audio_badge().to_string() == "Sing" {
                self.as_mut().set_audio_badge(QString::default());
            }
            self.enable_sing_on_the_fly();
        }
    }

    pub fn select_sing_model(mut self: Pin<&mut Self>, model: &QString) {
        let kind = amuseic_playback::SingModelKind::from_str_key(&model.to_string());
        let key = kind.as_str_key();
        if self.sing_model().to_string() == key {
            return;
        }
        shared_hls_backend().set_sing_model_kind(kind);
        self.as_mut().set_sing_model(QString::from(key));

        let was_available = *self.sing_available();
        if was_available {
            shared_hls_backend().clear_sing_model();
            self.as_mut().set_sing_enabled(false);
            self.as_mut().set_sing_available(false);
            if self.audio_badge().to_string() == "Sing" {
                self.as_mut().set_audio_badge(QString::default());
            }
            self.enable_sing_on_the_fly();
        }
    }

    pub fn enable_sing_on_the_fly(mut self: Pin<&mut Self>) {
        if *self.sing_downloading() {
            return;
        }
        let model_key = self.sing_model().to_string();
        let model_kind = amuseic_playback::SingModelKind::from_str_key(&model_key);
        shared_hls_backend().set_sing_model_kind(model_kind);

        let backend_key = self.sing_backend().to_string();
        let mode = amuseic_playback::SingBackendMode::from_str_key(&backend_key);
        shared_hls_backend().set_sing_backend_mode(mode);

        let ready_label = friendly_sing_ready_label(model_kind);
        let eng = shared_hls_backend().sing_engine();
        if eng.is_available() {
            self.as_mut().set_sing_available(true);
            self.as_mut().set_sing_status(QString::from(ready_label));
            return;
        }

        let cache_dir = sing_cache_dir();
        let (mlmodelc_name, onnx_name) = match model_kind {
            amuseic_playback::SingModelKind::UvrMdxNet => (
                SING_UVR_COREML_DIRNAME,
                SING_UVR_ONNX_FILENAME,
            ),
            amuseic_playback::SingModelKind::HtDemucs => (
                "htdemucs_fp16_v2.mlmodelc",
                "htdemucs_fp16_v2.onnx",
            ),
        };
        let mlmodelc_dir = cache_dir.join(mlmodelc_name);
        let onnx_path = cache_dir.join(onnx_name);
        let want_ane = mode == amuseic_playback::SingBackendMode::Ane;

        #[cfg(target_os = "macos")]
        if want_ane && mlmodelc_dir.is_dir() {
            if mlmodelc_dir.join(".e5_warmed").is_file()
                && eng.register_model_path(&mlmodelc_dir).is_ok()
            {
                self.as_mut().set_sing_available(true);
                self.as_mut().set_sing_status(QString::from(ready_label));
                return;
            }
            self.as_mut().set_sing_available(false);
            self.as_mut().set_sing_downloading(true);
            self.as_mut().set_sing_download_progress(0.95);
            self.as_mut()
                .set_sing_status(QString::from("Setting up for first use..."));
            let qt_thread = self.qt_thread();
            shared_runtime().spawn(async move {
                let res = prewarm_mlmodelc_subprocess(&mlmodelc_dir).await;
                let _ = qt_thread.queue(move |mut q| {
                    q.as_mut().set_sing_downloading(false);
                    match res {
                        Ok(()) => {
                            q.as_mut().set_sing_available(true);
                            q.as_mut().set_sing_download_progress(1.0);
                            q.as_mut().set_sing_status(QString::from(ready_label));
                        }
                        Err(err) => {
                            q.as_mut().set_sing_available(false);
                            q.as_mut().set_sing_download_progress(0.0);
                            q.as_mut()
                                .set_sing_status(QString::from(&format!("Setup failed: {err}")));
                        }
                    }
                });
            });
            return;
        }
        if !want_ane && onnx_path.is_file() && eng.register_model_path(&onnx_path).is_ok() {
            self.as_mut().set_sing_available(true);
            self.as_mut().set_sing_status(QString::from(ready_label));
            return;
        }

        self.as_mut().set_sing_downloading(true);
        self.as_mut().set_sing_download_progress(0.0);
        self.as_mut()
            .set_sing_status(QString::from("Downloading model..."));
        let qt_thread = self.qt_thread();

        shared_runtime().spawn(async move {
            let res = download_sing_model(&cache_dir, &qt_thread, model_kind, want_ane).await;
            let _ = qt_thread.queue(move |mut q| {
                q.as_mut().set_sing_downloading(false);
                match res {
                    Ok(_registered_path) => {
                        q.as_mut().set_sing_available(true);
                        q.as_mut().set_sing_download_progress(1.0);
                        q.as_mut().set_sing_status(QString::from(ready_label));
                    }
                    Err(err) => {
                        q.as_mut().set_sing_available(false);
                        q.as_mut().set_sing_download_progress(0.0);
                        q.as_mut()
                            .set_sing_status(QString::from(&format!("Download failed: {err}")));
                    }
                }
            });
        });
    }

    pub fn disable_sing_on_the_fly(mut self: Pin<&mut Self>, delete_cache: bool) {
        shared_hls_backend().clear_sing_model();
        spawn_cast_sing_refresh();
        self.as_mut().set_sing_enabled(false);
        self.as_mut().set_sing_available(false);
        if self.audio_badge().to_string() == "Sing" {
            self.as_mut().set_audio_badge(QString::default());
        }
        if delete_cache {
            let cache_dir = sing_cache_dir();
            let _ = std::fs::remove_dir_all(cache_dir.join("htdemucs_fp16_v2.mlmodelc"));
            let _ = std::fs::remove_file(cache_dir.join("htdemucs_fp16_v2.onnx"));
            let _ = std::fs::remove_dir_all(cache_dir.join(SING_UVR_COREML_DIRNAME));
            let _ = std::fs::remove_file(cache_dir.join(SING_UVR_ONNX_FILENAME));
            self.as_mut()
                .set_sing_status(QString::from("Off (data removed)"));
        } else {
            self.as_mut().set_sing_status(QString::from("Off"));
        }
    }

    pub fn toggle_sing_mode(mut self: Pin<&mut Self>) {
        let eng = Arc::clone(shared_hls_backend().sing_engine());
        if !eng.is_available() {
            return;
        }
        let next = !eng.is_enabled();
        if !next {
            self.as_mut().set_sing_enabled(false);
            self.as_mut()
                .set_sing_status(QString::from("Ready"));
            if self.audio_badge().to_string() == "Sing" {
                self.as_mut().set_audio_badge(QString::default());
            }
            shared_runtime().spawn(async move {
                let _ = tokio::task::spawn_blocking(move || {
                    shared_hls_backend().set_sing_enabled(false);
                })
                .await;
                spawn_cast_sing_refresh();
            });
            return;
        }

        self.as_mut()
            .set_sing_status(QString::from("Turning on..."));
        let qt_thread = self.qt_thread();
        shared_runtime().spawn(async move {
            let eng_bg = Arc::clone(&eng);
            let active = tokio::task::spawn_blocking(move || {
                shared_hls_backend().set_sing_enabled(true);
                if eng_bg.is_enabled() {
                    eng_bg.set_vocal_level(0.10);
                    true
                } else {
                    false
                }
            })
            .await
            .unwrap_or(false);

            if active {
                spawn_cast_sing_refresh();
            }
            let _ = qt_thread.queue(move |mut q| {
                q.as_mut().set_sing_enabled(active);
                if active {
                    q.as_mut().set_vocal_level(0.10);
                    q.as_mut().set_sing_status(QString::from("Active"));
                    if q.audio_badge().is_empty() {
                        q.as_mut().set_audio_badge(QString::from("Sing"));
                    }
                } else {
                    q.as_mut()
                        .set_sing_status(QString::from("Could not start Sing Mode"));
                }
            });
        });
    }

    pub fn adjust_vocal_level(mut self: Pin<&mut Self>, level: f64) {
        let clamped = level.clamp(0.10, 1.0);
        let eng = shared_hls_backend().sing_engine();
        eng.set_vocal_level(clamped as f32);
        self.as_mut().set_vocal_level(clamped);
    }

    pub fn update_integrations_config(self: Pin<&mut Self>, config_json: &QString) {
        let raw = config_json.to_string();
        let cfg: crate::integrations::IntegrationConfig =
            serde_json::from_str(&raw).unwrap_or_default();
        let wrapper_url = cfg.wrapper_url.clone();
        let qt_thread = self.qt_thread();
        shared_runtime().spawn_blocking(move || {
            let wrapper_status = match shared_hls_backend()
                .fairplay_cdm()
                .set_wrapper_url(Some(&wrapper_url))
            {
                Ok(()) if wrapper_url.trim().is_empty() => {
                    if shared_hls_backend().fairplay_cdm().is_loaded() {
                        "Using environment configuration".to_owned()
                    } else {
                        "Not configured".to_owned()
                    }
                }
                Ok(()) => "Configured".to_owned(),
                Err(err) => format!("Configuration error: {err}"),
            };
            let (d_st, l_st) = crate::integrations::shared_integrations().update_config(cfg);
            let _ = qt_thread.queue(move |mut qobj| {
                qobj.as_mut().set_discord_rpc_status(QString::from(&d_st));
                qobj.as_mut().set_lastfm_status(QString::from(&l_st));
                qobj.as_mut()
                    .set_wrapper_status(QString::from(&wrapper_status));
            });
        });
    }

    pub fn start_lastfm_auth(
        mut self: Pin<&mut Self>,
        api_key: &QString,
        api_secret: &QString,
    ) {
        let key = api_key.to_string();
        let secret = api_secret.to_string();
        self.as_mut()
            .set_lastfm_status(QString::from("Requesting Last.fm token..."));
        self.as_mut().set_lastfm_auth_url(QString::default());
        let qt_thread = self.qt_thread();
        shared_runtime().spawn(async move {
            match crate::integrations::shared_integrations()
                .start_lastfm_auth(&key, &secret)
                .await
            {
                Ok((tok, url)) => {
                    let _ = qt_thread.queue(move |mut qobj| {
                        qobj.as_mut()
                            .set_lastfm_pending_token(QString::from(&tok));
                        qobj.as_mut().set_lastfm_auth_url(QString::from(&url));
                        qobj.as_mut().set_lastfm_status(QString::from(
                            "Approve in browser, then click Complete Authorization",
                        ));
                    });
                }
                Err(e) => {
                    let _ = qt_thread.queue(move |mut qobj| {
                        qobj.as_mut()
                            .set_lastfm_status(QString::from(&format!("Auth error: {e}")));
                    });
                }
            }
        });
    }

    pub fn complete_lastfm_auth(
        mut self: Pin<&mut Self>,
        api_key: &QString,
        api_secret: &QString,
        token: &QString,
    ) {
        let key = api_key.to_string();
        let secret = api_secret.to_string();
        let tok = token.to_string();
        self.as_mut()
            .set_lastfm_status(QString::from("Completing Last.fm authorization..."));
        let qt_thread = self.qt_thread();
        shared_runtime().spawn(async move {
            match crate::integrations::shared_integrations()
                .complete_lastfm_auth(&key, &secret, &tok)
                .await
            {
                Ok((user, sk)) => {
                    let _ = qt_thread.queue(move |mut qobj| {
                        qobj.as_mut().set_lastfm_session_key(QString::from(&sk));
                        qobj.as_mut().set_lastfm_username(QString::from(&user));
                        qobj.as_mut().set_lastfm_pending_token(QString::default());
                        qobj.as_mut().set_lastfm_auth_url(QString::default());
                        qobj.as_mut().set_lastfm_status(QString::from(&format!(
                            "Connected as {user}"
                        )));
                    });
                }
                Err(e) => {
                    let _ = qt_thread.queue(move |mut qobj| {
                        qobj.as_mut()
                            .set_lastfm_status(QString::from(&format!("Auth error: {e}")));
                    });
                }
            }
        });
    }

    pub fn disconnect_lastfm(mut self: Pin<&mut Self>) {
        self.as_mut().set_lastfm_session_key(QString::default());
        self.as_mut().set_lastfm_username(QString::default());
        self.as_mut().set_lastfm_pending_token(QString::default());
        self.as_mut().set_lastfm_auth_url(QString::default());
        self.as_mut().set_lastfm_status(QString::from("Disconnected"));
    }

    pub fn set_playback_transitions(
        self: Pin<&mut Self>,
        gapless: bool,
        crossfade_mode: &QString,
        crossfade_seconds: i32,
    ) {
        let mode = amuseic_playback::CrossfadeMode::from_str_key(&crossfade_mode.to_string());
        let secs = crossfade_seconds.clamp(1, 12) as u64;
        let cfg = amuseic_playback::CrossfadeConfig {
            mode,
            manual_duration_ms: secs * 1000,
            gapless,
        };
        let ctrl = Arc::clone(shared_controller());
        shared_runtime().spawn(async move {
            ctrl.set_crossfade_config(cfg).await;
        });
    }

    pub fn set_listening_history(&self, enabled: bool) {
        shared_controller().set_listening_history_enabled(enabled);
    }

    pub fn set_dolby_passthrough(&self, enabled: bool) {
        shared_controller().set_dolby_passthrough(enabled);
    }

    pub fn refresh_offline_stats(mut self: Pin<&mut Self>) {
        let ctrl = shared_controller();
        let _ = ctrl.enforce_offline_lease();
        let json = serde_json::to_string(&ctrl.offline_storage_stats())
            .unwrap_or_else(|_| "{}".into());
        self.as_mut().set_offline_stats_json(QString::from(&json));
    }

    pub fn set_song_cache_settings(mut self: Pin<&mut Self>, enabled: bool, max_mb: i32) {
        let clamped_mb = max_mb.max(64) as u64;
        let ctrl = shared_controller();
        ctrl.set_song_cache_config(enabled, clamped_mb.saturating_mul(1024 * 1024));
        let json = serde_json::to_string(&ctrl.offline_storage_stats())
            .unwrap_or_else(|_| "{}".into());
        self.as_mut().set_offline_stats_json(QString::from(&json));
        let rev = *self.offline_revision() + 1;
        self.as_mut().set_offline_revision(rev);
    }

    pub fn clear_song_cache(mut self: Pin<&mut Self>) {
        let ctrl = shared_controller();
        ctrl.clear_song_cache();
        let json = serde_json::to_string(&ctrl.offline_storage_stats())
            .unwrap_or_else(|_| "{}".into());
        self.as_mut().set_offline_stats_json(QString::from(&json));
        self.as_mut()
            .set_offline_status_message(QString::from("Temporary song cache cleared"));
        let rev = *self.offline_revision() + 1;
        self.as_mut().set_offline_revision(rev);
    }

    pub fn download_track_json(mut self: Pin<&mut Self>, track_json: &QString) {
        let raw = track_json.to_string();
        let val: serde_json::Value = match serde_json::from_str(&raw) {
            Ok(v) => v,
            Err(e) => {
                self.as_mut().set_offline_status_message(QString::from(&format!(
                    "Invalid track data: {e}"
                )));
                return;
            }
        };
        let track = match parse_track_from_payload(&val) {
            Some(t) => t,
            None => {
                let id = val
                    .get("id")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_owned();
                if id.is_empty() {
                    self.as_mut()
                        .set_offline_status_message(QString::from("Track cannot be downloaded"));
                    return;
                }
                TrackItem {
                    id,
                    catalog_id: val
                        .get("catalog_id")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_owned(),
                    title: val
                        .get("title")
                        .and_then(|v| v.as_str())
                        .unwrap_or("Unknown Track")
                        .to_owned(),
                    artist_name: val
                        .get("artist_name")
                        .or_else(|| val.get("subtitle"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_owned(),
                    album_name: val
                        .get("album_name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_owned(),
                    artwork_url: val
                        .get("artwork_url")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_owned(),
                    duration_ms: val
                        .get("duration_ms")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0),
                    kind: val
                        .get("kind")
                        .and_then(|v| v.as_str())
                        .unwrap_or("songs")
                        .to_owned(),
                    artist_id: val
                        .get("artist_id")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_owned(),
                    album_id: val
                        .get("album_id")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_owned(),
                    ..Default::default()
                }
            }
        };

        let title = track.title.clone();
        self.as_mut().set_offline_status_message(QString::from(&format!(
            "Downloading \"{title}\"..."
        )));
        let qt_thread = self.qt_thread();
        let ctrl = Arc::clone(shared_controller());
        shared_runtime().spawn(async move {
            struct PollDoneGuard(Arc<std::sync::atomic::AtomicBool>);
            impl Drop for PollDoneGuard {
                fn drop(&mut self) {
                    self.0.store(true, std::sync::atomic::Ordering::Relaxed);
                }
            }
            let poll_done = Arc::new(std::sync::atomic::AtomicBool::new(false));
            let _poll_guard = PollDoneGuard(Arc::clone(&poll_done));
            let poll_done_bg = Arc::clone(&poll_done);
            let ctrl_poll = Arc::clone(&ctrl);
            let qt_poll = qt_thread.clone();
            tokio::spawn(async move {
                let mut prev = String::new();
                while !poll_done_bg.load(std::sync::atomic::Ordering::Relaxed) {
                    let json = serde_json::to_string(&ctrl_poll.offline_storage_stats())
                        .unwrap_or_else(|_| "{}".into());
                    if json != prev {
                        prev = json.clone();
                        let _ = qt_poll.queue(move |mut q| {
                            q.as_mut().set_offline_stats_json(QString::from(&json));
                        });
                    }
                    tokio::time::sleep(std::time::Duration::from_millis(200)).await;
                }
            });

            let res = ctrl.download_track_for_offline(track).await;
            poll_done.store(true, std::sync::atomic::Ordering::Relaxed);
            let stats_done = serde_json::to_string(&ctrl.offline_storage_stats())
                .unwrap_or_else(|_| "{}".into());
            let msg = match res {
                Ok(rec) => format!("Downloaded \"{}\"", rec.track.title),
                Err(err) => format!("Download failed: {err}"),
            };
            let _ = qt_thread.queue(move |mut q| {
                q.as_mut()
                    .set_offline_stats_json(QString::from(&stats_done));
                q.as_mut().set_offline_status_message(QString::from(&msg));
                let rev = *q.offline_revision() + 1;
                q.as_mut().set_offline_revision(rev);
            });
        });
    }

    pub fn remove_offline_download(mut self: Pin<&mut Self>, track_id: &QString) {
        let tid = track_id.to_string();
        let ctrl = shared_controller();
        let removed = ctrl.remove_offline_download(&tid);
        let json = serde_json::to_string(&ctrl.offline_storage_stats())
            .unwrap_or_else(|_| "{}".into());
        self.as_mut().set_offline_stats_json(QString::from(&json));
        if removed {
            self.as_mut()
                .set_offline_status_message(QString::from("Removed offline download"));
        }
        let rev = *self.offline_revision() + 1;
        self.as_mut().set_offline_revision(rev);
    }

    pub fn clear_all_offline_downloads(mut self: Pin<&mut Self>) {
        let ctrl = shared_controller();
        ctrl.clear_all_offline_downloads();
        let json = serde_json::to_string(&ctrl.offline_storage_stats())
            .unwrap_or_else(|_| "{}".into());
        self.as_mut().set_offline_stats_json(QString::from(&json));
        self.as_mut()
            .set_offline_status_message(QString::from("All offline downloads removed"));
        let rev = *self.offline_revision() + 1;
        self.as_mut().set_offline_revision(rev);
    }

    pub fn verify_offline_lease(self: Pin<&mut Self>) {
        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        let ctrl = Arc::clone(shared_controller());
        shared_runtime().spawn(async move {
            let msg = match client.developer_token(true).await {
                Ok(_) => {
                    ctrl.record_online_checkin();
                    "Online check-in verified (30-day offline lease renewed)".to_owned()
                }
                Err(_) => {
                    let purged = ctrl.enforce_offline_lease();
                    if purged > 0 {
                        format!(
                            "Offline: {purged} download(s) expired after 30 days without internet"
                        )
                    } else {
                        "Unable to reach internet to renew offline lease".to_owned()
                    }
                }
            };
            let json = serde_json::to_string(&ctrl.offline_storage_stats())
                .unwrap_or_else(|_| "{}".into());
            let _ = qt_thread.queue(move |mut q| {
                q.as_mut().set_offline_stats_json(QString::from(&json));
                q.as_mut().set_offline_status_message(QString::from(&msg));
                let rev = *q.offline_revision() + 1;
                q.as_mut().set_offline_revision(rev);
            });
        });
    }

    pub fn download_tracks_json(mut self: Pin<&mut Self>, tracks_json: &QString) {
        let raw = tracks_json.to_string();
        let tracks: Vec<TrackItem> = match serde_json::from_str(&raw) {
            Ok(list) => list,
            Err(e) => {
                self.as_mut().set_offline_status_message(QString::from(&format!(
                    "Invalid album track list: {e}"
                )));
                return;
            }
        };
        if tracks.is_empty() {
            return;
        }
        let qt_thread = self.qt_thread();
        let ctrl = Arc::clone(shared_controller());
        self.as_mut().set_offline_status_message(QString::from(&format!(
            "Downloading {} song(s)...",
            tracks.len()
        )));
        spawn_batch_track_downloads(qt_thread, ctrl, tracks);
    }

    pub fn download_container_json(mut self: Pin<&mut Self>, payload_json: &QString) {
        let raw = payload_json.to_string();
        let qt_thread = self.qt_thread();
        let ctrl = Arc::clone(shared_controller());
        let (sf, lang) = current_locale();
        self.as_mut()
            .set_offline_status_message(QString::from("Preparing album download..."));
        shared_runtime().spawn(async move {
            match resolve_tracks_from_payload_json(&raw, &sf, &lang).await {
                Ok((tracks, _)) if !tracks.is_empty() => {
                    spawn_batch_track_downloads(qt_thread, ctrl, tracks);
                }
                Ok(_) => {
                    let _ = qt_thread.queue(move |mut q| {
                        q.as_mut()
                            .set_offline_status_message(QString::from("No downloadable songs found"));
                    });
                }
                Err(err) => {
                    let _ = qt_thread.queue(move |mut q| {
                        q.as_mut().set_offline_status_message(QString::from(&format!(
                            "Download failed: {err}"
                        )));
                    });
                }
            }
        });
    }

    pub fn remove_album_offline_downloads(mut self: Pin<&mut Self>, album_key: &QString) {
        let key = album_key.to_string();
        let ctrl = shared_controller();
        let to_remove: Vec<String> = ctrl
            .list_downloaded_tracks()
            .into_iter()
            .filter(|t| offline_album_key(t) == key)
            .map(|t| if !t.catalog_id.is_empty() { t.catalog_id } else { t.id })
            .collect();
        let mut removed = 0usize;
        for tid in to_remove {
            if ctrl.remove_offline_download(&tid) {
                removed += 1;
            }
        }
        let json = serde_json::to_string(&ctrl.offline_storage_stats())
            .unwrap_or_else(|_| "{}".into());
        self.as_mut().set_offline_stats_json(QString::from(&json));
        if removed > 0 {
            self.as_mut().set_offline_status_message(QString::from(&format!(
                "Removed {removed} downloaded song(s)"
            )));
        }
        let rev = *self.offline_revision() + 1;
        self.as_mut().set_offline_revision(rev);
    }

    pub fn remove_tracks_offline_json(mut self: Pin<&mut Self>, track_ids_json: &QString) {
        let raw = track_ids_json.to_string();
        let ids: Vec<String> = serde_json::from_str(&raw).unwrap_or_default();
        let ctrl = shared_controller();
        let mut removed = 0usize;
        for tid in ids {
            if !tid.is_empty() && ctrl.remove_offline_download(&tid) {
                removed += 1;
            }
        }
        let json = serde_json::to_string(&ctrl.offline_storage_stats())
            .unwrap_or_else(|_| "{}".into());
        self.as_mut().set_offline_stats_json(QString::from(&json));
        if removed > 0 {
            self.as_mut().set_offline_status_message(QString::from(&format!(
                "Removed {removed} downloaded song(s)"
            )));
        }
        let rev = *self.offline_revision() + 1;
        self.as_mut().set_offline_revision(rev);
    }

    pub fn set_sound_check(&self, enabled: bool) {
        shared_controller().set_sound_check_enabled(enabled);
    }

    pub fn set_museic_eq(self: Pin<&mut Self>, config_json: &QString) {
        let raw = config_json.to_string();
        if let Ok(cfg) = serde_json::from_str::<amuseic_playback::MuseicEqConfig>(&raw) {
            shared_controller().set_eq_config(cfg);
        }
    }

    pub fn scan_cast_devices(mut self: Pin<&mut Self>) {
        self.as_mut().set_cast_scanning(true);
        self.as_mut().set_cast_error(QString::default());
        let qt_thread = self.qt_thread();
        let cast = Arc::clone(shared_cast_manager());
        shared_runtime().spawn(async move {
            let devices = cast.discover(2600).await;
            let json = serde_json::to_string(&devices).unwrap_or_else(|_| "[]".into());
            let _ = qt_thread.queue(move |mut qobj| {
                qobj.as_mut().set_cast_devices_json(QString::from(&json));
                qobj.as_mut().set_cast_scanning(false);
            });
        });
    }

    pub fn connect_cast_device(mut self: Pin<&mut Self>, device_id: &QString) {
        let id = device_id.to_string();
        self.as_mut().set_cast_connecting(true);
        self.as_mut().set_cast_error(QString::default());
        let qt_thread = self.qt_thread();
        let cast = Arc::clone(shared_cast_manager());
        let ctrl = Arc::clone(shared_controller());
        shared_runtime().spawn(async move {
            let snap = ctrl.snapshot().await;
            let (meta, direct_source, sing_on) = resolve_cast_inputs(&snap);
            let _ = cast
                .connect_by_id(&id, meta, direct_source, sing_on, snap.position_ms)
                .await;
            let st = cast.status().await;
            apply_cast_status_to_qt(&qt_thread, st);
        });
    }

    pub fn connect_cast_manual(
        mut self: Pin<&mut Self>,
        protocol: &QString,
        host: &QString,
        port: i32,
        name: &QString,
    ) {
        let proto_str = protocol.to_string();
        let host_str = host.to_string();
        let name_str = name.to_string();
        let Some(proto) = amuseic_playback::CastProtocol::from_str_key(&proto_str) else {
            self.as_mut()
                .set_cast_error(QString::from("Unsupported cast protocol"));
            return;
        };
        let port_u16 = u16::try_from(port).unwrap_or(0);
        self.as_mut().set_cast_connecting(true);
        self.as_mut().set_cast_error(QString::default());
        let qt_thread = self.qt_thread();
        let cast = Arc::clone(shared_cast_manager());
        let ctrl = Arc::clone(shared_controller());
        shared_runtime().spawn(async move {
            let snap = ctrl.snapshot().await;
            let (meta, direct_source, sing_on) = resolve_cast_inputs(&snap);
            let opt_name = if name_str.trim().is_empty() {
                None
            } else {
                Some(name_str)
            };
            let _ = cast
                .connect_manual(
                    proto,
                    host_str,
                    port_u16,
                    opt_name,
                    meta,
                    direct_source,
                    sing_on,
                    snap.position_ms,
                )
                .await;
            let devices = cast.devices().await;
            let devices_json = serde_json::to_string(&devices).unwrap_or_else(|_| "[]".into());
            let st = cast.status().await;
            let _ = qt_thread.queue(move |mut qobj| {
                qobj.as_mut()
                    .set_cast_devices_json(QString::from(&devices_json));
            });
            apply_cast_status_to_qt(&qt_thread, st);
        });
    }

    pub fn set_cast_tv_visuals(self: Pin<&mut Self>, enabled: bool) {
        let cast = Arc::clone(shared_cast_manager());
        cast.set_tv_visuals_enabled(enabled);
        if cast.is_active() {
            let qt_thread = self.qt_thread();
            let ctrl = Arc::clone(shared_controller());
            shared_runtime().spawn(async move {
                let snap = ctrl.snapshot().await;
                let (meta, direct_source, sing_on) = resolve_cast_inputs(&snap);
                cast.update_track(meta, direct_source, sing_on, snap.position_ms)
                    .await;
                let st = cast.status().await;
                apply_cast_status_to_qt(&qt_thread, st);
            });
        }
    }

    pub fn set_cast_tv_video_config(
        self: Pin<&mut Self>,
        width: i32,
        height: i32,
        fps: i32,
        bitrate_kbps: i32,
    ) {
        shared_cast_manager().set_tv_video_config(
            width.max(0) as u32,
            height.max(0) as u32,
            fps.max(0) as u32,
            bitrate_kbps.max(0) as u32,
        );
    }

    pub fn disconnect_cast(self: Pin<&mut Self>) {
        let qt_thread = self.qt_thread();
        let cast = Arc::clone(shared_cast_manager());
        let ctrl = Arc::clone(shared_controller());
        shared_runtime().spawn(async move {
            let resume_pos = if cast.is_active() {
                let snap = ctrl.snapshot().await;
                if snap.has_track {
                    Some(cast.sync_position_ms(snap.position_ms))
                } else {
                    None
                }
            } else {
                None
            };
            let st = cast.disconnect().await;
            if let Some(pos_ms) = resume_pos {
                let _ = ctrl.seek_ms(pos_ms).await;
            }
            apply_cast_status_to_qt(&qt_thread, st);
        });
    }
}

pub fn init_sing_model(path: &std::path::Path) {
    if let Err(err) = shared_hls_backend().register_sing_model_path(path) {
        eprintln!("[amuseic-sing] failed to register Sing model: {err}");
    }
}

const SING_ONNX_URL: &str = "https://github.com/ibratabian17/download-mirror/releases/download/htdemucs/htdemucs_fp16_v2.onnx";
#[cfg(target_os = "macos")]
const SING_COREML_ZIP_URL: &str = "https://github.com/ibratabian17/download-mirror/releases/download/htdemucs/htdemucs_fp16_v2.mlmodelc.zip";
const SING_UVR_ONNX_URL: &str = "https://github.com/ibratabian17/download-mirror/releases/download/uvr/UVR-MDX-NET-Voc_FT.onnx";
#[cfg(target_os = "macos")]
const SING_UVR_COREML_ZIP_URL: &str = "https://github.com/ibratabian17/download-mirror/releases/download/uvr/UVR-MDX-NET-Voc_FT.mlmodelc.zip";
const SING_UVR_ONNX_FILENAME: &str = "UVR-MDX-NET-Voc_FT.onnx";
const SING_UVR_COREML_DIRNAME: &str = "UVR-MDX-NET-Voc_FT.mlmodelc";

fn friendly_sing_ready_label(kind: amuseic_playback::SingModelKind) -> &'static str {
    match kind {
        amuseic_playback::SingModelKind::UvrMdxNet => "Ready (UVR)",
        amuseic_playback::SingModelKind::HtDemucs => "Ready (HTDemucs)",
    }
}

fn sing_cache_dir() -> std::path::PathBuf {
    #[cfg(target_os = "macos")]
    {
        let home = std::env::var_os("HOME")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        home.join("Library").join("Caches").join("amuseic")
    }
    #[cfg(target_os = "windows")]
    {
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            if !local.is_empty() {
                return std::path::PathBuf::from(local).join("amuseic");
            }
        }
        let home = std::env::var_os("USERPROFILE")
            .or_else(|| std::env::var_os("HOME"))
            .map(std::path::PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        home.join(".cache").join("amuseic")
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        if let Some(xdg) = std::env::var_os("XDG_CACHE_HOME") {
            if !xdg.is_empty() {
                return std::path::PathBuf::from(xdg).join("amuseic");
            }
        }
        let home = std::env::var_os("HOME")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        home.join(".cache").join("amuseic")
    }
}

#[cfg(target_os = "macos")]
async fn prewarm_mlmodelc_subprocess(mlmodelc_dir: &std::path::Path) -> Result<(), String> {
    let dir = mlmodelc_dir.to_path_buf();
    let exe = std::env::current_exe().map_err(|e| format!("current_exe: {e}"))?;
    let status = tokio::task::spawn_blocking(move || {
        std::process::Command::new(exe)
            .arg("--compile-sing-model")
            .arg(&dir)
            .status()
    })
    .await
    .map_err(|e| format!("spawn_blocking: {e}"))?
    .map_err(|e| format!("compile subprocess: {e}"))?;

    if !status.success() {
        return Err(format!("compile helper exited with {status}"));
    }
    let _ = std::fs::write(mlmodelc_dir.join(".e5_warmed"), b"1");
    shared_hls_backend()
        .register_sing_model_path(mlmodelc_dir)
        .map_err(|e| e.to_string())?;
    Ok(())
}

async fn download_sing_model(
    cache_dir: &std::path::Path,
    qt_thread: &cxx_qt::CxxQtThread<qobject::PlayerBridge>,
    model_kind: amuseic_playback::SingModelKind,
    want_ane: bool,
) -> Result<std::path::PathBuf, String> {
    std::fs::create_dir_all(cache_dir).map_err(|e| format!("create cache dir: {e}"))?;
    let http = reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(10))
        .read_timeout(std::time::Duration::from_secs(30))
        .user_agent("amuseic-app/0.1")
        .build()
        .map_err(|e| format!("http client: {e}"))?;

    #[cfg(target_os = "macos")]
    if want_ane {
        let (zip_url, mlmodelc_name) = match model_kind {
            amuseic_playback::SingModelKind::UvrMdxNet => {
                (SING_UVR_COREML_ZIP_URL, SING_UVR_COREML_DIRNAME)
            }
            amuseic_playback::SingModelKind::HtDemucs => {
                (SING_COREML_ZIP_URL, "htdemucs_fp16_v2.mlmodelc")
            }
        };
        let zip_part = cache_dir.join(format!("{mlmodelc_name}.zip.part"));
        let zip_dst = cache_dir.join(format!("{mlmodelc_name}.zip"));
        let mlmodelc_dir = cache_dir.join(mlmodelc_name);
        if let Ok(resp) = http.get(zip_url).send().await {
            if resp.status().is_success() {
                stream_response_to_file(resp, &zip_part, qt_thread).await?;
                std::fs::rename(&zip_part, &zip_dst).map_err(|e| format!("rename zip: {e}"))?;
                let _ = std::fs::remove_dir_all(&mlmodelc_dir);
                let cache_dir_owned = cache_dir.to_path_buf();
                let zip_dst_owned = zip_dst.clone();
                let ok = tokio::task::spawn_blocking(move || {
                    std::process::Command::new("/usr/bin/ditto")
                        .arg("-xk")
                        .arg(&zip_dst_owned)
                        .arg(&cache_dir_owned)
                        .status()
                        .map(|s| s.success())
                        .unwrap_or(false)
                })
                .await
                .unwrap_or(false);
                let _ = std::fs::remove_file(&zip_dst);
                if ok && mlmodelc_dir.is_dir() {
                    let _ = qt_thread.queue(|mut q| {
                        q.as_mut().set_sing_download_progress(0.95);
                        q.as_mut()
                            .set_sing_status(QString::from("Setting up for first use..."));
                    });
                    prewarm_mlmodelc_subprocess(&mlmodelc_dir).await?;
                    return Ok(mlmodelc_dir);
                }
            }
        }
    }

    let (onnx_url, onnx_name) = match model_kind {
        amuseic_playback::SingModelKind::UvrMdxNet => (SING_UVR_ONNX_URL, SING_UVR_ONNX_FILENAME),
        amuseic_playback::SingModelKind::HtDemucs => (SING_ONNX_URL, "htdemucs_fp16_v2.onnx"),
    };
    let onnx_part = cache_dir.join(format!("{onnx_name}.part"));
    let onnx_dst = cache_dir.join(onnx_name);
    let resp = http
        .get(onnx_url)
        .send()
        .await
        .map_err(|e| format!("request failed: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status()));
    }
    stream_response_to_file(resp, &onnx_part, qt_thread).await?;
    std::fs::rename(&onnx_part, &onnx_dst).map_err(|e| format!("rename onnx: {e}"))?;
    shared_hls_backend()
        .register_sing_model_path(&onnx_dst)
        .map_err(|e| e.to_string())?;
    Ok(onnx_dst)
}

async fn stream_response_to_file(
    mut resp: reqwest::Response,
    part_path: &std::path::Path,
    qt_thread: &cxx_qt::CxxQtThread<qobject::PlayerBridge>,
) -> Result<(), String> {
    use std::io::Write;
    let total = resp.content_length().unwrap_or(0);
    let mut file = std::fs::File::create(part_path).map_err(|e| format!("create file: {e}"))?;
    let mut downloaded: u64 = 0;
    let mut last_pct: i32 = -1;
    while let Some(chunk) = resp.chunk().await.map_err(|e| format!("read chunk: {e}"))? {
        file.write_all(&chunk)
            .map_err(|e| format!("write file: {e}"))?;
        downloaded += chunk.len() as u64;
        if total > 0 {
            let pct = ((downloaded * 100) / total).min(100) as i32;
            if pct != last_pct {
                last_pct = pct;
                let frac = (downloaded as f64) / (total as f64);
                let _ = qt_thread.queue(move |mut q| {
                    q.as_mut().set_sing_download_progress(frac);
                    q.as_mut()
                        .set_sing_status(QString::from(&format!("Downloading {pct}%...")));
                });
            }
        }
    }
    file.flush().map_err(|e| format!("flush file: {e}"))?;
    Ok(())
}


use amuseic_lyrics::{
    LyricDisplayTracker, LyricsSyncEngine, LyricsTiming, ParseOptions, ParsedLyrics, parse_lyrics,
    parse_lyrics_with_options, romanize::apply_offline_romanization,
};

const SAMPLE_MOCK_TTML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<tt xmlns="http://www.w3.org/ns/ttml"
    xmlns:itunes="http://music.apple.com/lyric-ttml-internal"
    xmlns:ttm="http://www.w3.org/ns/ttml#metadata"
    itunes:timing="Word"
    xml:lang="es">
  <head>
    <metadata>
      <ttm:agent type="person" xml:id="v1"/>
      <ttm:agent type="person" xml:id="v2"/>
      <iTunesMetadata>
        <songwriters>
          <songwriter>Camilo Echeverry</songwriter>
          <songwriter>Evaluna Montaner</songwriter>
        </songwriters>
        <translations>
          <translation type="subtitle" xml:lang="en">
            <text for="L1">I feel like I knew you already <span ttm:role="x-bg">(oh yeah)</span></text>
            <text for="L2">From the very first time I saw you</text>
            <text for="L3">Counting every beat tonight</text>
          </translation>
        </translations>
        <transliterations>
          <transliteration xml:lang="en-Latn">
            <text for="L1">Sien-to que ya te co-no-cí-a</text>
            <text for="L2">Des-de la pri-me-ra vez</text>
          </transliteration>
        </transliterations>
      </iTunesMetadata>
    </metadata>
  </head>
  <body dur="0:30.000">
    <div begin="0:02.000" end="0:28.000" itunes:songPart="Chorus">
      <p begin="0:02.000" end="0:08.500" itunes:key="L1" ttm:agent="v1">
        <span begin="0:02.000" end="0:03.200">Siento</span> <span begin="0:03.200" end="0:04.200">que</span> <span begin="0:04.200" end="0:05.000">ya</span> <span begin="0:05.000" end="0:07.200">te conocía</span>
        <span ttm:role="x-bg" begin="0:07.200" end="0:08.500"><span begin="0:07.200" end="0:07.800">(oh</span> <span begin="0:07.800" end="0:08.500">yeah)</span></span>
      </p>
      <p begin="0:10.000" end="0:17.500" itunes:key="L2" ttm:agent="v2">
        <span begin="0:10.000" end="0:12.000">Desde</span> <span begin="0:12.000" end="0:13.500">la</span> <span begin="0:13.500" end="0:15.500">prime</span><span begin="0:15.500" end="0:16.500">ra</span> <span begin="0:16.500" end="0:17.500">vez</span>
      </p>
      <p begin="0:18.500" end="0:26.000" itunes:key="L3" ttm:agent="v1">
        <span begin="0:18.500" end="0:21.000">Contando</span> <span begin="0:21.000" end="0:23.500">cada</span> <span begin="0:23.500" end="0:26.000">latido hoy</span>
      </p>
    </div>
  </body>
</tt>"#;

pub struct LyricsBridgeRust {
    loading: bool,
    has_lyrics: bool,
    is_synced: bool,
    is_word_synced: bool,
    song_id: QString,
    language: QString,
    timing_mode: QString,
    has_translations: bool,
    has_transliterations: bool,
    show_translation: bool,
    show_transliteration: bool,
    translation_loading: bool,
    transliteration_loading: bool,
    offline_romanization_enabled: bool,
    lines_json: QString,
    agents_json: QString,
    songwriters_json: QString,
    lyrics_source: QString,
    lyrics_source_url: QString,
    lyrics_curator: QString,
    lyrics_curator_url: QString,
    active_provider: QString,
    external_lyrics_enabled: bool,
    prefer_external_lyrics: bool,
    preferred_provider: QString,
    custom_kpoe_url: QString,
    error_message: QString,
    active_line_index: i32,
    active_word_index: i32,
    active_word_progress: f64,
    active_bg_word_index: i32,
    snippet_loading: bool,
    snippet_json: QString,
    snippet_error: QString,
    engine: Option<LyricsSyncEngine>,
    tracker: LyricDisplayTracker,
    active_req_id: u64,
    trans_req_id: u64,
    rom_req_id: u64,
    snippet_req_id: u64,
    loaded_song_id: String,
    drawer_open: bool,
    lyrics_config: crate::external_lyrics::LyricsConfig,
}

impl Default for LyricsBridgeRust {
    fn default() -> Self {
        Self {
            loading: false,
            has_lyrics: false,
            is_synced: false,
            is_word_synced: false,
            song_id: QString::default(),
            language: QString::default(),
            timing_mode: QString::from("None"),
            has_translations: false,
            has_transliterations: false,
            show_translation: false,
            show_transliteration: false,
            translation_loading: false,
            transliteration_loading: false,
            offline_romanization_enabled: false,
            lines_json: QString::from("[]"),
            agents_json: QString::from("{}"),
            songwriters_json: QString::from("[]"),
            lyrics_source: QString::default(),
            lyrics_source_url: QString::default(),
            lyrics_curator: QString::default(),
            lyrics_curator_url: QString::default(),
            active_provider: QString::default(),
            external_lyrics_enabled: true,
            prefer_external_lyrics: false,
            preferred_provider: QString::from("auto"),
            custom_kpoe_url: QString::default(),
            error_message: QString::default(),
            active_line_index: -1,
            active_word_index: -1,
            active_word_progress: 0.0,
            active_bg_word_index: -1,
            snippet_loading: false,
            snippet_json: QString::from("{}"),
            snippet_error: QString::default(),
            engine: None,
            tracker: LyricDisplayTracker::default(),
            active_req_id: 0,
            trans_req_id: 0,
            rom_req_id: 0,
            snippet_req_id: 0,
            loaded_song_id: String::new(),
            drawer_open: false,
            lyrics_config: crate::external_lyrics::LyricsConfig::default(),
        }
    }
}

fn now_epoch_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

fn spawn_lyric_telemetry(
    lyric_id: String,
    language: String,
    display_type: String,
    display_translation: bool,
    display_transliteration: bool,
    duration_ms: u64,
) {
    let ctrl = Arc::clone(shared_controller());
    shared_runtime().spawn(async move {
        ctrl.send_lyric_display(
            &lyric_id,
            &language,
            &display_type,
            display_translation,
            display_transliteration,
            duration_ms,
        )
        .await;
    });
}

struct PreparedLyricsPayload {
    song_id: String,
    provider: String,
    parsed: ParsedLyrics,
    lines_json: String,
    agents_json: String,
    writers_json: String,
}

fn prepare_lyrics_payload(
    song_id: String,
    provider: String,
    parsed: ParsedLyrics,
) -> PreparedLyricsPayload {
    let lines_json = serde_json::to_string(&parsed.lines).unwrap_or_else(|_| "[]".into());
    let agents_map: std::collections::HashMap<&str, serde_json::Value> = parsed
        .agent_types
        .iter()
        .map(|(k, v)| (k.as_str(), serde_json::json!({ "type": v })))
        .collect();
    let agents_json = serde_json::to_string(&agents_map).unwrap_or_else(|_| "{}".into());
    let writers_json = serde_json::to_string(&parsed.songwriters).unwrap_or_else(|_| "[]".into());
    PreparedLyricsPayload {
        song_id,
        provider,
        parsed,
        lines_json,
        agents_json,
        writers_json,
    }
}

fn apply_parsed_lyrics(
    qobj: Pin<&mut qobject::LyricsBridge>,
    song_id: &str,
    provider: &str,
    parsed: ParsedLyrics,
) {
    let prep = prepare_lyrics_payload(song_id.to_owned(), provider.to_owned(), parsed);
    apply_prepared_lyrics(qobj, prep);
}

fn apply_prepared_lyrics(
    mut qobj: Pin<&mut qobject::LyricsBridge>,
    prep: PreparedLyricsPayload,
) {
    let song_id = prep.song_id;
    let provider = prep.provider;
    let parsed = prep.parsed;
    let lines_json = prep.lines_json;
    let agents_json = prep.agents_json;
    let writers_json = prep.writers_json;
    let engine = LyricsSyncEngine::new(parsed.clone());
    let synced = engine.is_synced();
    let word_synced = parsed.timing == LyricsTiming::Word;
    let has_lines = !parsed.lines.is_empty();

    qobj.as_mut().set_loading(false);
    qobj.as_mut().set_has_lyrics(has_lines);
    qobj.as_mut().set_is_synced(synced);
    qobj.as_mut().set_is_word_synced(word_synced);
    qobj.as_mut().set_song_id(QString::from(&song_id));
    qobj.as_mut().set_language(QString::from(&parsed.lang));
    qobj.as_mut()
        .set_timing_mode(QString::from(parsed.timing.as_display_type()));
    qobj.as_mut().set_has_translations(parsed.has_translations);
    qobj.as_mut()
        .set_has_transliterations(parsed.has_transliterations);
    qobj.as_mut().set_lines_json(QString::from(&lines_json));
    qobj.as_mut().set_agents_json(QString::from(&agents_json));
    qobj.as_mut()
        .set_songwriters_json(QString::from(&writers_json));
    qobj.as_mut()
        .set_lyrics_source(QString::from(parsed.source_name.as_deref().unwrap_or("")));
    qobj.as_mut()
        .set_lyrics_source_url(QString::from(parsed.source_url.as_deref().unwrap_or("")));
    qobj.as_mut()
        .set_lyrics_curator(QString::from(parsed.curator_name.as_deref().unwrap_or("")));
    qobj.as_mut()
        .set_lyrics_curator_url(QString::from(parsed.curator_url.as_deref().unwrap_or("")));
    qobj.as_mut().set_active_provider(QString::from(&provider));
    qobj.as_mut().set_error_message(QString::default());
    qobj.as_mut().set_active_line_index(-1);
    qobj.as_mut().set_active_word_index(-1);
    qobj.as_mut().set_active_word_progress(0.0);
    qobj.as_mut().set_active_bg_word_index(-1);

    let drawer_open = qobj.as_ref().drawer_open;
    let show_tr = qobj.as_ref().show_translation;
    let show_tl = qobj.as_ref().show_transliteration;
    let mut rust = qobj.as_mut().rust_mut();
    rust.loaded_song_id = song_id.clone();
    rust.engine = Some(engine);
    if drawer_open && has_lines {
        let ev = rust
            .tracker
            .start(&song_id, &parsed, show_tr, show_tl, now_epoch_ms());
        spawn_lyric_telemetry(
            ev.lyric_id,
            ev.language,
            ev.display_type,
            ev.display_translation,
            ev.display_transliteration,
            ev.duration_ms,
        );
    }
}

impl qobject::LyricsBridge {
    pub fn load_for_track(self: Pin<&mut Self>, song_id: &QString) {
        self.start_lyrics_load(song_id.to_string(), None);
    }

    pub fn reload_with_provider(self: Pin<&mut Self>, provider: &QString) {
        let sid = self.song_id.to_string();
        if sid.trim().is_empty() {
            return;
        }
        let prov = provider.to_string().trim().to_owned();
        let override_prov = if prov.is_empty() { None } else { Some(prov) };
        self.start_lyrics_load(sid, override_prov);
    }

    fn start_lyrics_load(
        mut self: Pin<&mut Self>,
        raw_song_id: String,
        provider_override: Option<String>,
    ) {
        let sid = raw_song_id.trim().to_owned();
        if sid.is_empty() || sid.starts_with("ra.") {
            if let Some(stop_ev) = self.as_mut().rust_mut().tracker.stop(now_epoch_ms()) {
                spawn_lyric_telemetry(
                    stop_ev.lyric_id,
                    stop_ev.language,
                    stop_ev.display_type,
                    stop_ev.display_translation,
                    stop_ev.display_transliteration,
                    stop_ev.duration_ms,
                );
            }
            let next_req = self.active_req_id.wrapping_add(1);
            let mut rust = self.as_mut().rust_mut();
            rust.active_req_id = next_req;
            rust.loaded_song_id.clear();
            rust.engine = None;
            self.as_mut().set_loading(false);
            self.as_mut().set_has_lyrics(false);
            self.as_mut().set_is_synced(false);
            self.as_mut().set_is_word_synced(false);
            self.as_mut().set_song_id(QString::default());
            self.as_mut().set_lines_json(QString::from("[]"));
            self.as_mut().set_agents_json(QString::from("{}"));
            self.as_mut().set_songwriters_json(QString::from("[]"));
            self.as_mut().set_lyrics_source(QString::default());
            self.as_mut().set_lyrics_source_url(QString::default());
            self.as_mut().set_lyrics_curator(QString::default());
            self.as_mut().set_lyrics_curator_url(QString::default());
            self.as_mut().set_active_provider(QString::default());
            self.as_mut().set_active_line_index(-1);
            return;
        }
        if provider_override.is_none() && sid == self.loaded_song_id && self.has_lyrics {
            return;
        }

        if let Some(stop_ev) = self.as_mut().rust_mut().tracker.stop(now_epoch_ms()) {
            spawn_lyric_telemetry(
                stop_ev.lyric_id,
                stop_ev.language,
                stop_ev.display_type,
                stop_ev.display_translation,
                stop_ev.display_transliteration,
                stop_ev.duration_ms,
            );
        }

        let external_enabled = self.external_lyrics_enabled;
        let prefer_external = self.prefer_external_lyrics;
        let preferred_provider = self
            .preferred_provider
            .to_string()
            .trim()
            .to_ascii_lowercase();
        let custom_kpoe_url = self.custom_kpoe_url.to_string();
        let mut lyrics_cfg = self.lyrics_config.clone();
        if lyrics_cfg.custom_kpoe_url.trim().is_empty() && !custom_kpoe_url.trim().is_empty() {
            lyrics_cfg.custom_kpoe_url = custom_kpoe_url.clone();
        }
        let offline_rom = self.offline_romanization_enabled;
        let force_reload = provider_override.is_some();
        let source_mode = provider_override
            .map(|p| p.to_ascii_lowercase())
            .unwrap_or_else(|| {
                if preferred_provider.is_empty() {
                    "auto".to_owned()
                } else {
                    preferred_provider
                }
            });

        let req_id = self.active_req_id.wrapping_add(1);
        {
            let mut rust = self.as_mut().rust_mut();
            rust.active_req_id = req_id;
            rust.loaded_song_id = sid.clone();
            rust.engine = None;
        }
        self.as_mut().set_loading(true);
        self.as_mut().set_translation_loading(false);
        self.as_mut().set_transliteration_loading(false);
        self.as_mut().set_has_lyrics(false);
        self.as_mut().set_is_synced(false);
        self.as_mut().set_is_word_synced(false);
        self.as_mut().set_has_translations(false);
        self.as_mut().set_has_transliterations(false);
        self.as_mut().set_song_id(QString::from(&sid));
        self.as_mut().set_lines_json(QString::from("[]"));
        self.as_mut().set_songwriters_json(QString::from("[]"));
        self.as_mut().set_lyrics_source(QString::default());
        self.as_mut().set_lyrics_source_url(QString::default());
        self.as_mut().set_lyrics_curator(QString::default());
        self.as_mut().set_lyrics_curator_url(QString::default());
        self.as_mut().set_active_provider(QString::default());
        self.as_mut().set_error_message(QString::default());
        self.as_mut().set_active_line_index(-1);
        self.as_mut().set_active_word_index(-1);
        self.as_mut().set_active_word_progress(0.0);
        self.as_mut().set_active_bg_word_index(-1);

        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());
        let ctrl = Arc::clone(shared_controller());

        shared_runtime().spawn(async move {
            let cfg_sig = format!(
                "{}|{}|{}|{}",
                lyrics_cfg.lyrics_provider_order,
                lyrics_cfg.lyrics_source_order,
                lyrics_cfg.custom_kpoe_url,
                lyrics_cfg.prefer_unison_video
            );
            let cache_ttl = lyrics_cfg.cache_ttl_secs();
            let session_key = format!(
                "{sid}|{source_mode}|{prefer_external}|{external_enabled}|{offline_rom}|{cfg_sig}"
            );
            let ext_disk_key = format!("{sid}|{source_mode}|{offline_rom}|{cfg_sig}");

            enum LyricsOutcome {
                Found {
                    song_id: String,
                    provider: String,
                    parsed: ParsedLyrics,
                },
                NotFound,
                Error(String),
            }

            let mut outcome_opt: Option<LyricsOutcome> = None;

            if !force_reload {
                if let Some(cached) =
                    crate::external_lyrics::get_cached_session_lyrics(&session_key)
                {
                    outcome_opt = Some(LyricsOutcome::Found {
                        song_id: cached.song_id,
                        provider: cached.provider,
                        parsed: cached.parsed,
                    });
                } else if source_mode != "apple" && source_mode != "auto" && external_enabled {
                    let disk_key = ext_disk_key.clone();
                    if let Ok(Some(cached)) = tokio::task::spawn_blocking(move || {
                        crate::external_lyrics::get_cached_external_disk(&disk_key, cache_ttl)
                    })
                    .await
                    {
                        let entry = crate::external_lyrics::CachedLyricsEntry {
                            song_id: cached.song_id.clone(),
                            provider: cached.provider.clone(),
                            parsed: cached.parsed.clone(),
                        };
                        crate::external_lyrics::put_cached_session_lyrics(
                            session_key.clone(),
                            entry,
                        );
                        outcome_opt = Some(LyricsOutcome::Found {
                            song_id: cached.song_id,
                            provider: cached.provider,
                            parsed: cached.parsed,
                        });
                    }
                }
            }

            let outcome = if let Some(cached_outcome) = outcome_opt {
                cached_outcome
            } else {
                wait_for_session_boot().await;
                let (sf, lang) = current_locale();
                let opts = ParseOptions {
                    offline_romanization: offline_rom,
                };

                let snap = ctrl.snapshot().await;
                let query = if snap.track_id == sid
                    && (!snap.track_title.is_empty() || !snap.track_artist.is_empty())
                {
                    Some(crate::external_lyrics::TrackLyricsQuery {
                        title: snap.track_title,
                        artist: snap.track_artist,
                        album: snap.track_album,
                        duration_secs: (snap.duration_ms as f64) / 1000.0,
                        is_video: snap.is_video,
                        isrc: None,
                    })
                } else {
                    None
                };



                let ensure_external_songwriters =
                    |parsed: &mut ParsedLyrics, fallback_writers: &[String]| {
                        if parsed.songwriters.is_empty() && !fallback_writers.is_empty() {
                            parsed.songwriters = fallback_writers.to_vec();
                        }
                    };

                let res = if source_mode == "apple" {
                    match endpoints::fetch_song_lyrics(&client, &sf, &lang, &sid).await {
                        Ok(payload) => match parse_lyrics_with_options(&payload.ttml, &opts) {
                            Ok(parsed) => LyricsOutcome::Found {
                                song_id: payload.song_id,
                                provider: "apple".to_owned(),
                                parsed,
                            },
                            Err(err) => LyricsOutcome::Error(err.to_string()),
                        },
                        Err(err) => {
                            let is_not_found = matches!(
                                err,
                                amuseic_api::client::ApiError::BadStatus { status: 404, .. }
                                    | amuseic_api::client::ApiError::EmptyBody(_)
                            );
                            if is_not_found {
                                tracing::debug!(target: "amuseic", scope = "lyrics", "No lyrics available: {err}");
                                LyricsOutcome::NotFound
                            } else {
                                LyricsOutcome::Error(err.to_string())
                            }
                        }
                    }
                } else if source_mode != "auto" {
                    if let Some(ref q) = query {
                        if let Some((prov, mut ext_parsed)) =
                            crate::external_lyrics::fetch_external_specific(
                                &source_mode,
                                q,
                                &lyrics_cfg,
                                force_reload,
                                &opts,
                            )
                            .await
                        {
                            if ext_parsed.songwriters.is_empty() {
                                if let Ok(writers) =
                                    endpoints::fetch_song_songwriters(&client, &sf, &lang, &sid)
                                        .await
                                {
                                    ext_parsed.songwriters = writers;
                                }
                            }
                            LyricsOutcome::Found {
                                song_id: sid.clone(),
                                provider: prov,
                                parsed: ext_parsed,
                            }
                        } else {
                            LyricsOutcome::NotFound
                        }
                    } else {
                        LyricsOutcome::NotFound
                    }
                } else {
                    let apple_res = endpoints::fetch_song_lyrics(&client, &sf, &lang, &sid).await;
                    match apple_res {
                        Ok(payload) => match parse_lyrics_with_options(&payload.ttml, &opts) {
                            Ok(apple_parsed) => {
                                if external_enabled
                                    && prefer_external
                                    && apple_parsed.timing != LyricsTiming::Word
                                {
                                    let disk_ext = if !force_reload {
                                        let dk = ext_disk_key.clone();
                                        tokio::task::spawn_blocking(move || {
                                            crate::external_lyrics::get_cached_external_disk(&dk, cache_ttl)
                                                .map(|c| (c.provider, c.parsed))
                                        })
                                        .await
                                        .ok()
                                        .flatten()
                                    } else {
                                        None
                                    };
                                    let fetched_ext = if disk_ext.is_some() {
                                        disk_ext
                                    } else if let Some(ref q) = query {
                                        crate::external_lyrics::fetch_external_best(
                                            q,
                                            &lyrics_cfg,
                                            force_reload,
                                            &opts,
                                        )
                                        .await
                                    } else {
                                        None
                                    };
                                    if let Some((prov, mut ext_parsed)) = fetched_ext {
                                        let ext_score =
                                            amuseic_lyrics::external::score_lyrics(&ext_parsed);
                                        let apple_score =
                                            amuseic_lyrics::external::score_lyrics(&apple_parsed);
                                        let use_ext = ext_parsed.timing == LyricsTiming::Word
                                            || (ext_parsed.timing == apple_parsed.timing
                                                && ext_score > apple_score);
                                        if use_ext {
                                            ensure_external_songwriters(
                                                &mut ext_parsed,
                                                &apple_parsed.songwriters,
                                            );
                                            if ext_parsed.songwriters.is_empty() {
                                                if let Ok(writers) =
                                                    endpoints::fetch_song_songwriters(
                                                        &client, &sf, &lang, &sid,
                                                    )
                                                    .await
                                                {
                                                    ext_parsed.songwriters = writers;
                                                }
                                            }
                                            LyricsOutcome::Found {
                                                song_id: payload.song_id,
                                                provider: prov,
                                                parsed: ext_parsed,
                                            }
                                        } else {
                                            LyricsOutcome::Found {
                                                song_id: payload.song_id,
                                                provider: "apple".to_owned(),
                                                parsed: apple_parsed,
                                            }
                                        }
                                    } else {
                                        LyricsOutcome::Found {
                                            song_id: payload.song_id,
                                            provider: "apple".to_owned(),
                                            parsed: apple_parsed,
                                        }
                                    }
                                } else {
                                    LyricsOutcome::Found {
                                        song_id: payload.song_id,
                                        provider: "apple".to_owned(),
                                        parsed: apple_parsed,
                                    }
                                }
                            }
                            Err(err) => LyricsOutcome::Error(err.to_string()),
                        },
                        Err(err) => {
                            let is_not_found = matches!(
                                err,
                                amuseic_api::client::ApiError::BadStatus { status: 404, .. }
                                    | amuseic_api::client::ApiError::EmptyBody(_)
                            );
                            let mut ext_outcome = None;
                            if external_enabled {
                                let disk_ext = if !force_reload {
                                    let dk = ext_disk_key.clone();
                                    tokio::task::spawn_blocking(move || {
                                        crate::external_lyrics::get_cached_external_disk(&dk, cache_ttl)
                                            .map(|c| (c.provider, c.parsed))
                                    })
                                    .await
                                    .ok()
                                    .flatten()
                                } else {
                                    None
                                };
                                let fetched_ext = if disk_ext.is_some() {
                                    disk_ext
                                } else if let Some(ref q) = query {
                                    crate::external_lyrics::fetch_external_best(
                                        q,
                                        &lyrics_cfg,
                                        force_reload,
                                        &opts,
                                    )
                                    .await
                                } else {
                                    None
                                };
                                if let Some((prov, mut ext_parsed)) = fetched_ext {
                                    if ext_parsed.songwriters.is_empty() {
                                        if let Ok(writers) = endpoints::fetch_song_songwriters(
                                            &client, &sf, &lang, &sid,
                                        )
                                        .await
                                        {
                                            ext_parsed.songwriters = writers;
                                        }
                                    }
                                    ext_outcome = Some(LyricsOutcome::Found {
                                        song_id: sid.clone(),
                                        provider: prov,
                                        parsed: ext_parsed,
                                    });
                                }
                            }
                            if let Some(found) = ext_outcome {
                                found
                            } else if is_not_found {
                                tracing::debug!(target: "amuseic", scope = "lyrics", "No lyrics available: {err}");
                                LyricsOutcome::NotFound
                            } else {
                                LyricsOutcome::Error(err.to_string())
                            }
                        }
                    }
                };

                let res = match res {
                    LyricsOutcome::Found {
                        song_id,
                        provider,
                        parsed,
                    } => {
                        let offline_mgr = Arc::clone(shared_controller().offline_storage());
                        if offline_mgr.is_track_downloaded(&sid, &song_id) {
                            if let Ok(parsed_json) = serde_json::to_string(&parsed) {
                                let tid_c = sid.clone();
                                let cid_c = song_id.clone();
                                let prov_c = provider.clone();
                                tokio::task::spawn_blocking(move || {
                                    let _ = offline_mgr.store_offline_lyrics(
                                        &tid_c,
                                        &cid_c,
                                        "parsed_json",
                                        &prov_c,
                                        &parsed_json,
                                    );
                                });
                            }
                        }
                        LyricsOutcome::Found {
                            song_id,
                            provider,
                            parsed,
                        }
                    }
                    other => {
                        let offline_mgr = Arc::clone(shared_controller().offline_storage());
                        let sid_off = sid.clone();
                        let off_payload = tokio::task::spawn_blocking(move || {
                            offline_mgr.load_offline_lyrics(&sid_off, &sid_off)
                        })
                        .await
                        .ok()
                        .flatten();
                        if let Some(off) = off_payload {
                            let parsed_opt = if off.kind == "ttml" {
                                parse_lyrics_with_options(&off.data, &opts).ok()
                            } else {
                                serde_json::from_str::<ParsedLyrics>(&off.data).ok()
                            };
                            if let Some(parsed) = parsed_opt {
                                LyricsOutcome::Found {
                                    song_id: sid.clone(),
                                    provider: off.provider,
                                    parsed,
                                }
                            } else {
                                other
                            }
                        } else {
                            other
                        }
                    }
                };

                if let LyricsOutcome::Found {
                    ref song_id,
                    ref provider,
                    ref parsed,
                } = res
                {
                    let entry = crate::external_lyrics::CachedLyricsEntry {
                        song_id: song_id.clone(),
                        provider: provider.clone(),
                        parsed: parsed.clone(),
                    };
                    crate::external_lyrics::put_cached_session_lyrics(
                        session_key,
                        entry.clone(),
                    );
                    if provider != "apple" {
                        let dk = ext_disk_key.clone();
                        tokio::task::spawn_blocking(move || {
                            crate::external_lyrics::put_cached_external_disk(&dk, &entry, cache_ttl);
                        });
                    }
                }
                res
            };

            let prepared_outcome = match outcome {
                LyricsOutcome::Found {
                    song_id,
                    provider,
                    parsed,
                } => Ok(prepare_lyrics_payload(song_id, provider, parsed)),
                LyricsOutcome::NotFound => Err(None),
                LyricsOutcome::Error(msg) => Err(Some(msg)),
            };

            let _ = qt_thread.queue(move |mut qobj| {
                if qobj.as_ref().active_req_id != req_id {
                    return;
                }
                match prepared_outcome {
                    Ok(prep) => {
                        let has_tr = prep.parsed.has_translations;
                        let has_tl = prep.parsed.has_transliterations;
                        let has_lines = !prep.parsed.lines.is_empty();
                        apply_prepared_lyrics(qobj.as_mut(), prep);
                        if has_lines {
                            let allow_ext_tr_tl = qobj.as_ref().offline_romanization_enabled;
                            let need_tr = allow_ext_tr_tl
                                && qobj.as_ref().show_translation
                                && (!has_tr || qobj.as_ref().lyrics_config.override_translate_target);
                            let need_tl = allow_ext_tr_tl
                                && qobj.as_ref().show_transliteration
                                && (!has_tl
                                    || qobj
                                        .as_ref()
                                        .lyrics_config
                                        .transliteration_target_script
                                        != "latin");
                            if need_tr {
                                qobj.as_mut().request_translation(false);
                            }
                            if need_tl {
                                qobj.as_mut().request_transliteration(false);
                            }
                        }
                    }
                    Err(None) => {
                        qobj.as_mut().set_loading(false);
                        qobj.as_mut().set_has_lyrics(false);
                        qobj.as_mut().set_error_message(QString::default());
                    }
                    Err(Some(msg)) => {
                        log_error("lyrics", &msg);
                        qobj.as_mut().set_loading(false);
                        qobj.as_mut().set_has_lyrics(false);
                        qobj.as_mut()
                            .set_error_message(QString::from("Unable to load lyrics"));
                    }
                }
            });
        });
    }

    pub fn update_playback_position(mut self: Pin<&mut Self>, pos_ms: i64) {
        let Some(state) = self
            .as_ref()
            .engine
            .as_ref()
            .map(|e| e.state_at(pos_ms.max(0) as u64))
        else {
            return;
        };
        let line_idx = state.active_line_index.map(|i| i as i32).unwrap_or(-1);
        let word_idx = state.active_word_index.map(|i| i as i32).unwrap_or(-1);
        let bg_idx = state.active_bg_word_index.map(|i| i as i32).unwrap_or(-1);

        if self.active_line_index != line_idx {
            self.as_mut().set_active_line_index(line_idx);
        }
        if self.active_word_index != word_idx {
            self.as_mut().set_active_word_index(word_idx);
        }
        if (self.active_word_progress - state.active_word_progress).abs() > 0.015 {
            self.as_mut()
                .set_active_word_progress(state.active_word_progress);
        }
        if self.active_bg_word_index != bg_idx {
            self.as_mut().set_active_bg_word_index(bg_idx);
        }
    }

    pub fn update_lyrics_config(mut self: Pin<&mut Self>, config_json: &QString) {
        let cfg = crate::external_lyrics::LyricsConfig::from_json(&config_json.to_string());
        let custom_url = cfg.custom_kpoe_url.clone();
        self.as_mut().rust_mut().lyrics_config = cfg;
        self.as_mut().set_custom_kpoe_url(QString::from(&custom_url));
    }

    pub fn clear_lyrics_cache(self: Pin<&mut Self>) {
        shared_runtime().spawn(async {
            let _ = tokio::task::spawn_blocking(crate::external_lyrics::clear_all_lyrics_caches).await;
        });
    }

    pub fn request_translation(mut self: Pin<&mut Self>, force_reload: bool) {
        let Some(parsed) = self.as_ref().engine.as_ref().map(|e| e.parsed().clone()) else {
            return;
        };
        if parsed.lines.is_empty() {
            return;
        }
        let sid = self.song_id.to_string();
        let active_prov = self.active_provider.to_string();
        let cfg = self.lyrics_config.clone();
        let base_req_id = self.active_req_id;
        let next_trans_req = self.trans_req_id.wrapping_add(1);
        self.as_mut().rust_mut().trans_req_id = next_trans_req;
        self.as_mut().set_translation_loading(true);

        let qt_thread = self.qt_thread();
        let ctrl = Arc::clone(shared_controller());

        shared_runtime().spawn(async move {
            let (_, app_lang) = current_locale();
            let snap = ctrl.snapshot().await;
            let query = if snap.track_id == sid
                && (!snap.track_title.is_empty() || !snap.track_artist.is_empty())
            {
                Some(crate::external_lyrics::TrackLyricsQuery {
                    title: snap.track_title,
                    artist: snap.track_artist,
                    album: snap.track_album,
                    duration_secs: (snap.duration_ms as f64) / 1000.0,
                    is_video: snap.is_video,
                    isrc: None,
                })
            } else {
                None
            };

            let res = crate::lyrics_translation::translate_parsed_lyrics(
                &parsed,
                &sid,
                &active_prov,
                query.as_ref(),
                &app_lang,
                &cfg,
                force_reload,
            )
            .await;

            let _ = qt_thread.queue(move |mut qobj| {
                if qobj.as_ref().active_req_id != base_req_id
                    || qobj.as_ref().trans_req_id != next_trans_req
                {
                    return;
                }
                qobj.as_mut().set_translation_loading(false);
                match res {
                    Ok(translated) => {
                        let mut merged = qobj
                            .as_ref()
                            .engine
                            .as_ref()
                            .map(|e| e.parsed().clone())
                            .unwrap_or_else(|| translated.clone());
                        if merged.lines.len() == translated.lines.len() {
                            for (dst, src) in merged.lines.iter_mut().zip(translated.lines.iter()) {
                                dst.translation = src.translation.clone();
                            }
                            for (dv, sv) in merged.verses.iter_mut().zip(translated.verses.iter()) {
                                for (dl, sl) in dv.lines.iter_mut().zip(sv.lines.iter()) {
                                    dl.translation = sl.translation.clone();
                                }
                            }
                            merged.has_translations = translated.has_translations;
                            merged.is_translation_automatically_created =
                                translated.is_translation_automatically_created;
                        } else {
                            merged = translated;
                        }
                        apply_parsed_lyrics(qobj, &sid, &active_prov, merged);
                    }
                    Err(err) => {
                        log_error("lyrics_translation", &err);
                    }
                }
            });
        });
    }

    pub fn request_transliteration(mut self: Pin<&mut Self>, force_reload: bool) {
        let Some(parsed) = self.as_ref().engine.as_ref().map(|e| e.parsed().clone()) else {
            return;
        };
        if parsed.lines.is_empty() {
            return;
        }
        let sid = self.song_id.to_string();
        let active_prov = self.active_provider.to_string();
        let cfg = self.lyrics_config.clone();
        let base_req_id = self.active_req_id;
        let next_rom_req = self.rom_req_id.wrapping_add(1);
        self.as_mut().rust_mut().rom_req_id = next_rom_req;
        self.as_mut().set_transliteration_loading(true);

        let qt_thread = self.qt_thread();
        let ctrl = Arc::clone(shared_controller());

        shared_runtime().spawn(async move {
            let (_, app_lang) = current_locale();
            let snap = ctrl.snapshot().await;
            let query = if snap.track_id == sid
                && (!snap.track_title.is_empty() || !snap.track_artist.is_empty())
            {
                Some(crate::external_lyrics::TrackLyricsQuery {
                    title: snap.track_title,
                    artist: snap.track_artist,
                    album: snap.track_album,
                    duration_secs: (snap.duration_ms as f64) / 1000.0,
                    is_video: snap.is_video,
                    isrc: None,
                })
            } else {
                None
            };

            let res = crate::lyrics_translation::romanize_parsed_lyrics(
                &parsed,
                &sid,
                &active_prov,
                query.as_ref(),
                &app_lang,
                &cfg,
                force_reload,
            )
            .await;

            let _ = qt_thread.queue(move |mut qobj| {
                if qobj.as_ref().active_req_id != base_req_id
                    || qobj.as_ref().rom_req_id != next_rom_req
                {
                    return;
                }
                qobj.as_mut().set_transliteration_loading(false);
                match res {
                    Ok(romanized) => {
                        let mut merged = qobj
                            .as_ref()
                            .engine
                            .as_ref()
                            .map(|e| e.parsed().clone())
                            .unwrap_or_else(|| romanized.clone());
                        if merged.lines.len() == romanized.lines.len() {
                            for (dst, src) in merged.lines.iter_mut().zip(romanized.lines.iter()) {
                                dst.transliteration = src.transliteration.clone();
                                dst.transliteration_text = src.transliteration_text.clone();
                            }
                            for (dv, sv) in merged.verses.iter_mut().zip(romanized.verses.iter()) {
                                for (dl, sl) in dv.lines.iter_mut().zip(sv.lines.iter()) {
                                    dl.transliteration = sl.transliteration.clone();
                                    dl.transliteration_text = sl.transliteration_text.clone();
                                }
                            }
                            merged.has_transliterations = romanized.has_transliterations;
                            merged.is_transliteration_automatically_created =
                                romanized.is_transliteration_automatically_created;
                        } else {
                            merged = romanized;
                        }
                        apply_parsed_lyrics(qobj, &sid, &active_prov, merged);
                    }
                    Err(err) => {
                        log_error("lyrics_romanization", &err);
                    }
                }
            });
        });
    }

    pub fn set_translation_enabled(mut self: Pin<&mut Self>, enabled: bool) {
        self.as_mut().set_show_translation(enabled);
        let show_tl = self.show_transliteration;
        if let Some(ev) = self
            .as_mut()
            .rust_mut()
            .tracker
            .update(enabled, show_tl, now_epoch_ms())
        {
            spawn_lyric_telemetry(
                ev.lyric_id,
                ev.language,
                ev.display_type,
                ev.display_translation,
                ev.display_transliteration,
                ev.duration_ms,
            );
        }
        if enabled
            && self.offline_romanization_enabled
            && self.has_lyrics
            && (!self.has_translations || self.lyrics_config.override_translate_target)
        {
            self.request_translation(false);
        }
    }

    pub fn set_transliteration_enabled(mut self: Pin<&mut Self>, enabled: bool) {
        self.as_mut().set_show_transliteration(enabled);
        let show_tr = self.show_translation;
        if let Some(ev) = self
            .as_mut()
            .rust_mut()
            .tracker
            .update(show_tr, enabled, now_epoch_ms())
        {
            spawn_lyric_telemetry(
                ev.lyric_id,
                ev.language,
                ev.display_type,
                ev.display_translation,
                ev.display_transliteration,
                ev.duration_ms,
            );
        }
        if enabled
            && self.offline_romanization_enabled
            && self.has_lyrics
            && (!self.has_transliterations
                || self.lyrics_config.transliteration_target_script != "latin")
        {
            self.request_transliteration(false);
        }
    }

    pub fn set_offline_romanizer_enabled(mut self: Pin<&mut Self>, enabled: bool) {
        self.as_mut().set_offline_romanization_enabled(enabled);
        if !enabled {
            return;
        }
        let sid = self.song_id.to_string();
        let maybe_updated = self
            .as_ref()
            .engine
            .as_ref()
            .map(|e| e.parsed().clone())
            .filter(|p| !p.has_transliterations)
            .and_then(|mut parsed| {
                if apply_offline_romanization(&mut parsed.lines, &mut parsed.verses) {
                    parsed.has_transliterations = true;
                    if parsed.is_transliteration_automatically_created.is_none() {
                        parsed.is_transliteration_automatically_created = Some(true);
                    }
                    Some(parsed)
                } else {
                    None
                }
            });
        if let Some(parsed) = maybe_updated {
            let cur_prov = self.active_provider.to_string();
            apply_parsed_lyrics(self, &sid, &cur_prov, parsed);
        }
    }

    pub fn set_drawer_open(mut self: Pin<&mut Self>, open: bool) {
        let was_open = self.drawer_open;
        let show_tr = self.show_translation;
        let show_tl = self.show_transliteration;
        let sid = self.song_id.to_string();
        let mut rust = self.as_mut().rust_mut();
        rust.drawer_open = open;
        if open && !was_open {
            let rust_ref = &mut *rust;
            if let Some(parsed) = rust_ref.engine.as_ref().map(|e| e.parsed()) {
                if !parsed.lines.is_empty() && !sid.is_empty() {
                    let ev = rust_ref
                        .tracker
                        .start(&sid, parsed, show_tr, show_tl, now_epoch_ms());
                    spawn_lyric_telemetry(
                        ev.lyric_id,
                        ev.language,
                        ev.display_type,
                        ev.display_translation,
                        ev.display_transliteration,
                        ev.duration_ms,
                    );
                }
            }
        } else if !open && was_open {
            if let Some(stop_ev) = rust.tracker.stop(now_epoch_ms()) {
                spawn_lyric_telemetry(
                    stop_ev.lyric_id,
                    stop_ev.language,
                    stop_ev.display_type,
                    stop_ev.display_translation,
                    stop_ev.display_transliteration,
                    stop_ev.duration_ms,
                );
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn fetch_snippet(
        mut self: Pin<&mut Self>,
        song_id: &QString,
        ts_ms: i64,
        te_ms: i64,
        tk: &QString,
        fallback_lines_json: &QString,
        title: &QString,
        artist: &QString,
        album: &QString,
        artwork_url: &QString,
    ) {
        let sid = song_id.to_string();
        let tk_str = tk.to_string();
        let ts = ts_ms.max(0) as u64;
        let te = te_ms.max(ts_ms).max(0) as u64;
        let fallback_lines: Vec<String> =
            serde_json::from_str(&fallback_lines_json.to_string()).unwrap_or_default();
        let t_str = title.to_string();
        let ar_str = artist.to_string();
        let al_str = album.to_string();
        let art_str = artwork_url.to_string();

        let req_id = self.snippet_req_id.wrapping_add(1);
        self.as_mut().rust_mut().snippet_req_id = req_id;
        self.as_mut().set_snippet_loading(true);
        self.as_mut().set_snippet_error(QString::default());

        let qt_thread = self.qt_thread();
        let client = Arc::clone(shared_client());

        shared_runtime().spawn(async move {
            let (sf, lang) = current_locale();
            let payload = match endpoints::fetch_lyrics_snippet(
                &client, &sf, &lang, &sid, ts, te, &tk_str,
            )
            .await
            {
                Ok(mut p) => {
                    if p.snippet_lines.is_empty() {
                        p.snippet_lines = fallback_lines;
                    }
                    if p.song_name.is_empty() {
                        p.song_name = t_str;
                    }
                    if p.artist_name.is_empty() {
                        p.artist_name = ar_str;
                    }
                    if p.album_name.is_empty() {
                        p.album_name = al_str;
                    }
                    if p.artwork_url.is_empty() {
                        p.artwork_url = art_str;
                    }
                    if p.share_url.is_empty() {
                        p.share_url = format!(
                            "https://music.apple.com/{sf}/lyrics/{sid}?ts={ts}&te={te}&tk={tk_str}"
                        );
                    }
                    p
                }
                Err(_) => endpoints::LyricsSnippetPayload {
                    song_id: sid.clone(),
                    song_name: t_str,
                    artist_name: ar_str,
                    album_name: al_str,
                    artwork_url: art_str,
                    share_url: format!(
                        "https://music.apple.com/{sf}/lyrics/{sid}?ts={ts}&te={te}&tk={tk_str}"
                    ),
                    snippet_lines: fallback_lines,
                    start_ms: ts,
                    end_ms: te,
                },
            };

            let json = serde_json::to_string(&payload).unwrap_or_else(|_| "{}".into());
            let _ = qt_thread.queue(move |mut qobj| {
                if qobj.as_ref().snippet_req_id != req_id {
                    return;
                }
                qobj.as_mut().set_snippet_loading(false);
                qobj.as_mut().set_snippet_json(QString::from(&json));
            });
        });
    }

    pub fn load_mock_ttml_sample(mut self: Pin<&mut Self>) {
        if let Ok(parsed) = parse_lyrics(SAMPLE_MOCK_TTML) {
            let next_req = self.active_req_id.wrapping_add(1);
            self.as_mut().rust_mut().active_req_id = next_req;
            apply_parsed_lyrics(self.as_mut(), "1506824657-1", "apple", parsed);
            self.as_mut().set_show_translation(true);
            self.as_mut().update_playback_position(14_000);
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn amuseic_cast_push_video_frame(
    rgba: *const u8,
    len: usize,
    width: u32,
    height: u32,
) {
    if rgba.is_null() || len == 0 {
        return;
    }
    let slice = unsafe { std::slice::from_raw_parts(rgba, len) };
    shared_cast_manager().push_video_frame(slice, width, height);
}

static LOCAL_CAST_FLAG: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn set_local_cast_flag(enabled: bool) {
    LOCAL_CAST_FLAG.store(enabled, std::sync::atomic::Ordering::SeqCst);
}

pub fn is_local_cast_flag_enabled() -> bool {
    LOCAL_CAST_FLAG.load(std::sync::atomic::Ordering::Relaxed)
}
