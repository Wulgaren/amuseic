use std::pin::Pin;

use crate::youly::frame_engine::{FrameLineEval, YouLyFrameEngine};
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;

#[repr(C)]
struct YouLyCharPush {
    tx_em: f64,
    ty_em: f64,
    scale: f64,
    glow_opacity: f64,
}

#[repr(C)]
struct YouLyWordPush {
    word_index: i32,
    track: i32,
    state: i32,
    rtl: i32,
    mask_pos_x: f64,
    item_width: f64,
    fade_width: f64,
    dim_alpha: f64,
    lift_em: f64,
    chars: *const YouLyCharPush,
    char_count: i32,
}

#[repr(C)]
struct YouLyLinePush {
    index: i32,
    flags: i32,
    pos_code: i32,
    scroll_ty: f64,
    bg_sibling_ty: f64,
    bg_progress: f64,
    bg_opacity: f64,
    gap_opacity: f64,
    gap_loop_scale: f64,
    gap_ended_scale: f64,
    gap_dot_alphas: *const f64,
    gap_dot_scales: *const f64,
    gap_dot_count: i32,
}

unsafe extern "C" {
    fn youly_state_store_reset(store_id: i64);
    fn youly_state_store_push_line(
        store_id: i64,
        line: *const YouLyLinePush,
        words: *const YouLyWordPush,
        word_count: i32,
    );
}

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(i32, frame_revision)]
        #[qproperty(bool, frame_has_scroll_compensation)]
        #[qproperty(f64, frame_scroll_compensation_top)]
        #[qproperty(i32, frame_scroll_mode_code)]
        #[qproperty(QString, assembled_json)]
        #[qproperty(f64, target_scroll_top)]
        #[qproperty(i32, primary_active_index)]
        #[qproperty(bool, is_dual_side)]
        #[qproperty(bool, is_word_by_word)]
        #[qproperty(i32, layout_generation)]
        #[qproperty(f64, user_offset_ms)]
        #[qproperty(bool, has_active_animations)]
        type YouLyRendererBridge = super::YouLyRendererBridgeRust;

        #[qinvokable]
        fn attach_state_store(self: Pin<&mut YouLyRendererBridge>, store_id: i64);

        #[qinvokable]
        fn load_lyrics_json(self: Pin<&mut YouLyRendererBridge>, json: &QString);

        #[qinvokable]
        fn set_measured_geometry(
            self: Pin<&mut YouLyRendererBridge>,
            words_json: &QString,
            lines_json: &QString,
            scroll_height: f64,
            client_height: f64,
            scroll_top: f64,
            scroll_padding_top: f64,
            font_size_px: f64,
        );

        #[qinvokable]
        fn invalidate_layout(self: Pin<&mut YouLyRendererBridge>);

        #[qinvokable]
        fn sync_scroll_top_after_reflow(self: Pin<&mut YouLyRendererBridge>, scroll_top: f64);

        #[qinvokable]
        fn apply_user_offset_ms(self: Pin<&mut YouLyRendererBridge>, offset_ms: f64);

        #[qinvokable]
        fn set_user_scrolled(self: Pin<&mut YouLyRendererBridge>, scrolled: bool);

        #[qinvokable]
        fn notify_lyric_click(
            self: Pin<&mut YouLyRendererBridge>,
            target_ms: f64,
            wall_time_ms: f64,
        );

        #[qinvokable]
        fn tick_playback(
            self: Pin<&mut YouLyRendererBridge>,
            position_ms: f64,
            wall_time_ms: f64,
            scroll_top: f64,
            is_force_scroll: bool,
            is_relax_scroll: bool,
            is_lightweight: bool,
        );

        #[qinvokable]
        fn eval_char_emphasis(
            self: &YouLyRendererBridge,
            word_duration_ms: f64,
            char_count: i32,
            char_index: i32,
            elapsed_ms: f64,
        ) -> QString;

        #[qinvokable]
        fn is_debug_deactivate(self: &YouLyRendererBridge) -> bool;

        #[qinvokable]
        fn monotonic_ms(self: &YouLyRendererBridge) -> f64;
    }
}

pub struct YouLyRendererBridgeRust {
    frame_revision: i32,
    frame_has_scroll_compensation: bool,
    frame_scroll_compensation_top: f64,
    frame_scroll_mode_code: i32,
    assembled_json: QString,
    target_scroll_top: f64,
    primary_active_index: i32,
    is_dual_side: bool,
    is_word_by_word: bool,
    layout_generation: i32,
    user_offset_ms: f64,
    has_active_animations: bool,
    store_id: i64,
    clock_origin: std::time::Instant,
    engine: YouLyFrameEngine,
}

impl Default for YouLyRendererBridgeRust {
    fn default() -> Self {
        Self {
            frame_revision: 0,
            frame_has_scroll_compensation: false,
            frame_scroll_compensation_top: 0.0,
            frame_scroll_mode_code: 0,
            assembled_json: QString::from("{}"),
            target_scroll_top: 0.0,
            primary_active_index: -1,
            is_dual_side: false,
            is_word_by_word: true,
            layout_generation: 0,
            user_offset_ms: 0.0,
            has_active_animations: false,
            store_id: 0,
            clock_origin: std::time::Instant::now(),
            engine: YouLyFrameEngine::new(),
        }
    }
}

fn line_flags(l: &FrameLineEval) -> i32 {
    let mut f = 0i32;
    if l.is_active {
        f |= 1;
    }
    if l.is_catching_up {
        f |= 2;
    }
    if l.is_no_fade {
        f |= 4;
    }
    if l.is_past {
        f |= 8;
    }
    if l.is_gap_open {
        f |= 16;
    }
    if l.words_unchanged {
        f |= 32;
    }
    if l.words_delta {
        f |= 64;
    }
    f
}

fn line_pos_code(pos: &str) -> i32 {
    match pos {
        "lyrics-activest" => 0,
        "post-active-line" => -1,
        "next-active-line" => 1,
        "prev-2" => -2,
        "prev-3" => -3,
        "prev-4" => -4,
        "next-2" => 2,
        "next-3" => 3,
        "next-4" => 4,
        _ => 99,
    }
}

fn push_lines_to_store(store_id: i64, lines: &[FrameLineEval]) {
    if store_id <= 0 || lines.is_empty() {
        return;
    }
    let mut char_buf: Vec<YouLyCharPush> = Vec::new();
    let mut word_buf: Vec<YouLyWordPush> = Vec::new();
    let mut char_spans: Vec<(usize, usize)> = Vec::new();

    for l in lines {
        char_buf.clear();
        word_buf.clear();
        char_spans.clear();

        if !l.words_unchanged && !l.words.is_empty() {
            for w in &l.words {
                let start = char_buf.len();
                for c in &w.char_emphasis {
                    char_buf.push(YouLyCharPush {
                        tx_em: c.tx_em,
                        ty_em: c.ty_em,
                        scale: c.scale,
                        glow_opacity: c.glow_opacity,
                    });
                }
                char_spans.push((start, w.char_emphasis.len()));
            }
            let char_base = char_buf.as_ptr();
            for (w, &(start, len)) in l.words.iter().zip(char_spans.iter()) {
                let chars_ptr = if len > 0 {
                    unsafe { char_base.add(start) }
                } else {
                    std::ptr::null()
                };
                word_buf.push(YouLyWordPush {
                    word_index: w.word_index as i32,
                    track: w.track as i32,
                    state: w.state as i32,
                    rtl: if w.rtl { 1 } else { 0 },
                    mask_pos_x: w.mask_pos_x,
                    item_width: w.item_width,
                    fade_width: w.fade_width,
                    dim_alpha: w.dim_alpha,
                    lift_em: w.lift_em,
                    chars: chars_ptr,
                    char_count: len as i32,
                });
            }
        }

        let dot_count = l.gap_dot_alphas.len().min(l.gap_dot_scales.len());
        let push = YouLyLinePush {
            index: l.index as i32,
            flags: line_flags(l),
            pos_code: line_pos_code(&l.position_class),
            scroll_ty: l.scroll_translate_y,
            bg_sibling_ty: l.bg_sibling_translate_y,
            bg_progress: l.bg_progress,
            bg_opacity: l.bg_opacity,
            gap_opacity: l.gap_opacity,
            gap_loop_scale: l.gap_loop_scale,
            gap_ended_scale: l.gap_ended_scale,
            gap_dot_alphas: if dot_count > 0 {
                l.gap_dot_alphas.as_ptr()
            } else {
                std::ptr::null()
            },
            gap_dot_scales: if dot_count > 0 {
                l.gap_dot_scales.as_ptr()
            } else {
                std::ptr::null()
            },
            gap_dot_count: dot_count as i32,
        };
        let words_ptr = if word_buf.is_empty() {
            std::ptr::null()
        } else {
            word_buf.as_ptr()
        };
        unsafe {
            youly_state_store_push_line(store_id, &push, words_ptr, word_buf.len() as i32);
        }
    }
}

impl qobject::YouLyRendererBridge {
    pub fn attach_state_store(mut self: Pin<&mut Self>, store_id: i64) {
        self.as_mut().rust_mut().store_id = store_id;
    }

    pub fn load_lyrics_json(mut self: Pin<&mut Self>, json: &QString) {
        let raw = json.to_string();
        let Some(res) = self.as_mut().rust_mut().engine.load_lyrics_json(&raw) else {
            return;
        };
        let store_id = self.rust().store_id;
        if store_id > 0 {
            unsafe {
                youly_state_store_reset(store_id);
            }
        }
        self.as_mut().set_frame_has_scroll_compensation(false);
        self.as_mut().set_frame_scroll_compensation_top(0.0);
        self.as_mut().set_frame_scroll_mode_code(0);
        self.as_mut().set_frame_revision(0);
        self.as_mut().set_has_active_animations(false);
        self.as_mut().set_is_dual_side(res.is_dual_side);
        self.as_mut().set_is_word_by_word(res.is_word_by_word);
        self.as_mut()
            .set_assembled_json(QString::from(&res.assembled_json));
        let next_gen = *self.layout_generation() + 1;
        self.as_mut().set_layout_generation(next_gen);
    }

    pub fn invalidate_layout(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().engine.invalidate_layout();
        self.as_mut().set_frame_has_scroll_compensation(false);
        self.as_mut().set_frame_scroll_compensation_top(0.0);
        self.as_mut().set_frame_scroll_mode_code(0);
        let next_gen = *self.layout_generation() + 1;
        self.as_mut().set_layout_generation(next_gen);
    }

    pub fn sync_scroll_top_after_reflow(mut self: Pin<&mut Self>, scroll_top: f64) {
        self.as_mut()
            .rust_mut()
            .engine
            .sync_scroll_top_after_reflow(scroll_top);
        if scroll_top.is_finite() {
            self.as_mut().set_target_scroll_top(scroll_top.max(0.0));
        }
    }

    pub fn apply_user_offset_ms(mut self: Pin<&mut Self>, offset_ms: f64) {
        let rounded = self
            .as_mut()
            .rust_mut()
            .engine
            .set_user_offset_ms(offset_ms);
        self.as_mut().set_user_offset_ms(rounded);
    }

    pub fn set_user_scrolled(mut self: Pin<&mut Self>, scrolled: bool) {
        self.as_mut().rust_mut().engine.set_user_scrolled(scrolled);
    }

    pub fn notify_lyric_click(mut self: Pin<&mut Self>, target_ms: f64, wall_time_ms: f64) {
        self.as_mut()
            .rust_mut()
            .engine
            .notify_lyric_click(target_ms, wall_time_ms);
    }

    pub fn set_measured_geometry(
        mut self: Pin<&mut Self>,
        words_json: &QString,
        lines_json: &QString,
        scroll_height: f64,
        client_height: f64,
        scroll_top: f64,
        scroll_padding_top: f64,
        font_size_px: f64,
    ) {
        let words_str = words_json.to_string();
        let lines_str = lines_json.to_string();
        self.as_mut().rust_mut().engine.set_measured_geometry_json(
            &words_str,
            &lines_str,
            scroll_height,
            client_height,
            scroll_top,
            scroll_padding_top,
            font_size_px,
        );
    }

    pub fn tick_playback(
        mut self: Pin<&mut Self>,
        position_ms: f64,
        wall_time_ms: f64,
        scroll_top: f64,
        is_force_scroll: bool,
        is_relax_scroll: bool,
        is_lightweight: bool,
    ) {
        let Some(res) = self.as_mut().rust_mut().engine.tick_playback_frame(
            position_ms,
            wall_time_ms,
            scroll_top,
            is_force_scroll,
            is_relax_scroll,
            is_lightweight,
        ) else {
            return;
        };
        self.as_mut().set_target_scroll_top(res.target_scroll_top);
        self.as_mut()
            .set_primary_active_index(res.primary_active_index);
        self.as_mut()
            .set_has_active_animations(res.has_active_animations);
        if res.has_frame_update {
            let store_id = self.rust().store_id;
            let (has_comp, comp_top, mode_code) = if let Some(snap) = res.snapshot.as_ref() {
                push_lines_to_store(store_id, &snap.lines);
                let mode = match snap.scroll_mode.as_str() {
                    "native-smooth" => 1,
                    "flip-spring" => 2,
                    "flip-click-seek" => 3,
                    _ => 0,
                };
                (
                    snap.scroll_compensation_top.is_some(),
                    snap.scroll_compensation_top.unwrap_or(0.0),
                    mode,
                )
            } else {
                (false, 0.0, 0)
            };
            self.as_mut().set_frame_has_scroll_compensation(has_comp);
            self.as_mut().set_frame_scroll_compensation_top(comp_top);
            self.as_mut().set_frame_scroll_mode_code(mode_code);
            let next_rev = (*self.frame_revision()).wrapping_add(1);
            self.as_mut()
                .set_frame_revision(if next_rev == 0 { 1 } else { next_rev });
        }
    }

    pub fn eval_char_emphasis(
        &self,
        word_duration_ms: f64,
        char_count: i32,
        char_index: i32,
        elapsed_ms: f64,
    ) -> QString {
        let json = self.rust().engine.eval_char_emphasis_json(
            word_duration_ms,
            char_count,
            char_index,
            elapsed_ms,
        );
        QString::from(&json)
    }

    pub fn is_debug_deactivate(&self) -> bool {
        static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *ENABLED.get_or_init(|| std::env::var_os("YOULY_DEBUG_DEACTIVATE").is_some())
    }

    pub fn monotonic_ms(&self) -> f64 {
        1000.0 + self.rust().clock_origin.elapsed().as_secs_f64() * 1000.0
    }
}
