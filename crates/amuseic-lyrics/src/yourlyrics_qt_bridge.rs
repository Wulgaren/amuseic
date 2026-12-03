use std::pin::Pin;

use crate::yourlyrics::YourLyricsEngine;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, assembled_json)]
        #[qproperty(QString, frame_json)]
        #[qproperty(bool, has_active_motion)]
        #[qproperty(bool, is_scrolling)]
        #[qproperty(f64, user_offset_ms)]
        #[qproperty(i32, layout_generation)]
        type YourLyricsRendererBridge = super::YourLyricsRendererBridgeRust;

        #[qinvokable]
        fn load_lyrics_json(self: Pin<&mut YourLyricsRendererBridge>, json: &QString);

        #[qinvokable]
        fn set_layout_metrics_json(
            self: Pin<&mut YourLyricsRendererBridge>,
            json: &QString,
            preserve_delay: bool,
        );

        #[qinvokable]
        fn invalidate_layout(self: Pin<&mut YourLyricsRendererBridge>);

        #[qinvokable]
        fn apply_user_offset_ms(self: Pin<&mut YourLyricsRendererBridge>, offset_ms: f64);

        #[qinvokable]
        fn tick_playback(
            self: Pin<&mut YourLyricsRendererBridge>,
            position_sec: f64,
            duration_sec: f64,
            playing: bool,
            now_ms: f64,
        );

        #[qinvokable]
        fn step_interaction(self: Pin<&mut YourLyricsRendererBridge>, now_ms: f64);

        #[qinvokable]
        fn set_readability(
            self: Pin<&mut YourLyricsRendererBridge>,
            hovered: bool,
            immediate: bool,
        );

        #[qinvokable]
        fn set_line_hover(
            self: Pin<&mut YourLyricsRendererBridge>,
            index: i32,
            immediate: bool,
        );

        #[qinvokable]
        fn press_line(self: Pin<&mut YourLyricsRendererBridge>, index: i32);

        #[qinvokable]
        fn clear_line_hover_if(
            self: Pin<&mut YourLyricsRendererBridge>,
            index: i32,
            immediate: bool,
        );

        #[qinvokable]
        fn release_line_press_if(
            self: Pin<&mut YourLyricsRendererBridge>,
            index: i32,
            cancelled: bool,
            immediate: bool,
        );

        #[qinvokable]
        fn release_line_press(
            self: Pin<&mut YourLyricsRendererBridge>,
            cancelled: bool,
            immediate: bool,
        );

        #[qinvokable]
        fn on_wheel(
            self: Pin<&mut YourLyricsRendererBridge>,
            delta_y: f64,
            delta_mode: i32,
        );

        #[qinvokable]
        fn end_manual_scroll(self: Pin<&mut YourLyricsRendererBridge>);

        #[qinvokable]
        fn set_reduce_motion(self: Pin<&mut YourLyricsRendererBridge>, enabled: bool);

        #[qinvokable]
        fn set_line_scale(
            self: Pin<&mut YourLyricsRendererBridge>,
            enabled: bool,
            now_ms: f64,
        );

        #[qinvokable]
        fn set_fade_completed(self: Pin<&mut YourLyricsRendererBridge>, enabled: bool);

        #[qinvokable]
        fn set_accelerate_fill(self: Pin<&mut YourLyricsRendererBridge>, enabled: bool);

        #[qinvokable]
        fn set_enhanced_line_contrast(self: Pin<&mut YourLyricsRendererBridge>, enabled: bool);

        #[qinvokable]
        fn set_line_fade_transition(self: Pin<&mut YourLyricsRendererBridge>, enabled: bool);

        #[qinvokable]
        fn set_interaction_enabled(self: Pin<&mut YourLyricsRendererBridge>, enabled: bool);
    }
}

pub struct YourLyricsRendererBridgeRust {
    assembled_json: QString,
    frame_json: QString,
    has_active_motion: bool,
    is_scrolling: bool,
    user_offset_ms: f64,
    layout_generation: i32,
    last_frame_json: String,
    engine: YourLyricsEngine,
}

impl Default for YourLyricsRendererBridgeRust {
    fn default() -> Self {
        Self {
            assembled_json: QString::from("{}"),
            frame_json: QString::from("{}"),
            has_active_motion: false,
            is_scrolling: false,
            user_offset_ms: 0.0,
            layout_generation: 0,
            last_frame_json: String::new(),
            engine: YourLyricsEngine::new(),
        }
    }
}

impl qobject::YourLyricsRendererBridge {
    fn publish_frame(mut self: Pin<&mut Self>, frame_json: Option<String>) {
        let moving = self.rust().engine.has_active_motion();
        let scrolling = self.rust().engine.is_scrolling();
        self.as_mut().set_has_active_motion(moving);
        self.as_mut().set_is_scrolling(scrolling);
        if let Some(json) = frame_json {
            if self.rust().last_frame_json != json {
                let q = QString::from(&json);
                self.as_mut().rust_mut().last_frame_json = json;
                self.as_mut().set_frame_json(q);
            }
        }
    }

    pub fn load_lyrics_json(mut self: Pin<&mut Self>, json: &QString) {
        let raw = json.to_string();
        let assembled = self.as_mut().rust_mut().engine.load_lyrics_json(&raw);
        let Some(assembled_str) = assembled else {
            return;
        };
        let initial_frame = self.rust().engine.serialize_frame();
        self.as_mut()
            .set_assembled_json(QString::from(&assembled_str));
        let next_gen = *self.layout_generation() + 1;
        self.as_mut().set_layout_generation(next_gen);
        self.publish_frame(initial_frame);
    }

    pub fn set_layout_metrics_json(
        mut self: Pin<&mut Self>,
        json: &QString,
        preserve_delay: bool,
    ) {
        let raw = json.to_string();
        let frame = self
            .as_mut()
            .rust_mut()
            .engine
            .set_layout_metrics_json(&raw, preserve_delay);
        self.publish_frame(frame);
    }

    pub fn invalidate_layout(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().engine.invalidate_layout();
        let next_gen = *self.layout_generation() + 1;
        self.as_mut().set_layout_generation(next_gen);
    }

    pub fn apply_user_offset_ms(mut self: Pin<&mut Self>, offset_ms: f64) {
        let applied = self
            .as_mut()
            .rust_mut()
            .engine
            .set_user_offset_ms(offset_ms);
        self.as_mut().set_user_offset_ms(applied);
    }

    pub fn tick_playback(
        mut self: Pin<&mut Self>,
        position_sec: f64,
        duration_sec: f64,
        playing: bool,
        now_ms: f64,
    ) {
        let frame = self
            .as_mut()
            .rust_mut()
            .engine
            .update(position_sec, duration_sec, playing, now_ms);
        self.publish_frame(frame);
    }

    pub fn step_interaction(mut self: Pin<&mut Self>, now_ms: f64) {
        let frame = self
            .as_mut()
            .rust_mut()
            .engine
            .step_interaction_motion(now_ms);
        self.publish_frame(frame);
    }

    pub fn set_readability(mut self: Pin<&mut Self>, hovered: bool, immediate: bool) {
        self.as_mut()
            .rust_mut()
            .engine
            .set_readability(hovered, immediate);
        let frame = self.rust().engine.serialize_frame();
        self.publish_frame(frame);
    }

    pub fn set_line_hover(mut self: Pin<&mut Self>, index: i32, immediate: bool) {
        self.as_mut()
            .rust_mut()
            .engine
            .set_line_hover(index as isize, immediate);
        let frame = self.rust().engine.serialize_frame();
        self.publish_frame(frame);
    }

    pub fn press_line(mut self: Pin<&mut Self>, index: i32) {
        self.as_mut().rust_mut().engine.press_line(index as isize);
        let frame = self.rust().engine.serialize_frame();
        self.publish_frame(frame);
    }

    pub fn clear_line_hover_if(mut self: Pin<&mut Self>, index: i32, immediate: bool) {
        self.as_mut()
            .rust_mut()
            .engine
            .clear_line_hover_if(index as isize, immediate);
        let frame = self.rust().engine.serialize_frame();
        self.publish_frame(frame);
    }

    pub fn release_line_press_if(
        mut self: Pin<&mut Self>,
        index: i32,
        cancelled: bool,
        immediate: bool,
    ) {
        self.as_mut()
            .rust_mut()
            .engine
            .release_line_press_if(index as isize, cancelled, immediate);
        let frame = self.rust().engine.serialize_frame();
        self.publish_frame(frame);
    }

    pub fn release_line_press(mut self: Pin<&mut Self>, cancelled: bool, immediate: bool) {
        self.as_mut()
            .rust_mut()
            .engine
            .release_line_press(cancelled, immediate);
        let frame = self.rust().engine.serialize_frame();
        self.publish_frame(frame);
    }

    pub fn on_wheel(mut self: Pin<&mut Self>, delta_y: f64, delta_mode: i32) {
        let frame = self
            .as_mut()
            .rust_mut()
            .engine
            .on_wheel(delta_y, delta_mode);
        self.publish_frame(frame);
    }

    pub fn end_manual_scroll(mut self: Pin<&mut Self>) {
        let frame = self.as_mut().rust_mut().engine.end_manual_scroll();
        self.publish_frame(frame);
    }

    pub fn set_reduce_motion(mut self: Pin<&mut Self>, enabled: bool) {
        self.as_mut().rust_mut().engine.set_reduce_motion(enabled);
    }

    pub fn set_line_scale(mut self: Pin<&mut Self>, enabled: bool, now_ms: f64) {
        self.as_mut()
            .rust_mut()
            .engine
            .set_line_scale(enabled, now_ms);
        let frame = self.rust().engine.serialize_frame();
        self.publish_frame(frame);
    }

    pub fn set_fade_completed(mut self: Pin<&mut Self>, enabled: bool) {
        self.as_mut()
            .rust_mut()
            .engine
            .set_fade_completed(enabled);
        let frame = self.rust().engine.serialize_frame();
        self.publish_frame(frame);
    }

    pub fn set_accelerate_fill(mut self: Pin<&mut Self>, enabled: bool) {
        self.as_mut()
            .rust_mut()
            .engine
            .set_accelerate_fill(enabled);
    }

    pub fn set_enhanced_line_contrast(mut self: Pin<&mut Self>, enabled: bool) {
        self.as_mut()
            .rust_mut()
            .engine
            .set_enhanced_line_contrast(enabled);
        let frame = self.rust().engine.serialize_frame();
        self.publish_frame(frame);
    }

    pub fn set_line_fade_transition(mut self: Pin<&mut Self>, enabled: bool) {
        self.as_mut()
            .rust_mut()
            .engine
            .set_line_fade_transition(enabled);
        let frame = self.rust().engine.serialize_frame();
        self.publish_frame(frame);
    }

    pub fn set_interaction_enabled(mut self: Pin<&mut Self>, enabled: bool) {
        self.as_mut()
            .rust_mut()
            .engine
            .set_interaction_enabled(enabled);
        let frame = self.rust().engine.serialize_frame();
        self.publish_frame(frame);
    }
}
