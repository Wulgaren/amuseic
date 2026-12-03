use std::collections::{HashMap, HashSet};
use std::f64::consts::PI;

use serde::{Deserialize, Serialize};

use super::constants::*;
use super::fill::{
    FillAccelWindow, FillGeometry, MeasuredFillGeoInput, fill_acceleration_window_for,
    line_fill_frontiers_for,
};
use super::spring::{
    BlurValue, PointerSpring, SpringParams, SpringValue, background_appear_offset,
    background_hidden_offset, clamp01, compress_spring_params, ease_in_out_back, ease_out_expo,
    line_spring_params, spring_progress, syllable_spring_progress, word_rise_offset,
};
use super::text_classify::{
    CharMotionMode, YourLyricLine, YourLyricWord, character_motion_mode, chunk_lyric_words,
    group_background_lines, has_arabic_script, has_cjk, has_rtl_script, lyric_is_rtl, merge_chunk,
    should_emphasize, word_allows_break,
};
use super::timeline::{
    active_indices_at, boundary_ends_for, compute_duet_flags, effective_starts_for,
    find_interlude_gaps, focus_ends_for, line_end_time, line_fill_done, primary_lyric_index,
    sung_ends_for,
};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct YourLyricsInputWord {
    #[serde(default)]
    pub time: Option<f64>,
    #[serde(default)]
    pub start: Option<f64>,
    #[serde(default)]
    pub end: Option<f64>,
    #[serde(default)]
    pub text: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct YourLyricsInputLine {
    #[serde(default)]
    pub time: Option<f64>,
    #[serde(default)]
    pub end: Option<f64>,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub words: Vec<YourLyricsInputWord>,
    #[serde(default)]
    pub voice: Option<String>,
    #[serde(default)]
    pub opposite_aligned: Option<bool>,
    #[serde(default)]
    pub is_background: bool,
    #[serde(default)]
    pub background_text: Option<String>,
    #[serde(default)]
    pub background_words: Vec<YourLyricsInputWord>,
    #[serde(default)]
    pub background_before: bool,
    #[serde(default)]
    pub translation: Option<String>,
    #[serde(default)]
    pub pronunciation: Option<String>,
    #[serde(default)]
    pub pronunciation_words: Vec<YourLyricsInputWord>,
    #[serde(default)]
    pub word_pronunciations: Vec<String>,
    #[serde(default)]
    pub bg_translation: Option<String>,
    #[serde(default)]
    pub bg_pronunciation: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct YourLyricsCreditsInput {
    #[serde(default)]
    pub writers: Vec<String>,
    #[serde(default)]
    pub providers: Vec<String>,
    #[serde(default)]
    pub provider_url: String,
    #[serde(default)]
    pub syncers: Vec<String>,
    #[serde(default)]
    pub syncer_url: String,
    #[serde(default)]
    pub written_by_label: Option<String>,
    #[serde(default)]
    pub provided_by_label: Option<String>,
    #[serde(default)]
    pub synced_by_label: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct YourLyricsLoadPayload {
    #[serde(default)]
    pub lines: Vec<YourLyricsInputLine>,
    #[serde(default)]
    pub credits: Option<YourLyricsCreditsInput>,
    #[serde(default)]
    pub position_sec: f64,
    #[serde(default)]
    pub duration_sec: f64,
    #[serde(default)]
    pub playing: bool,
    #[serde(default)]
    pub now_ms: f64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeasuredLineInput {
    pub offset_top: f64,
    pub offset_height: f64,
    pub offset_width: f64,
    #[serde(default)]
    pub main_top_rel: f64,
    #[serde(default)]
    pub main_height: f64,
    #[serde(default)]
    pub bg_inner_height: f64,
    #[serde(default)]
    pub fill_geo: Option<MeasuredFillGeoInput>,
    #[serde(default)]
    pub bg_fill_geo: Option<MeasuredFillGeoInput>,
    #[serde(default)]
    pub pron_fill_geo: Option<MeasuredFillGeoInput>,
    #[serde(default)]
    pub avg_char_advances: Vec<f64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeasuredInterludeInput {
    pub offset_top: f64,
    pub offset_height: f64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LayoutMetricsPayload {
    pub viewport_height: f64,
    #[serde(default = "default_anchor_ratio")]
    pub anchor_ratio: f64,
    #[serde(default = "default_anchor_alignment")]
    pub anchor_alignment: f64,
    #[serde(default)]
    pub anchor_padding: f64,
    #[serde(default)]
    pub row_gap: f64,
    #[serde(default)]
    pub interlude_active_height: f64,
    #[serde(default)]
    pub lines: Vec<MeasuredLineInput>,
    #[serde(default)]
    pub interludes: Vec<MeasuredInterludeInput>,
}

fn default_anchor_ratio() -> f64 {
    DEFAULT_ANCHOR_RATIO
}

fn default_anchor_alignment() -> f64 {
    DEFAULT_ANCHOR_ALIGNMENT
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssembledChar {
    pub ch: String,
    pub has_glow: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssembledWord {
    pub word_index: usize,
    pub text: String,
    pub is_rtl: bool,
    pub allow_break: bool,
    pub has_chars: bool,
    pub chars: Vec<AssembledChar>,
    pub linked_chunk_index: isize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssembledChunk {
    pub is_unbreakable: bool,
    pub words: Vec<AssembledWord>,
    pub word_pronunciation: String,
    pub pron_index: isize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssembledLine {
    pub index: usize,
    pub time: f64,
    pub end: Option<f64>,
    pub text: String,
    pub is_rtl: bool,
    pub is_arabic: bool,
    pub is_duet: bool,
    pub is_background: bool,
    pub is_credit: bool,
    pub credit_label: String,
    pub credit_url: String,
    pub has_words: bool,
    pub has_background: bool,
    pub background_before: bool,
    pub has_background_words: bool,
    pub background_text: String,
    pub chunks: Vec<AssembledChunk>,
    pub background_chunks: Vec<AssembledChunk>,
    pub has_word_pronunciation: bool,
    pub pron_is_rtl: bool,
    pub pronunciation_words: Vec<AssembledWord>,
    pub pronunciation: String,
    pub translation: String,
    pub bg_pronunciation: String,
    pub bg_translation: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssembledInterlude {
    pub index: usize,
    pub before: usize,
    pub start: f64,
    pub end: f64,
    pub is_right: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssembledPayload {
    pub has_word_timing: bool,
    pub lines: Vec<AssembledLine>,
    pub interludes: Vec<AssembledInterlude>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FrameCharState {
    pub dx: f64,
    pub dy: f64,
    pub scale: f64,
    pub glow: f64,
    pub fill: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FrameWordState {
    pub fill: f64,
    pub fade_width: f64,
    pub dy: f64,
    pub chars: Vec<FrameCharState>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FrameBackgroundState {
    pub active: bool,
    pub hidden: bool,
    pub layout_height: f64,
    pub translate_y: f64,
    pub scale: f64,
    pub opacity: f64,
    pub words: Vec<FrameWordState>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FrameLineState {
    pub index: usize,
    pub active: bool,
    pub near: bool,
    pub far: bool,
    pub completed: bool,
    pub hovered: bool,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub press_x: f64,
    pub scale: f64,
    pub opacity: f64,
    pub completed_opacity: f64,
    pub dark_alpha: f64,
    pub blur: f64,
    pub hover_opacity: f64,
    pub hover_visible: bool,
    pub words: Vec<FrameWordState>,
    pub pron_words: Vec<FrameWordState>,
    pub background: Option<FrameBackgroundState>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FrameInterludeState {
    pub index: usize,
    pub before: usize,
    pub active: bool,
    pub y: f64,
    pub group_scale: f64,
    pub group_opacity: f64,
    pub dot_opacities: [f64; 3],
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FramePayload {
    pub is_playing: bool,
    pub is_scrolling: bool,
    pub is_empty: bool,
    pub active_index: isize,
    pub anchor_index: isize,
    pub interlude_index: isize,
    pub has_active_motion: bool,
    pub lines: Vec<FrameLineState>,
    pub interludes: Vec<FrameInterludeState>,
}

#[derive(Debug, Clone)]
struct CharMotionParams {
    cjk: bool,
    emphasis: f64,
    start: f64,
    scale_delta: f64,
    lift_extra: f64,
    glow: f64,
    glow_off: f64,
    span_duration: f64,
    hold: f64,
    response: f64,
    response2: f64,
}

#[derive(Debug, Clone)]
struct CharPlan {
    offset: f64,
    delay_ms: f64,
    has_glow: bool,
    dx: f64,
    dy: f64,
    scale: f64,
    glow_opacity: f64,
    fill: f64,
}

#[derive(Debug, Clone)]
struct WordPlan {
    start: f64,
    params: Option<CharMotionParams>,
    chars: Vec<CharPlan>,
    avg_advance: f64,
    dy: f64,
    fill: f64,
    fade_width: f64,
}

#[derive(Debug, Clone)]
struct BackgroundState {
    index: usize,
    layout_height: f64,
    slide: SpringValue,
    scale: SpringValue,
    opacity: SpringValue,
    hidden_target: f64,
    travel_ref: f64,
    is_before: bool,
    is_active: bool,
    height: f64,
    parent_height: f64,
    last_hidden: bool,
    translate_y: f64,
    rendered_scale: f64,
    rendered_opacity: f64,
}

#[derive(Debug, Clone)]
struct CompletedFade {
    from: f64,
    opacity: f64,
    start_y: f64,
    target_y: f64,
    progress: f64,
    bound: bool,
}

#[derive(Debug, Clone)]
struct LineState {
    y: SpringValue,
    scale: SpringValue,
    opacity: SpringValue,
    word_opacity: SpringValue,
    opacity_from: f64,
    word_opacity_from: f64,
    blur: BlurValue,
    hover: PointerSpring,
    hover_blur: BlurValue,
    press: PointerSpring,
    background_target_height: f64,
    background_offset: f64,
    offset_top: f64,
    offset_height: f64,
    offset_width: f64,
    main_top_rel: f64,
    main_height: f64,
    last_y: f64,
    last_press_x: f64,
    last_scale: f64,
    last_opacity: f64,
    last_dark_alpha: f64,
    last_blur: f64,
    is_rtl: bool,
    is_arabic: bool,
    is_duet: bool,
    is_active: bool,
    is_near: bool,
    is_far: bool,
    is_completed: bool,
    is_hovered: bool,
    completed_opacity: f64,
}

#[derive(Debug, Clone)]
struct InterludeState {
    before: usize,
    start: f64,
    end: f64,
    is_right: bool,
    dom_active: bool,
    anim_active: bool,
    anchor: Option<f64>,
    last_position: Option<f64>,
    y: SpringValue,
    background_target_height: f64,
    background_offset: f64,
    offset_top: f64,
    offset_height: f64,
    last_y: f64,
    group_scale: f64,
    group_opacity: f64,
    dot_opacities: [f64; 3],
}

#[derive(Debug, Default, Clone, Copy)]
struct UpdateTargetsOptions {
    initial: bool,
    seek: bool,
    scrolling: bool,
    preserve_delay: bool,
    hold_view: bool,
    stagger: Option<bool>,
    position: Option<f64>,
    interlude: isize,
}

pub struct YourLyricsEngine {
    lines: Vec<YourLyricLine>,
    has_word_timing: bool,
    word_motions: Vec<Vec<WordPlan>>,
    pronunciation_chunk_words: Vec<Vec<YourLyricWord>>,
    pronunciation_word_motions: Vec<Vec<WordPlan>>,
    background_word_motions: Vec<Vec<WordPlan>>,
    background_states: Vec<Option<BackgroundState>>,
    line_states: Vec<LineState>,
    interludes: Vec<InterludeState>,

    active_index: isize,
    active_indices: Vec<usize>,
    active_key: String,
    interlude_index: isize,
    anchor_index: isize,
    duration: f64,
    playing: bool,
    last_position: Option<f64>,
    last_motion_time_ms: f64,
    last_interaction_time_ms: f64,

    effective_starts: Vec<f64>,
    fill_accelerations: Vec<Option<FillAccelWindow>>,
    boundary_ends: Vec<f64>,
    sung_ends: Vec<f64>,
    focus_ends: Vec<f64>,
    target_blurs: Vec<f64>,

    fill_tails: HashMap<usize, f64>,
    fill_geos: HashMap<usize, FillGeometry>,
    background_fill_geos: HashMap<usize, FillGeometry>,
    pronunciation_fill_geos: HashMap<usize, FillGeometry>,
    metrics_gen: u64,

    reduce_motion: bool,
    timeline_reduced_motion: bool,
    interaction_enabled: bool,
    accelerate_fill: bool,
    enhanced_line_contrast: bool,
    line_fade_transition: bool,
    fade_completed: bool,
    line_scale: bool,
    user_offset_ms: f64,

    is_scrolling: bool,
    scroll_offset: f64,
    readability: BlurValue,
    hover_index: isize,
    pressed_index: isize,

    completed_indices: HashSet<usize>,
    completed_fades: HashMap<usize, CompletedFade>,
    completed_position: Option<f64>,
    completed_anchor: isize,

    viewport_height: f64,
    anchor_ratio: f64,
    anchor_alignment: f64,
    anchor_padding: f64,
    row_gap: f64,
    interlude_active_height: f64,
    has_layout_metrics: bool,
}

impl Default for YourLyricsEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl YourLyricsEngine {
    pub fn new() -> Self {
        Self {
            lines: Vec::new(),
            has_word_timing: false,
            word_motions: Vec::new(),
            pronunciation_chunk_words: Vec::new(),
            pronunciation_word_motions: Vec::new(),
            background_word_motions: Vec::new(),
            background_states: Vec::new(),
            line_states: Vec::new(),
            interludes: Vec::new(),
            active_index: -1,
            active_indices: Vec::new(),
            active_key: String::new(),
            interlude_index: -1,
            anchor_index: -1,
            duration: 0.0,
            playing: false,
            last_position: None,
            last_motion_time_ms: 0.0,
            last_interaction_time_ms: 0.0,
            effective_starts: Vec::new(),
            fill_accelerations: Vec::new(),
            boundary_ends: Vec::new(),
            sung_ends: Vec::new(),
            focus_ends: Vec::new(),
            target_blurs: Vec::new(),
            fill_tails: HashMap::new(),
            fill_geos: HashMap::new(),
            background_fill_geos: HashMap::new(),
            pronunciation_fill_geos: HashMap::new(),
            metrics_gen: 0,
            reduce_motion: false,
            timeline_reduced_motion: false,
            interaction_enabled: true,
            accelerate_fill: true,
            enhanced_line_contrast: true,
            line_fade_transition: true,
            fade_completed: false,
            line_scale: false,
            user_offset_ms: 0.0,
            is_scrolling: false,
            scroll_offset: 0.0,
            readability: BlurValue::new(0.0, HOVER_TRANSITION_DURATION),
            hover_index: -1,
            pressed_index: -1,
            completed_indices: HashSet::new(),
            completed_fades: HashMap::new(),
            completed_position: None,
            completed_anchor: -1,
            viewport_height: 600.0,
            anchor_ratio: DEFAULT_ANCHOR_RATIO,
            anchor_alignment: DEFAULT_ANCHOR_ALIGNMENT,
            anchor_padding: 0.0,
            row_gap: 25.0,
            interlude_active_height: 80.0,
            has_layout_metrics: false,
        }
    }

    pub fn clear(&mut self) {
        self.pressed_index = -1;
        self.hover_index = -1;
        self.readability.jump(0.0);
        self.completed_indices.clear();
        self.completed_fades.clear();
        self.completed_position = None;
        self.completed_anchor = -1;
        self.scroll_offset = 0.0;
        self.is_scrolling = false;
        self.lines.clear();
        self.has_word_timing = false;
        self.word_motions.clear();
        self.pronunciation_chunk_words.clear();
        self.pronunciation_word_motions.clear();
        self.background_word_motions.clear();
        self.background_states.clear();
        self.line_states.clear();
        self.interludes.clear();
        self.active_index = -1;
        self.active_indices.clear();
        self.active_key.clear();
        self.interlude_index = -1;
        self.anchor_index = -1;
        self.duration = 0.0;
        self.playing = false;
        self.last_position = None;
        self.last_motion_time_ms = 0.0;
        self.effective_starts.clear();
        self.fill_accelerations.clear();
        self.boundary_ends.clear();
        self.sung_ends.clear();
        self.focus_ends.clear();
        self.target_blurs.clear();
        self.fill_tails.clear();
        self.fill_geos.clear();
        self.background_fill_geos.clear();
        self.pronunciation_fill_geos.clear();
        self.has_layout_metrics = false;
    }

    pub fn set_user_offset_ms(&mut self, offset_ms: f64) -> f64 {
        let clamped = if offset_ms.is_finite() {
            offset_ms.clamp(-10_000.0, 10_000.0).round()
        } else {
            0.0
        };
        self.user_offset_ms = clamped;
        clamped
    }

    pub fn user_offset_ms(&self) -> f64 {
        self.user_offset_ms
    }

    pub fn is_scrolling(&self) -> bool {
        self.is_scrolling
    }

    pub fn invalidate_layout(&mut self) {
        self.metrics_gen = self.metrics_gen.wrapping_add(1);
        self.fill_geos.clear();
        self.background_fill_geos.clear();
        self.pronunciation_fill_geos.clear();
    }

    pub fn set_reduce_motion(&mut self, enabled: bool) {
        self.reduce_motion = enabled;
    }

    pub fn set_accelerate_fill(&mut self, enabled: bool) {
        self.accelerate_fill = enabled;
        self.rebuild_timeline();
        self.completed_position = None;
    }

    pub fn set_enhanced_line_contrast(&mut self, enabled: bool) {
        self.enhanced_line_contrast = enabled;
        for index in 0..self.line_states.len() {
            let op = self.target_opacity_for_line(index);
            let wop = self.target_word_opacity_for_line(index);
            let state = &mut self.line_states[index];
            state.opacity.jump(op);
            state.word_opacity.jump(wop);
            state.opacity_from = state.opacity.target;
            state.word_opacity_from = state.word_opacity.target;
            self.render_line_position(index, false);
        }
    }

    pub fn set_line_fade_transition(&mut self, enabled: bool) {
        self.line_fade_transition = enabled;
        if self.line_fade_transition {
            return;
        }
        for index in 0..self.line_states.len() {
            let op = self.target_opacity_for_line(index);
            let wop = self.target_word_opacity_for_line(index);
            let state = &mut self.line_states[index];
            state.opacity.jump(op);
            state.word_opacity.jump(wop);
            state.opacity_from = state.opacity.target;
            state.word_opacity_from = state.word_opacity.target;
            self.render_line_position(index, false);
        }
    }

    pub fn set_fade_completed(&mut self, enabled: bool) {
        self.fade_completed = enabled;
        self.completed_position = None;
        let pos = self.last_position.unwrap_or(0.0);
        self.sync_completed_lines(pos, true);
    }

    pub fn set_line_scale(&mut self, enabled: bool, now_ms: f64) {
        self.line_scale = enabled;
        self.sync_line_scales(self.reduce_motion);
        self.step_motion(now_ms, true);
    }

    pub fn set_interaction_enabled(&mut self, enabled: bool) {
        self.interaction_enabled = enabled;
        if !enabled {
            self.release_line_press(true, true);
            self.set_readability(false, true);
            self.set_line_hover(-1, true);
            for state in &mut self.line_states {
                state.press.inner.jump(1.0);
            }
            for i in 0..self.line_states.len() {
                self.render_line_position(i, false);
            }
        }
    }

    fn create_word_plan(
        word: &YourLyricWord,
        word_index: usize,
        simple_motion: bool,
        emphasize: bool,
        chunk_params: Option<&CharMotionParams>,
        chunk_stagger_ms: f64,
        chunk_start: f64,
        char_offset: usize,
        char_total: usize,
    ) -> (AssembledWord, WordPlan) {
        let text = &word.text;
        let is_rtl = has_rtl_script(text);
        let duration_ms = ((word.end - word.time) * 1000.0).max(0.0);
        let mode = if simple_motion {
            CharMotionMode::None
        } else {
            character_motion_mode(text)
        };
        let cjk = mode == CharMotionMode::Rise;
        let allow_break = word_allows_break(text);

        if !emphasize && mode == CharMotionMode::None && !allow_break {
            return (
                AssembledWord {
                    word_index,
                    text: text.clone(),
                    is_rtl,
                    allow_break: false,
                    has_chars: false,
                    chars: Vec::new(),
                    linked_chunk_index: -1,
                },
                WordPlan {
                    start: word.time,
                    params: None,
                    chars: Vec::new(),
                    avg_advance: 0.0,
                    dy: 0.0,
                    fill: -1000.0,
                    fade_width: 0.0,
                },
            );
        }

        let count = text.chars().filter(|c| !c.is_whitespace()).count();
        let duration = duration_ms / 1000.0;
        let mut delay_base = 0.0_f64;
        let mut delay_step = 0.0_f64;
        let mut plan_params: Option<CharMotionParams> = None;

        if emphasize {
            if let Some(cp) = chunk_params {
                plan_params = Some(cp.clone());
                delay_base = (chunk_start - word.time) * 1000.0;
                delay_step = chunk_stagger_ms;
            }
        } else if mode != CharMotionMode::None && count > 0 {
            let stagger_ms = (duration_ms / count as f64) * if cjk { 0.4 } else { 0.35 };
            delay_step = if cjk {
                stagger_ms.min(50.0).min(200.0 / count as f64)
            } else {
                stagger_ms.min(350.0)
            };
            delay_base = delay_step;
            let hold = (2.0 * duration) / count as f64;
            let response = duration.min(3.0);
            let span_duration = (hold + response * 2.0).max(if cjk { 3.0 } else { 0.0 });
            if span_duration > 0.0 {
                plan_params = Some(CharMotionParams {
                    cjk,
                    emphasis: 0.0,
                    start: word.time,
                    scale_delta: 0.0,
                    lift_extra: 0.0,
                    glow: 0.0,
                    glow_off: 0.0,
                    span_duration,
                    hold,
                    response,
                    response2: (1.25 * response).max(0.001),
                });
            }
        }

        let effective_total = if char_total > 0 { char_total } else { count };
        let has_glow = plan_params.as_ref().is_some_and(|p| p.glow > 0.0);
        let mut assembled_chars = Vec::new();
        let mut char_plans = Vec::new();
        let mut idx = 0usize;
        for ch in text.chars() {
            if ch.is_whitespace() {
                assembled_chars.push(AssembledChar {
                    ch: ch.to_string(),
                    has_glow: false,
                });
                continue;
            }
            let char_index = char_offset + idx;
            let delay_ms = if plan_params.is_some() {
                let mult = if emphasize {
                    (char_index + 1) as f64
                } else {
                    char_index as f64
                };
                delay_base + mult * delay_step
            } else {
                0.0
            };
            assembled_chars.push(AssembledChar {
                ch: ch.to_string(),
                has_glow,
            });
            char_plans.push(CharPlan {
                offset: (char_index as f64 - (effective_total as f64 - 1.0) / 2.0) * 0.5,
                delay_ms,
                has_glow,
                dx: 0.0,
                dy: 0.0,
                scale: 1.0,
                glow_opacity: 0.0,
                fill: -1000.0,
            });
            idx += 1;
        }

        (
            AssembledWord {
                word_index,
                text: text.clone(),
                is_rtl,
                allow_break,
                has_chars: true,
                chars: assembled_chars,
                linked_chunk_index: -1,
            },
            WordPlan {
                start: word.time,
                params: plan_params,
                chars: char_plans,
                avg_advance: 0.0,
                dy: 0.0,
                fill: -1000.0,
                fade_width: 0.0,
            },
        )
    }

    fn same_normalized_text(a: &str, b: &str) -> bool {
        let norm = |s: &str| -> String {
            s.split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .to_lowercase()
        };
        let na = norm(a);
        let nb = norm(b);
        !na.is_empty() && na == nb
    }

    fn build_chunk(
        words: &[YourLyricWord],
        chunk_indices: &[usize],
        simple_motion: bool,
        word_pronunciation: String,
        pron_index: isize,
    ) -> (AssembledChunk, Vec<WordPlan>) {
        let merged = merge_chunk(words, chunk_indices);
        let cjk = has_cjk(&merged.text);
        let mut char_total = 0usize;
        for &wi in chunk_indices {
            char_total += words[wi]
                .text
                .chars()
                .filter(|c| !c.is_whitespace())
                .count();
        }
        let emphasize =
            !simple_motion && !has_rtl_script(&merged.text) && should_emphasize(&merged);

        let mut params: Option<CharMotionParams> = None;
        let mut stagger_ms = 0.0_f64;

        if emphasize {
            let anchor = char_total.max(1) as f64;
            let duration = (merged.end - merged.time).max(0.0);
            let response = duration.max(0.001).min(3.0);
            let per_char_delay = 0.4_f64.min((0.4 * duration) / anchor);
            let hold = (2.0 * duration) / anchor;
            let ramp = duration.clamp(1.0, 2.0) - 1.0;
            params = Some(CharMotionParams {
                cjk,
                emphasis: 1.0,
                start: merged.time,
                scale_delta: 0.14 * ramp,
                lift_extra: 1.5 * ramp,
                glow: 0.4 * ramp,
                glow_off: duration,
                span_duration: (hold + response * 2.0).max(if cjk { 2.5 } else { 0.0 }),
                hold,
                response,
                response2: response,
            });
            stagger_ms = per_char_delay * 1000.0;
        }

        let is_unbreakable = !word_allows_break(&merged.text);
        let mut assembled_words = Vec::with_capacity(chunk_indices.len());
        let mut plans = Vec::with_capacity(chunk_indices.len());
        let mut char_offset = 0usize;
        for &wi in chunk_indices {
            let w = &words[wi];
            let (aw, wp) = Self::create_word_plan(
                w,
                wi,
                simple_motion,
                emphasize,
                params.as_ref(),
                stagger_ms,
                merged.time,
                char_offset,
                char_total,
            );
            assembled_words.push(aw);
            plans.push(wp);
            char_offset += w.text.chars().filter(|c| !c.is_whitespace()).count();
        }

        (
            AssembledChunk {
                is_unbreakable,
                words: assembled_words,
                word_pronunciation,
                pron_index,
            },
            plans,
        )
    }

    pub fn load_lyrics_json(&mut self, raw_json: &str) -> Option<String> {
        let payload: YourLyricsLoadPayload = serde_json::from_str(raw_json).ok()?;
        self.clear();

        let mut normalized: Vec<YourLyricLine> = payload
            .lines
            .into_iter()
            .map(|line| {
                let mut words: Vec<YourLyricWord> = line
                    .words
                    .into_iter()
                    .map(|w| {
                        let t = w
                            .time
                            .filter(|v| v.is_finite())
                            .or_else(|| w.start.filter(|v| v.is_finite()))
                            .unwrap_or(0.0);
                        let e = w.end.filter(|v| v.is_finite()).unwrap_or(t);
                        YourLyricWord {
                            time: t,
                            end: e,
                            text: w.text,
                        }
                    })
                    .collect();

                if words.len() > 1
                    && words.iter().all(|w| !w.text.chars().any(|c| c.is_whitespace()))
                {
                    let joined = words
                        .iter()
                        .map(|w| w.text.as_str())
                        .collect::<Vec<_>>()
                        .join(" ");
                    if line.text.trim() == joined {
                        let last = words.len() - 1;
                        for w in &mut words[..last] {
                            w.text.push(' ');
                        }
                    }
                }

                let bg_words: Vec<YourLyricWord> = line
                    .background_words
                    .into_iter()
                    .map(|w| {
                        let t = w
                            .time
                            .filter(|v| v.is_finite())
                            .or_else(|| w.start.filter(|v| v.is_finite()))
                            .unwrap_or(0.0);
                        let e = w.end.filter(|v| v.is_finite()).unwrap_or(t);
                        YourLyricWord {
                            time: t,
                            end: e,
                            text: w.text,
                        }
                    })
                    .collect();

                let mut time = line
                    .time
                    .filter(|v| v.is_finite())
                    .or_else(|| words.first().map(|w| w.time))
                    .unwrap_or(0.0);
                let lead_end = line
                    .end
                    .filter(|v| v.is_finite())
                    .or_else(|| words.last().map(|w| w.end));
                let mut end = lead_end;
                if !bg_words.is_empty() {
                    let mut bg_start = f64::INFINITY;
                    let mut bg_end = f64::NEG_INFINITY;
                    for bw in &bg_words {
                        if bw.time.is_finite() {
                            bg_start = bg_start.min(bw.time);
                        }
                        if bw.end.is_finite() {
                            bg_end = bg_end.max(bw.end);
                        }
                    }
                    if bg_start.is_finite() && bg_start < time {
                        time = bg_start;
                    }
                    if bg_end.is_finite() && bg_end > end.unwrap_or(time) {
                        end = Some(bg_end);
                    }
                }

                let pron_words: Vec<YourLyricWord> = line
                    .pronunciation_words
                    .into_iter()
                    .map(|w| {
                        let t = w
                            .time
                            .filter(|v| v.is_finite())
                            .or_else(|| w.start.filter(|v| v.is_finite()))
                            .unwrap_or(time);
                        let e = w.end.filter(|v| v.is_finite()).unwrap_or(t);
                        YourLyricWord {
                            time: t,
                            end: e,
                            text: w.text,
                        }
                    })
                    .collect();

                YourLyricLine {
                    time,
                    end,
                    lead_end,
                    text: line.text,
                    words,
                    voice: line.voice,
                    opposite_aligned: line.opposite_aligned,
                    is_background: line.is_background,
                    background_text: line.background_text,
                    background_words: bg_words,
                    background_before: line.background_before,
                    is_credit: false,
                    credit_label: None,
                    credit_url: None,
                    translation: line.translation,
                    pronunciation: line.pronunciation,
                    pronunciation_words: pron_words,
                    word_pronunciations: line.word_pronunciations,
                    bg_translation: line.bg_translation,
                    bg_pronunciation: line.bg_pronunciation,
                }
            })
            .collect();

        self.lines = group_background_lines(std::mem::take(&mut normalized));
        self.has_word_timing = self
            .lines
            .iter()
            .any(|l| !l.is_credit && !l.words.is_empty());

        if !self.lines.is_empty() {
            if let Some(credits) = payload.credits {
                let mut max_time = 0.0_f64;
                for l in &self.lines {
                    let t = l
                        .end
                        .filter(|v| v.is_finite())
                        .unwrap_or(l.time + 5.0);
                    max_time = max_time.max(t);
                }
                let credit_time = max_time + 0.001;
                let make_credit = |label: String, text: String, url: Option<String>| YourLyricLine {
                    time: credit_time,
                    end: None,
                    lead_end: None,
                    text,
                    words: Vec::new(),
                    voice: None,
                    opposite_aligned: None,
                    is_background: false,
                    background_text: None,
                    background_words: Vec::new(),
                    background_before: false,
                    is_credit: true,
                    credit_label: Some(label),
                    credit_url: url,
                    translation: None,
                    pronunciation: None,
                    pronunciation_words: Vec::new(),
                    word_pronunciations: Vec::new(),
                    bg_translation: None,
                    bg_pronunciation: None,
                };
                if !credits.writers.is_empty() {
                    let label = credits
                        .written_by_label
                        .unwrap_or_else(|| "Written by:".to_string());
                    self.lines.push(make_credit(label, credits.writers.join(", "), None));
                }
                if !credits.providers.is_empty() {
                    let label = credits
                        .provided_by_label
                        .unwrap_or_else(|| "Lyrics from:".to_string());
                    let url = if credits.provider_url.is_empty() {
                        None
                    } else {
                        Some(credits.provider_url)
                    };
                    self.lines.push(make_credit(label, credits.providers.join(", "), url));
                }
                if !credits.syncers.is_empty() {
                    let label = credits
                        .synced_by_label
                        .unwrap_or_else(|| "Submitted by ".to_string());
                    let url = if credits.syncer_url.is_empty() {
                        None
                    } else {
                        Some(credits.syncer_url)
                    };
                    self.lines.push(make_credit(label, credits.syncers.join(", "), url));
                }
            }
        }

        self.duration = payload.duration_sec;
        self.playing = payload.playing;
        let position = payload.position_sec + self.user_offset_ms / 1000.0;

        if self.lines.is_empty() {
            let empty = AssembledPayload {
                has_word_timing: false,
                lines: Vec::new(),
                interludes: Vec::new(),
            };
            return serde_json::to_string(&empty).ok();
        }

        self.rebuild_timeline();
        let duet_flags = compute_duet_flags(&self.lines, &self.boundary_ends);
        let gaps = find_interlude_gaps(&self.lines);

        let mut assembled_lines = Vec::with_capacity(self.lines.len());
        self.word_motions = Vec::with_capacity(self.lines.len());
        self.pronunciation_chunk_words = Vec::with_capacity(self.lines.len());
        self.pronunciation_word_motions = Vec::with_capacity(self.lines.len());
        self.background_word_motions = Vec::with_capacity(self.lines.len());
        self.background_states = Vec::with_capacity(self.lines.len());
        self.line_states = Vec::with_capacity(self.lines.len());

        for (index, line) in self.lines.iter().enumerate() {
            let (is_rtl, is_arabic) = if !line.is_credit {
                let mut script = line.text.clone();
                if let Some(bg) = &line.background_text {
                    if !bg.is_empty() {
                        if !script.is_empty() {
                            script.push(' ');
                        }
                        script.push_str(bg);
                    }
                }
                (lyric_is_rtl(&script), has_arabic_script(&script))
            } else {
                (false, false)
            };
            let is_duet = duet_flags[index];

            let mut motions: Vec<WordPlan> = Vec::new();
            let mut chunks: Vec<AssembledChunk> = Vec::new();
            let has_words = !line.is_credit && !line.words.is_empty();

            let mut pron_chunk_words: Vec<YourLyricWord> = Vec::new();
            let mut pron_motions: Vec<WordPlan> = Vec::new();
            let mut assembled_pron_words: Vec<AssembledWord> = Vec::new();
            let mut has_word_pronunciation = false;
            let joined_pron_words: String = line
                .pronunciation_words
                .iter()
                .map(|pw| pw.text.as_str())
                .collect();
            let pron_script_sample = if !joined_pron_words.trim().is_empty() {
                joined_pron_words.as_str()
            } else {
                line.pronunciation.as_deref().unwrap_or("")
            };
            let pron_is_rtl = lyric_is_rtl(pron_script_sample);
            let line_or_pron_is_rtl = is_rtl
                || pron_is_rtl
                || has_rtl_script(&line.text)
                || has_rtl_script(pron_script_sample);
            let mut merged_chunks: Vec<YourLyricWord> = Vec::new();
            let mut word_to_chunk: Vec<usize> = vec![0; line.words.len()];

            if has_words {
                let raw_chunks = chunk_lyric_words(&line.words);
                merged_chunks = raw_chunks
                    .iter()
                    .map(|ci| merge_chunk(&line.words, ci))
                    .collect();
                for (ci, c_indices) in raw_chunks.iter().enumerate() {
                    for &wi in c_indices {
                        if let Some(slot) = word_to_chunk.get_mut(wi) {
                            *slot = ci;
                        }
                    }
                }

                // Map per-word pronunciations onto emphasis chunks for LTR lines (matches YouLyPlus:
                // RTL lines use a dedicated container below the line so Latin romanization reads LTR).
                let mut chunk_prons: Vec<String> = vec![String::new(); raw_chunks.len()];
                if line_or_pron_is_rtl {
                    // Leave chunk_prons empty; timed transliteration spans populate assembled_pron_words below.
                } else if !line.word_pronunciations.is_empty() {
                    for (ci, text) in line.word_pronunciations.iter().enumerate() {
                        if let Some(slot) = chunk_prons.get_mut(ci) {
                            *slot = text.clone();
                        }
                    }
                } else if !line.pronunciation_words.is_empty() && !raw_chunks.is_empty() {
                    if line.pronunciation_words.len() == raw_chunks.len() {
                        for (ci, pw) in line.pronunciation_words.iter().enumerate() {
                            chunk_prons[ci] = pw.text.clone();
                        }
                    } else if line.pronunciation_words.len() == line.words.len() {
                        for (ci, c_indices) in raw_chunks.iter().enumerate() {
                            let mut joined = String::new();
                            for &wi in c_indices {
                                if let Some(pw) = line.pronunciation_words.get(wi) {
                                    joined.push_str(&pw.text);
                                }
                            }
                            chunk_prons[ci] = joined;
                        }
                    } else {
                        for pw in &line.pronunciation_words {
                            if pw.text.trim().is_empty() {
                                continue;
                            }
                            let pw_start = pw.time;
                            let pw_end = pw.end.max(pw_start + 0.001);
                            let mut best_ci = 0usize;
                            let mut best_overlap = f64::NEG_INFINITY;
                            let mut best_dist = f64::INFINITY;
                            for (ci, mc) in merged_chunks.iter().enumerate() {
                                let mc_start = mc.time;
                                let mc_end = mc.end.max(mc_start + 0.001);
                                let ov = pw_end.min(mc_end) - pw_start.max(mc_start);
                                let dist = (pw_start - mc_start).abs();
                                if ov > best_overlap + 1e-6
                                    || ((ov - best_overlap).abs() <= 1e-6 && dist < best_dist)
                                {
                                    best_overlap = ov;
                                    best_dist = dist;
                                    best_ci = ci;
                                }
                            }
                            if !chunk_prons[best_ci].is_empty()
                                && !chunk_prons[best_ci]
                                    .chars()
                                    .last()
                                    .is_some_and(|c| c.is_whitespace())
                                && !pw
                                    .text
                                    .chars()
                                    .next()
                                    .is_some_and(|c| c.is_whitespace())
                            {
                                chunk_prons[best_ci].push(' ');
                            }
                            chunk_prons[best_ci].push_str(&pw.text);
                        }
                    }
                }

                let any_chunk_pron_differs = raw_chunks.iter().enumerate().any(|(ci, _)| {
                    let trimmed = chunk_prons[ci].trim();
                    !trimmed.is_empty()
                        && !Self::same_normalized_text(&merged_chunks[ci].text, trimmed)
                });
                for (ci, c_indices) in raw_chunks.iter().enumerate() {
                    let wp = if any_chunk_pron_differs && !chunk_prons[ci].trim().is_empty() {
                        chunk_prons[ci].clone()
                    } else {
                        String::new()
                    };
                    let pron_idx = if !wp.is_empty() {
                        has_word_pronunciation = true;
                        let idx = pron_chunk_words.len() as isize;
                        let mc = &merged_chunks[ci];
                        pron_chunk_words.push(YourLyricWord {
                            time: mc.time,
                            end: mc.end,
                            text: wp.clone(),
                        });
                        pron_motions.push(WordPlan {
                            start: mc.time,
                            params: None,
                            chars: Vec::new(),
                            avg_advance: 0.0,
                            dy: 0.0,
                            fill: -1000.0,
                            fade_width: 0.0,
                        });
                        idx
                    } else {
                        -1
                    };
                    let (ac, plans) =
                        Self::build_chunk(&line.words, c_indices, false, wp, pron_idx);
                    chunks.push(ac);
                    motions.extend(plans);
                }
            } else if line.is_background && !line.background_words.is_empty() {
                let raw_chunks = chunk_lyric_words(&line.background_words);
                for c_indices in &raw_chunks {
                    let (ac, plans) = Self::build_chunk(
                        &line.background_words,
                        c_indices,
                        true,
                        String::new(),
                        -1,
                    );
                    chunks.push(ac);
                    motions.extend(plans);
                }
            }

            let mut bg_motions: Vec<WordPlan> = Vec::new();
            let mut bg_chunks: Vec<AssembledChunk> = Vec::new();
            let has_background = !line.is_background
                && (line
                    .background_text
                    .as_deref()
                    .is_some_and(|s| !s.is_empty())
                    || !line.background_words.is_empty());
            let has_background_words = has_background && !line.background_words.is_empty();
            if has_background_words {
                let raw_chunks = chunk_lyric_words(&line.background_words);
                for c_indices in &raw_chunks {
                    let (ac, plans) = Self::build_chunk(
                        &line.background_words,
                        c_indices,
                        true,
                        String::new(),
                        -1,
                    );
                    bg_chunks.push(ac);
                    bg_motions.extend(plans);
                }
            }

            if !line.is_credit
                && !has_word_pronunciation
                && !line.pronunciation_words.is_empty()
                && !Self::same_normalized_text(&line.text, &joined_pron_words)
            {
                let exact_chunk_match = !merged_chunks.is_empty()
                    && line.pronunciation_words.len() == merged_chunks.len();
                let exact_word_match = !merged_chunks.is_empty()
                    && line.pronunciation_words.len() == line.words.len();
                for (wi, pw) in line.pronunciation_words.iter().enumerate() {
                    let is_rtl_w = has_rtl_script(&pw.text);
                    let linked_chunk_index = if merged_chunks.is_empty() {
                        -1
                    } else if exact_chunk_match {
                        wi as isize
                    } else if exact_word_match {
                        word_to_chunk.get(wi).copied().unwrap_or(0) as isize
                    } else {
                        let pw_start = pw.time;
                        let pw_end = pw.end.max(pw_start + 0.001);
                        let mut best_ci = 0usize;
                        let mut best_overlap = f64::NEG_INFINITY;
                        let mut best_dist = f64::INFINITY;
                        for (ci, mc) in merged_chunks.iter().enumerate() {
                            let mc_start = mc.time;
                            let mc_end = mc.end.max(mc_start + 0.001);
                            let ov = pw_end.min(mc_end) - pw_start.max(mc_start);
                            let dist = (pw_start - mc_start).abs();
                            if ov > best_overlap + 1e-6
                                || ((ov - best_overlap).abs() <= 1e-6 && dist < best_dist)
                            {
                                best_overlap = ov;
                                best_dist = dist;
                                best_ci = ci;
                            }
                        }
                        best_ci as isize
                    };
                    assembled_pron_words.push(AssembledWord {
                        word_index: wi,
                        text: pw.text.clone(),
                        is_rtl: is_rtl_w,
                        allow_break: false,
                        has_chars: false,
                        chars: Vec::new(),
                        linked_chunk_index,
                    });
                    pron_chunk_words.push(pw.clone());
                    pron_motions.push(WordPlan {
                        start: pw.time,
                        params: None,
                        chars: Vec::new(),
                        avg_advance: 0.0,
                        dy: 0.0,
                        fill: -1000.0,
                        fade_width: 0.0,
                    });
                }
            }

            self.word_motions.push(motions);
            self.pronunciation_chunk_words.push(pron_chunk_words);
            self.pronunciation_word_motions.push(pron_motions);
            self.background_word_motions.push(bg_motions);

            let bg_state = if has_background {
                let hidden_target = background_hidden_offset(line.background_before, 0.0, 0.0);
                let mut slide = SpringValue::new(hidden_target, 0.01);
                slide.configure_params(SpringParams::slow());
                let mut scale = SpringValue::new(BACKGROUND_INACTIVE_SCALE, 0.0001);
                scale.configure_params(SpringParams::inactive_scale());
                let mut opacity = SpringValue::new(0.0, 0.001);
                opacity.configure_params(SpringParams::inactive_scale());
                Some(BackgroundState {
                    index,
                    layout_height: 0.0,
                    slide,
                    scale,
                    opacity,
                    hidden_target,
                    travel_ref: hidden_target,
                    is_before: line.background_before,
                    is_active: false,
                    height: 0.0,
                    parent_height: 0.0,
                    last_hidden: true,
                    translate_y: hidden_target,
                    rendered_scale: BACKGROUND_INACTIVE_SCALE,
                    rendered_opacity: 0.0,
                })
            } else {
                None
            };
            self.background_states.push(bg_state);

            let mut op_spring = SpringValue::new(0.175, 0.0001);
            op_spring.configure_params(SpringParams::opacity());
            let mut word_op_spring = SpringValue::new(0.175, 0.0001);
            word_op_spring.configure_params(SpringParams::opacity());

            self.line_states.push(LineState {
                y: SpringValue::new(0.0, 0.01),
                scale: SpringValue::new(1.0, 0.0001),
                opacity: op_spring,
                word_opacity: word_op_spring,
                opacity_from: 0.175,
                word_opacity_from: 0.175,
                blur: BlurValue::new(0.0, BLUR_DURATION),
                hover: PointerSpring::new(0.0),
                hover_blur: BlurValue::new(0.0, HOVER_TRANSITION_DURATION),
                press: PointerSpring::new(1.0),
                background_target_height: 0.0,
                background_offset: 0.0,
                offset_top: 0.0,
                offset_height: 0.0,
                offset_width: 0.0,
                main_top_rel: 0.0,
                main_height: 0.0,
                last_y: f64::NAN,
                last_press_x: 0.0,
                last_scale: f64::NAN,
                last_opacity: f64::NAN,
                last_dark_alpha: f64::NAN,
                last_blur: f64::NAN,
                is_rtl,
                is_arabic,
                is_duet,
                is_active: false,
                is_near: false,
                is_far: true,
                is_completed: false,
                is_hovered: false,
                completed_opacity: 1.0,
            });

            assembled_lines.push(AssembledLine {
                index,
                time: line.time,
                end: line.end,
                text: line.text.clone(),
                is_rtl,
                is_arabic,
                is_duet,
                is_background: line.is_background,
                is_credit: line.is_credit,
                credit_label: line.credit_label.clone().unwrap_or_default(),
                credit_url: line.credit_url.clone().unwrap_or_default(),
                has_words,
                has_background,
                background_before: line.background_before,
                has_background_words,
                background_text: line.background_text.clone().unwrap_or_default(),
                chunks,
                background_chunks: bg_chunks,
                has_word_pronunciation,
                pron_is_rtl,
                pronunciation_words: assembled_pron_words,
                pronunciation: line
                    .pronunciation
                    .as_deref()
                    .map(str::trim)
                    .filter(|p| !p.is_empty() && !Self::same_normalized_text(&line.text, p))
                    .unwrap_or("")
                    .to_string(),
                translation: line
                    .translation
                    .as_deref()
                    .map(str::trim)
                    .filter(|t| !t.is_empty() && !Self::same_normalized_text(&line.text, t))
                    .unwrap_or("")
                    .to_string(),
                bg_pronunciation: line
                    .bg_pronunciation
                    .as_deref()
                    .map(str::trim)
                    .filter(|p| {
                        !p.is_empty()
                            && !Self::same_normalized_text(
                                line.background_text.as_deref().unwrap_or(""),
                                p,
                            )
                    })
                    .unwrap_or("")
                    .to_string(),
                bg_translation: line.bg_translation.clone().unwrap_or_default(),
            });
        }

        let mut assembled_interludes = Vec::with_capacity(gaps.len());
        self.interludes = Vec::with_capacity(gaps.len());
        for (i, gap) in gaps.iter().enumerate() {
            let is_right = self
                .line_states
                .get(gap.before)
                .is_some_and(|ls| ls.is_rtl != ls.is_duet);
            self.interludes.push(InterludeState {
                before: gap.before,
                start: gap.start,
                end: gap.end,
                is_right,
                dom_active: false,
                anim_active: false,
                anchor: None,
                last_position: None,
                y: SpringValue::new(0.0, 0.01),
                background_target_height: 0.0,
                background_offset: 0.0,
                offset_top: 0.0,
                offset_height: 0.0,
                last_y: f64::NAN,
                group_scale: 0.0,
                group_opacity: 0.0,
                dot_opacities: [0.0, 0.0, 0.0],
            });
            assembled_interludes.push(AssembledInterlude {
                index: i,
                before: gap.before,
                start: gap.start,
                end: gap.end,
                is_right,
            });
        }

        self.interlude_index = self.interlude_at(position);
        self.active_indices = if self.interlude_index >= 0 {
            Vec::new()
        } else {
            active_indices_at(&self.effective_starts, &self.focus_ends, position)
        };
        self.active_index = self
            .active_indices
            .last()
            .copied()
            .map(|i| i as isize)
            .unwrap_or(-1);
        self.active_key = Self::join_indices(&self.active_indices);
        self.anchor_index = if !self.active_indices.is_empty() {
            primary_lyric_index(&self.lines, &self.active_indices, position)
        } else if self.interlude_index >= 0 {
            (self.interludes[self.interlude_index as usize].before as isize - 1).max(0)
        } else {
            0
        };

        self.apply_classes(&self.active_indices.clone());
        self.set_interlude_active(self.interlude_index, true);

        self.last_position = Some(position);
        self.last_motion_time_ms = payload.now_ms;

        for idx in 0..self.background_states.len() {
            let active = idx as isize == self.anchor_index && self.active_indices.contains(&idx);
            if let Some(bg) = self.background_states[idx].as_mut() {
                bg.is_active = active;
                bg.slide.jump(if active { 0.0 } else { bg.hidden_target });
                bg.scale.jump(if active { 1.0 } else { BACKGROUND_INACTIVE_SCALE });
                bg.opacity.jump(if active { 0.3 } else { 0.0 });
            }
            self.render_background_state(idx, true);
        }

        self.update_targets(
            self.anchor_index,
            UpdateTargetsOptions {
                initial: true,
                interlude: self.interlude_index,
                ..Default::default()
            },
        );
        for state in &mut self.line_states {
            let t = state.y.target;
            state.y.jump(t);
        }
        for state in &mut self.interludes {
            let t = state.y.target;
            state.y.jump(t);
        }
        self.sync_line_scales(true);
        for i in 0..self.line_states.len() {
            let op = self.target_opacity_for_line(i);
            let wop = self.target_word_opacity_for_line(i);
            let bl = self.target_blur_for_line(i);
            let st = &mut self.line_states[i];
            st.opacity.jump(op);
            st.opacity_from = op;
            st.word_opacity.jump(wop);
            st.word_opacity_from = wop;
            st.blur.jump(bl);
        }
        self.step_motion(payload.now_ms, true);
        self.sync_completed_lines(position, false);
        let sounding = active_indices_at(&self.effective_starts, &self.sung_ends, position);
        self.update_fill(position, &sounding);
        let actives = self.active_indices.clone();
        self.update_word_motion(position, &actives);
        self.update_background_word_motion(position, &actives);
        self.update_interlude_dots(position);

        let assembled = AssembledPayload {
            has_word_timing: self.has_word_timing,
            lines: assembled_lines,
            interludes: assembled_interludes,
        };
        serde_json::to_string(&assembled).ok()
    }

    pub fn set_layout_metrics_json(&mut self, json: &str, preserve_delay: bool) -> Option<String> {
        let payload: LayoutMetricsPayload = serde_json::from_str(json).ok()?;
        self.viewport_height = payload.viewport_height.max(1.0);
        self.anchor_ratio = if payload.anchor_ratio.is_finite() && payload.anchor_ratio > 0.0 {
            payload.anchor_ratio
        } else {
            DEFAULT_ANCHOR_RATIO
        };
        self.anchor_alignment = payload.anchor_alignment.clamp(0.0, 1.0);
        self.anchor_padding = if payload.anchor_padding.is_finite() {
            payload.anchor_padding
        } else {
            0.0
        };
        if payload.row_gap.is_finite() && payload.row_gap >= 0.0 {
            self.row_gap = payload.row_gap;
        }
        if payload.interlude_active_height.is_finite() && payload.interlude_active_height > 0.0 {
            self.interlude_active_height = payload.interlude_active_height;
        }
        self.metrics_gen = self.metrics_gen.wrapping_add(1);

        let metrics_gen = self.metrics_gen;
        for (i, m) in payload.lines.into_iter().enumerate() {
            if let Some(st) = self.line_states.get_mut(i) {
                st.offset_top = m.offset_top;
                st.offset_height = m.offset_height;
                st.offset_width = m.offset_width;
                st.main_top_rel = m.main_top_rel;
                st.main_height = if m.main_height > 0.0 {
                    m.main_height
                } else {
                    m.offset_height
                };
            }
            if let Some(Some(bg)) = self.background_states.get_mut(i) {
                bg.height = m.bg_inner_height;
                bg.parent_height = if m.main_height > 0.0 {
                    m.main_height
                } else {
                    m.offset_height
                };
                let next_hidden =
                    background_hidden_offset(bg.is_before, bg.height, bg.parent_height);
                if !bg.is_active && (bg.hidden_target - next_hidden).abs() > 0.01 {
                    if !bg.slide.is_moving() {
                        bg.slide.jump(next_hidden);
                    } else {
                        bg.slide.retarget(next_hidden);
                    }
                    bg.travel_ref = next_hidden;
                }
                bg.hidden_target = next_hidden;
            }
            if let Some(fg) = m.fill_geo {
                let count = self.lines.get(i).map(|l| l.words.len()).unwrap_or(0);
                self.fill_geos
                    .insert(i, FillGeometry::from_input(metrics_gen, count, fg));
            }
            if let Some(bfg) = m.bg_fill_geo {
                let count = self
                    .lines
                    .get(i)
                    .map(|l| l.background_words.len())
                    .unwrap_or(0);
                self.background_fill_geos
                    .insert(i, FillGeometry::from_input(metrics_gen, count, bfg));
            }
            if let Some(pfg) = m.pron_fill_geo {
                let count = self
                    .pronunciation_chunk_words
                    .get(i)
                    .map(|v| v.len())
                    .unwrap_or(0);
                self.pronunciation_fill_geos
                    .insert(i, FillGeometry::from_input(metrics_gen, count, pfg));
            }
            if let Some(plans) = self.word_motions.get_mut(i) {
                for (wi, adv) in m.avg_char_advances.into_iter().enumerate() {
                    if let Some(wp) = plans.get_mut(wi) {
                        wp.avg_advance = adv;
                    }
                }
            }
        }

        for (i, im) in payload.interludes.into_iter().enumerate() {
            if let Some(inter) = self.interludes.get_mut(i) {
                inter.offset_top = im.offset_top;
                inter.offset_height = im.offset_height;
            }
        }

        for i in 0..self.background_states.len() {
            if self.background_states[i].is_some() {
                self.render_background_state(i, true);
            }
        }

        if !self.line_states.is_empty() && self.anchor_index >= 0 {
            let is_initial = !self.has_layout_metrics;
            self.has_layout_metrics = true;
            self.update_targets(
                self.anchor_index,
                UpdateTargetsOptions {
                    initial: is_initial,
                    stagger: Some(false),
                    interlude: self.interlude_index,
                    preserve_delay: preserve_delay && !is_initial,
                    ..Default::default()
                },
            );
            if is_initial {
                for st in &mut self.line_states {
                    let t = st.y.target;
                    st.y.jump(t);
                }
                for st in &mut self.interludes {
                    let t = st.y.target;
                    st.y.jump(t);
                }
            }
            if let Some(pos) = self.last_position {
                let sounding = if self.interlude_index >= 0 {
                    Vec::new()
                } else {
                    active_indices_at(&self.effective_starts, &self.sung_ends, pos)
                };
                self.update_fill(pos, &sounding);
                let actives = self.active_indices.clone();
                self.update_word_motion(pos, &actives);
                self.update_background_word_motion(pos, &actives);
                self.update_interlude_dots(pos);
            }
            for i in 0..self.line_states.len() {
                self.render_line_position(i, true);
            }
            for i in 0..self.interludes.len() {
                self.render_interlude_position(i, true);
            }
        }

        self.serialize_frame()
    }

    fn rebuild_timeline(&mut self) {
        self.timeline_reduced_motion = self.reduce_motion;
        self.boundary_ends = boundary_ends_for(&self.lines);
        self.sung_ends = sung_ends_for(&self.lines, &self.boundary_ends);
        self.effective_starts = effective_starts_for(&self.lines, MAX_END_TIME_OFFSET);
        self.fill_accelerations = (0..self.lines.len())
            .map(|index| {
                let line = &self.lines[index];
                if !self.accelerate_fill || self.timeline_reduced_motion || line.words.is_empty() {
                    return None;
                }
                let win = fill_acceleration_window_for(
                    &self.lines,
                    &self.sung_ends,
                    index,
                    &line.words,
                )?;
                let next_time = self
                    .lines
                    .get(index + 1)
                    .map(|l| l.time)
                    .unwrap_or(f64::INFINITY);
                if line_fill_done(line, 0.0) <= win.start || win.end >= next_time {
                    return None;
                }
                Some(win)
            })
            .collect();

        for index in 0..self.fill_accelerations.len() {
            if let Some(win) = self.fill_accelerations[index] {
                if let Some(next_start) = self.effective_starts.get_mut(index + 1) {
                    *next_start = win.end;
                }
            }
        }
        self.focus_ends = focus_ends_for(&self.lines, &self.boundary_ends, &self.effective_starts);
    }

    pub fn update(
        &mut self,
        raw_position_sec: f64,
        duration_sec: f64,
        playing: bool,
        now_ms: f64,
    ) -> Option<String> {
        if self.lines.is_empty() {
            return self.serialize_frame();
        }
        let position = raw_position_sec + self.user_offset_ms / 1000.0;
        self.duration = duration_sec;

        if self.timeline_reduced_motion != self.reduce_motion {
            self.rebuild_timeline();
        }

        self.playing = playing;

        let seek = self
            .last_position
            .is_some_and(|lp| (position - lp).abs() > 1.0);
        let interlude = self.interlude_at(position);
        let actives = if interlude >= 0 {
            Vec::new()
        } else {
            active_indices_at(&self.effective_starts, &self.focus_ends, position)
        };
        let sounding = if interlude >= 0 {
            Vec::new()
        } else {
            active_indices_at(&self.effective_starts, &self.sung_ends, position)
        };
        let active = actives.last().copied().map(|i| i as isize).unwrap_or(-1);
        let active_key = Self::join_indices(&actives);
        let anchor = if !actives.is_empty() {
            primary_lyric_index(&self.lines, &actives, position)
        } else if interlude >= 0 {
            (self.interludes[interlude as usize].before as isize - 1).max(0)
        } else {
            0
        };

        let changed = active_key != self.active_key
            || interlude != self.interlude_index
            || anchor != self.anchor_index;

        if changed {
            let continuing_overlap = !seek
                && interlude < 0
                && self.interlude_index < 0
                && anchor > self.anchor_index
                && active == self.active_index
                && self.anchor_index >= 0
                && anchor >= 0
                && self.active_indices.contains(&(self.anchor_index as usize))
                && self.active_indices.contains(&(anchor as usize))
                && !self
                    .lines
                    .get(self.anchor_index as usize)
                    .is_some_and(|l| l.is_background || l.is_credit)
                && !self
                    .lines
                    .get(anchor as usize)
                    .is_some_and(|l| l.is_background || l.is_credit);

            let previous_interlude = self.interlude_index;
            self.set_interlude_active(previous_interlude, false);
            self.set_interlude_active(interlude, true);
            self.active_index = active;
            self.active_indices = actives.clone();
            self.active_key = active_key;
            self.interlude_index = interlude;
            self.anchor_index = anchor;
            self.sync_completed_lines(position, !seek);
            self.apply_classes(&actives);
            self.sync_background_targets(&actives, seek, interlude);
            self.update_targets(
                self.anchor_index,
                UpdateTargetsOptions {
                    seek,
                    position: Some(position),
                    interlude,
                    hold_view: self.is_scrolling,
                    stagger: if continuing_overlap || self.is_scrolling {
                        Some(false)
                    } else {
                        None
                    },
                    ..Default::default()
                },
            );
        }

        self.sync_completed_lines(position, !seek);
        self.update_fill(position, &sounding);
        self.update_word_motion(position, &actives);
        self.update_background_word_motion(position, &actives);
        self.update_interlude_dots(position);
        self.step_motion(now_ms, false);
        self.last_position = Some(position);

        self.serialize_frame()
    }

    pub fn set_readability(&mut self, hovered: bool, immediate: bool) {
        let target = if hovered && self.interaction_enabled {
            1.0
        } else {
            0.0
        };
        self.readability.move_to(target);
        if immediate || self.reduce_motion {
            self.readability.jump(target);
        }
        for state in &mut self.line_states {
            state.hover_blur.move_to(target);
            if immediate || self.reduce_motion {
                state.hover_blur.jump(target);
            }
        }
    }

    fn can_hover_line(&self, index: isize) -> bool {
        if index < 0 || !self.interaction_enabled {
            return false;
        }
        let Some(st) = self.line_states.get(index as usize) else {
            return false;
        };
        !(self.fade_completed && st.is_completed && !self.is_scrolling)
    }

    pub fn can_seek_line(&self, index: isize) -> bool {
        if !self.can_hover_line(index) {
            return false;
        }
        let Some(line) = self.lines.get(index as usize) else {
            return false;
        };
        !line.is_credit && line.time.is_finite()
    }

    pub fn set_line_hover(&mut self, index: isize, immediate: bool) {
        self.hover_index = if self.can_hover_line(index) {
            index
        } else {
            -1
        };
        for i in 0..self.line_states.len() {
            let hovered = i as isize == self.hover_index;
            let show_plate = hovered && self.can_seek_line(i as isize);
            let target = if show_plate { 1.0 } else { 0.0 };
            let st = &mut self.line_states[i];
            st.is_hovered = hovered;
            st.hover.inner.move_to(target, 0.0);
            if immediate || self.reduce_motion {
                st.hover.inner.jump(target);
            }
        }
    }

    pub fn press_line(&mut self, index: isize) {
        if !self.can_seek_line(index) {
            return;
        }
        self.release_line_press(true, false);
        self.pressed_index = index;
        self.set_line_hover(index, false);
        if let Some(st) = self.line_states.get_mut(index as usize) {
            st.press.inner.configure_params(SpringParams::press());
            st.press.inner.move_to(0.95, 0.0);
            if self.reduce_motion {
                st.press.inner.jump(1.0);
            }
        }
    }

    pub fn clear_line_hover_if(&mut self, index: isize, immediate: bool) {
        if self.hover_index == index {
            self.set_line_hover(-1, immediate);
        }
    }

    pub fn release_line_press_if(&mut self, index: isize, cancelled: bool, immediate: bool) {
        if self.pressed_index == index {
            self.release_line_press(cancelled, immediate);
        }
    }

    pub fn release_line_press(&mut self, _cancelled: bool, immediate: bool) {
        if self.pressed_index < 0 {
            return;
        }
        let index = self.pressed_index as usize;
        self.pressed_index = -1;
        if let Some(st) = self.line_states.get_mut(index) {
            st.press.inner.configure_params(SpringParams::release());
            st.press.inner.move_to(1.0, 0.0);
            if immediate || self.reduce_motion {
                st.press.inner.jump(1.0);
            }
        }
    }

    pub fn step_interaction_motion(&mut self, now_ms: f64) -> Option<String> {
        let delta = if self.last_interaction_time_ms > 0.0 {
            ((now_ms - self.last_interaction_time_ms) / 1000.0).max(0.0)
        } else {
            0.0
        };
        self.last_interaction_time_ms = now_ms;

        if self.reduce_motion {
            let rt = self.readability.target;
            self.readability.jump(rt);
        } else {
            self.readability.update(delta);
        }

        let pressed_idx = self.pressed_index;
        for (i, st) in self.line_states.iter_mut().enumerate() {
            if self.reduce_motion {
                let ht = st.hover.inner.target;
                st.hover.inner.jump(ht);
                let hbt = st.hover_blur.target;
                st.hover_blur.jump(hbt);
                let pt = if i as isize == pressed_idx {
                    1.0
                } else {
                    st.press.inner.target
                };
                st.press.inner.jump(pt);
            } else {
                st.hover.update(delta);
                st.hover_blur.update(delta);
                st.press.update(delta);
            }
        }

        for i in 0..self.line_states.len() {
            self.render_line_position(i, false);
        }

        self.serialize_frame()
    }

    /// `delta_mode`: 0 = pixels, 1 = lines (16px), 2 = pages (400px).
    pub fn on_wheel(&mut self, delta_y: f64, delta_mode: i32) -> Option<String> {
        if !self.interaction_enabled || self.line_states.is_empty() || self.anchor_index < 0 {
            return None;
        }
        let unit = match delta_mode {
            1 => 16.0,
            2 => 400.0,
            _ => 1.0,
        };
        let delta = delta_y * unit;
        if delta == 0.0 {
            return None;
        }
        let anchor_top = self
            .line_states
            .get(self.anchor_index as usize)
            .map(|s| s.offset_top)
            .unwrap_or(0.0);
        let first_top = self.line_states.first().map(|s| s.offset_top).unwrap_or(0.0);
        let last_top = self.line_states.last().map(|s| s.offset_top).unwrap_or(0.0);
        let up_to = (anchor_top - first_top).max(0.0);
        let down_to = (last_top - anchor_top).max(0.0);
        self.scroll_offset = (self.scroll_offset - delta).clamp(-down_to, up_to);
        self.is_scrolling = true;
        self.update_targets(
            self.anchor_index,
            UpdateTargetsOptions {
                scrolling: true,
                stagger: Some(false),
                interlude: self.interlude_index,
                ..Default::default()
            },
        );
        self.serialize_frame()
    }

    pub fn end_manual_scroll(&mut self) -> Option<String> {
        if !self.is_scrolling {
            return None;
        }
        self.is_scrolling = false;
        self.scroll_offset = 0.0;
        if self.anchor_index >= 0 {
            self.update_targets(
                self.anchor_index,
                UpdateTargetsOptions {
                    seek: true,
                    interlude: self.interlude_index,
                    ..Default::default()
                },
            );
        }
        self.serialize_frame()
    }

    fn join_indices(indices: &[usize]) -> String {
        let mut s = String::new();
        for (i, idx) in indices.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            s.push_str(&idx.to_string());
        }
        s
    }

    fn interlude_at(&self, position: f64) -> isize {
        for (index, inter) in self.interludes.iter().enumerate() {
            if position >= inter.start && position < inter.end {
                return index as isize;
            }
        }
        -1
    }

    fn shift_lines_from(&mut self, start_index: usize, after_interlude: usize, delta: f64) {
        if delta == 0.0 {
            return;
        }
        for line_state in self.line_states.iter_mut().skip(start_index) {
            line_state.y.shift_by(delta);
            line_state.offset_top -= delta;
        }
        for inter in self.interludes.iter_mut().skip(after_interlude + 1) {
            inter.y.shift_by(delta);
            inter.offset_top -= delta;
        }
    }

    fn set_interlude_active(&mut self, index: isize, active: bool) {
        if index < 0 || (index as usize) >= self.interludes.len() {
            return;
        }
        let u = index as usize;
        if self.interludes[u].dom_active == active {
            return;
        }
        let before = self.interludes[u].before;
        let layout_step = self.interlude_active_height + self.row_gap;
        self.interludes[u].dom_active = active;
        self.interludes[u].offset_height = if active {
            self.interlude_active_height
        } else {
            0.0
        };
        if self.has_layout_metrics && before < self.line_states.len() && layout_step > 0.0 {
            // Mirrors `shiftLinesFrom(interlude.before, previousTop - nextLine.offsetTop)`,
            // keeping both following lines and following interludes in sync.
            let delta = if active { -layout_step } else { layout_step };
            self.shift_lines_from(before, u, delta);
        }
    }

    fn target_scale_for_line(&self, index: usize) -> f64 {
        if !self.line_scale
            || self.reduce_motion
            || self.lines.get(index).is_some_and(|l| l.is_credit)
        {
            return 1.0;
        }
        let is_active = self.line_states.get(index).is_some_and(|s| s.is_active);
        if self.lines.get(index).is_some_and(|l| l.is_background) {
            if is_active { 0.7 } else { 0.63 }
        } else if is_active {
            1.0
        } else {
            0.98
        }
    }

    fn target_opacity_for_line(&self, index: usize) -> f64 {
        let line = self.lines.get(index);
        let (alpha_active, alpha_inactive) = if self.enhanced_line_contrast {
            (ENHANCED_LINE_ALPHA_ACTIVE, ENHANCED_LINE_ALPHA_INACTIVE)
        } else {
            (MUSIC_LINE_ALPHA_ACTIVE, MUSIC_LINE_ALPHA_INACTIVE)
        };
        let is_active = self.line_states.get(index).is_some_and(|s| s.is_active);
        if self.is_scrolling {
            return if is_active { alpha_active } else { 0.5 };
        }
        if line.is_some_and(|l| l.is_background) {
            return if is_active { 0.3 } else { 0.175 };
        }
        if line.is_some_and(|l| l.is_credit) {
            return if is_active { alpha_active } else { 0.55 };
        }
        if self.fade_completed && self.completed_indices.contains(&index) {
            return alpha_active;
        }
        if is_active {
            alpha_active
        } else {
            alpha_inactive
        }
    }

    fn target_word_opacity_for_line(&self, index: usize) -> f64 {
        let opacity = self.target_opacity_for_line(index);
        let has_words = self.lines.get(index).is_some_and(|l| !l.words.is_empty());
        let is_active = self.line_states.get(index).is_some_and(|s| s.is_active);
        if has_words && is_active {
            let upcoming = if self.enhanced_line_contrast {
                ENHANCED_LINE_ALPHA_UPCOMING
            } else {
                MUSIC_LINE_ALPHA_UPCOMING
            };
            opacity.min(upcoming)
        } else {
            opacity
        }
    }

    fn target_blur_for_line(&self, index: usize) -> f64 {
        if self.is_scrolling {
            return 0.0;
        }
        self.target_blurs.get(index).copied().unwrap_or(0.0)
    }

    fn dynamic_line_spring(
        &self,
        active_index: isize,
        interlude_index: isize,
        seek: bool,
    ) -> SpringParams {
        if seek || interlude_index >= 0 || !self.has_word_timing {
            return SpringParams::seek();
        }
        if active_index < 0 {
            return line_spring_params(0.0);
        }
        let ai = active_index as usize;
        let current = self.lines.get(ai);
        let prev_end = if ai > 0 {
            self.lines.get(ai - 1).map(|prev| {
                let fb = self.sung_ends.get(ai - 1).copied().unwrap_or(prev.time);
                line_end_time(Some(prev), fb)
            })
        } else {
            None
        };
        let interval = match (current, prev_end) {
            (Some(cur), Some(pe)) if pe.is_finite() => (cur.time - pe) * 1000.0,
            _ => 0.0,
        };
        line_spring_params(interval)
    }

    fn sync_line_scales(&mut self, instant: bool) {
        let params = self.dynamic_line_spring(self.anchor_index, self.interlude_index, false);
        for index in 0..self.line_states.len() {
            let target = self.target_scale_for_line(index);
            if instant {
                self.line_states[index].scale.configure_params(params);
                self.line_states[index].scale.jump(target);
                continue;
            }
            let pending = self.line_states[index]
                .scale
                .queued_target
                .unwrap_or(self.line_states[index].scale.target);
            if (pending - target).abs() <= 0.01 {
                continue;
            }
            let scale_params = if self.lines.get(index).is_some_and(|l| l.is_background) {
                if self.line_states[index].is_active {
                    SpringParams::active_scale()
                } else {
                    SpringParams::inactive_scale()
                }
            } else {
                params
            };
            self.line_states[index].scale.configure_params(scale_params);
            self.line_states[index].scale.move_to(target, 0.0);
        }
    }

    fn apply_classes(&mut self, active: &[usize]) {
        let sung: HashSet<usize> = active.iter().copied().collect();
        let first = active
            .first()
            .copied()
            .unwrap_or_else(|| self.anchor_index.max(0) as usize);
        let last = active.last().copied().unwrap_or(first);
        let credit_index = self.lines.iter().position(|l| l.is_credit);
        let credits_active = active
            .iter()
            .any(|&idx| self.lines.get(idx).is_some_and(|l| l.is_credit));
        let credit_blur = if credits_active {
            0.0
        } else if let Some(ci) = credit_index {
            let credit_dist = if ci < first {
                first - ci + 1
            } else {
                ci.abs_diff(last)
            };
            ((credit_dist as f64 + 0.75) * 1.25).min(6.0)
        } else {
            0.0
        };

        self.target_blurs = vec![0.0; self.line_states.len()];
        for index in 0..self.line_states.len() {
            let is_sung = sung.contains(&index);
            let distance = if is_sung {
                0usize
            } else if index < first {
                first - index + 1
            } else {
                index.abs_diff(last)
            };
            let st = &mut self.line_states[index];
            st.is_active = is_sung;
            st.is_near = !is_sung && distance == 1;
            st.is_far = !is_sung && distance != 1;
            let level = (distance as f64 + 0.75) * 1.25;
            let blur = if self.lines[index].is_credit {
                credit_blur
            } else if is_sung {
                0.0
            } else {
                level.min(6.0)
            };
            self.target_blurs[index] = blur;
            if self.reduce_motion {
                self.reset_background_word_motion(index);
            }
        }
    }

    fn sync_completed_lines(&mut self, position: f64, animate: bool) {
        if !self.fade_completed && self.completed_indices.is_empty() {
            return;
        }
        if self.completed_position == Some(position) && self.anchor_index == self.completed_anchor {
            return;
        }
        self.completed_position = Some(position);
        self.completed_anchor = self.anchor_index;

        for index in 0..self.lines.len() {
            let tail = self.fill_tails.get(&index).copied().unwrap_or(0.0);
            let finish_at = self.sung_ends[index].max(tail);
            let completed = self.fade_completed
                && !self.lines[index].is_credit
                && (index as isize) < self.anchor_index
                && position >= finish_at;
            if completed == self.completed_indices.contains(&index) {
                continue;
            }
            if completed {
                let from = if animate {
                    let op = self.line_states[index].last_opacity;
                    if op.is_finite() { op } else { 0.85 }
                } else {
                    0.0
                };
                self.line_states[index].completed_opacity = from;
                if from > 0.0 {
                    self.completed_fades.insert(
                        index,
                        CompletedFade {
                            from,
                            opacity: from,
                            start_y: 0.0,
                            target_y: 0.0,
                            progress: 0.0,
                            bound: false,
                        },
                    );
                    self.bind_completed_fade(index);
                }
                self.line_states[index].is_completed = true;
                self.completed_indices.insert(index);
                self.line_states[index].is_hovered = false;
                if self.hover_index == index as isize {
                    self.set_line_hover(-1, true);
                }
            } else {
                self.completed_fades.remove(&index);
                self.line_states[index].completed_opacity = 1.0;
                self.line_states[index].is_completed = false;
                self.completed_indices.remove(&index);
            }
        }
    }

    fn bind_completed_fade(&mut self, index: usize) {
        let Some(fade) = self.completed_fades.get_mut(&index) else {
            return;
        };
        let spring = &self.line_states[index].y;
        let target = spring.queued_target.unwrap_or(spring.target);
        if fade.bound && fade.target_y == target {
            return;
        }
        fade.from = fade.opacity;
        fade.start_y = spring.value;
        fade.target_y = target;
        fade.progress = 0.0;
        fade.bound = true;
    }

    fn step_completed_fades(&mut self) {
        let mut finished = Vec::new();
        for (&index, fade) in &mut self.completed_fades {
            let spring = &self.line_states[index].y;
            let distance = fade.target_y - fade.start_y;
            let progress = if distance.abs() < 0.001 {
                1.0
            } else {
                clamp01((spring.value - fade.start_y) / distance)
            };
            fade.progress = fade.progress.max(progress);
            fade.opacity = fade.from * (1.0 - fade.progress);
            self.line_states[index].completed_opacity = (fade.opacity * 10000.0).round() / 10000.0;
            if fade.progress == 1.0 {
                finished.push(index);
            }
        }
        for idx in finished {
            self.completed_fades.remove(&idx);
        }
    }

    fn sync_background_targets(&mut self, actives: &[usize], seek: bool, interlude: isize) {
        let owner = if self.anchor_index >= 0 && actives.contains(&(self.anchor_index as usize)) {
            self.anchor_index
        } else {
            -1
        };
        let slide_params = self.dynamic_line_spring(self.anchor_index, interlude, seek);
        let reduce_motion = self.reduce_motion;
        for index in 0..self.background_states.len() {
            let Some(state) = self.background_states[index].as_mut() else {
                continue;
            };
            let was_active = state.is_active;
            state.is_active = index as isize == owner;
            if state.is_active == was_active {
                continue;
            }
            let scale_opacity_params = if state.is_active {
                SpringParams::active_scale()
            } else {
                SpringParams::inactive_scale()
            };
            state.slide.configure_params(slide_params);
            state.scale.configure_params(scale_opacity_params);
            state.opacity.configure_params(scale_opacity_params);
            if state.is_active {
                let just_appearing =
                    !reduce_motion && state.opacity.value < BACKGROUND_VISIBILITY_CUTOFF;
                if just_appearing {
                    let appear_offset = background_appear_offset(
                        state.is_before,
                        state.height,
                        state.parent_height,
                    );
                    state.slide.jump(appear_offset);
                    state.travel_ref = appear_offset;
                }
                state.slide.move_to(0.0, 0.0);
                state.scale.move_to(1.0, 0.0);
                state.opacity.move_to(0.3, 0.0);
                state.last_hidden = false;
            } else {
                state.travel_ref = state.hidden_target;
                state.slide.move_to(state.hidden_target, 0.0);
                state.scale.move_to(BACKGROUND_INACTIVE_SCALE, 0.0);
                state.opacity.move_to(0.0, 0.0);
            }
        }
    }

    fn sync_background_layout(&mut self, retarget: bool) {
        // In QML's absolute-positioned lyricsTrack (unlike a CSS flex column),
        // expanding line j's background slot does NOT push lines i > j down
        // automatically. Only a line's own `is_before` slot shifts its own
        // mainTextContainer downward inside its Column by `current`.
        let n = self.line_states.len();
        let mut target_heights = Vec::with_capacity(n + 1);
        target_heights.push(0.0_f64);

        for index in 0..n {
            let bg = self.background_states[index].as_ref();
            let current = bg.map(|b| b.layout_height).unwrap_or(0.0);
            let target = bg.map(|b| if b.is_active { b.height } else { 0.0 }).unwrap_or(0.0);
            let is_before = bg.is_some_and(|b| b.is_before);
            let cur_self_before = if is_before { current } else { 0.0 };
            let tgt_h = target_heights[index] + if is_before { target } else { 0.0 };
            let st = &mut self.line_states[index];
            if retarget {
                let shift = st.background_target_height - tgt_h;
                if shift != 0.0 {
                    st.y.shift_by(shift);
                }
                st.background_target_height = tgt_h;
            }
            st.background_offset = st.background_target_height - cur_self_before;
            target_heights.push(target_heights[index] + target);
        }

        for inter in &mut self.interludes {
            let before = inter.before.min(n);
            let tgt_h = target_heights[before];
            if retarget {
                let shift = inter.background_target_height - tgt_h;
                if shift != 0.0 {
                    inter.y.shift_by(shift);
                }
                inter.background_target_height = tgt_h;
            }
            inter.background_offset = inter.background_target_height;
        }
    }

    fn update_targets(&mut self, active: isize, options: UpdateTargetsOptions) {
        let interlude = options.interlude;
        let has_focus = if interlude >= 0 {
            (interlude as usize) < self.interludes.len()
        } else {
            active >= 0 && (active as usize) < self.line_states.len()
        };
        if !has_focus {
            return;
        }

        self.sync_background_layout(true);

        let (anchor_offset, focus_bg_offset) = if interlude >= 0 {
            let is = &self.interludes[interlude as usize];
            (
                is.offset_top + is.offset_height * self.anchor_alignment,
                is.background_target_height,
            )
        } else {
            let ls = &self.line_states[active as usize];
            (
                ls.offset_top + ls.main_height * self.anchor_alignment,
                ls.background_target_height,
            )
        };

        let base = self.viewport_height * self.anchor_ratio + self.anchor_padding
            - anchor_offset
            - focus_bg_offset;

        if options.hold_view && !self.line_states.is_empty() {
            self.scroll_offset = self.line_states[0].y.target - base;
        }
        let target = base + self.scroll_offset;

        let base_params = self.dynamic_line_spring(active, interlude, options.seek);
        let mut urgent_time_left = f64::INFINITY;
        let mut urgent_movement = false;
        if !options.seek
            && !options.initial
            && !options.scrolling
            && !options.preserve_delay
            && !self.reduce_motion
            && interlude < 0
        {
            if let Some(pos) = options.position {
                if pos.is_finite() {
                    let urgent_idx = if self.active_index >= 0 {
                        self.active_index as usize
                    } else {
                        active.max(0) as usize
                    };
                    if let Some(urgent_line) = self.lines.get(urgent_idx) {
                        if !urgent_line.is_background && !urgent_line.is_credit {
                            let urgent_end =
                                line_end_time(Some(urgent_line), self.sung_ends[urgent_idx]);
                            if urgent_end.is_finite() {
                                urgent_time_left = urgent_end - 0.5 - pos;
                                urgent_movement =
                                    !urgent_line.words.is_empty() && urgent_time_left < 0.4;
                            }
                        }
                    }
                }
            }
        }

        let dynamic_params = compress_spring_params(base_params, urgent_time_left);
        let scale_params = dynamic_params;
        let opacity_params: Option<SpringParams> = if options.seek {
            Some(SpringParams::seek())
        } else if urgent_time_left < 0.4 {
            Some(SpringParams::urgent_opacity())
        } else if dynamic_params != base_params {
            Some(dynamic_params)
        } else {
            None
        };
        let params = if options.scrolling {
            SpringParams::scroll()
        } else {
            dynamic_params
        };

        let prev_target = self
            .line_states
            .first()
            .map(|s| s.y.target)
            .unwrap_or(target);
        let stagger = !self.reduce_motion
            && !urgent_movement
            && interlude < 0
            && !options.initial
            && !options.scrolling
            && options.stagger != Some(false);
        let reverse_stagger = stagger && options.seek && target > prev_target + 1.0;
        let viewport_height = if reverse_stagger {
            self.viewport_height
        } else {
            0.0
        };
        let mut delay = 0.0_f64;
        let base_delay = if stagger { LINE_DELAY } else { 0.0 };

        let count = self.line_states.len();
        for step in 0..count {
            let index = if reverse_stagger {
                count - 1 - step
            } else {
                step
            };
            let scale_target = self.target_scale_for_line(index);
            let opacity_target = self.target_opacity_for_line(index);
            let word_opacity_target = self.target_word_opacity_for_line(index);
            let blur_target = self.target_blur_for_line(index);
            let timed = !self.lines[index].words.is_empty();
            let is_bg_line = self.lines[index].is_background;

            {
                let state = &mut self.line_states[index];
                if !options.preserve_delay {
                    state.y.configure_params(params);
                }
                if options.preserve_delay {
                    state.y.retarget(target);
                    state.scale.retarget(scale_target);
                } else {
                    state.y.move_to(target, delay);
                    let pending_scale = state.scale.queued_target.unwrap_or(state.scale.target);
                    if (pending_scale - scale_target).abs() > 0.01 {
                        let bg_focus_scale =
                            !options.seek && !options.initial && !options.scrolling && is_bg_line;
                        let line_scale_params = if bg_focus_scale {
                            if state.is_active {
                                SpringParams::active_scale()
                            } else {
                                SpringParams::inactive_scale()
                            }
                        } else {
                            scale_params
                        };
                        state.scale.configure_params(line_scale_params);
                        state
                            .scale
                            .move_to(scale_target, if options.seek { 0.0 } else { delay });
                    }
                }

                if (state.opacity.target - opacity_target).abs() > 0.0001 {
                    let lo = state.opacity_from.min(state.opacity.target);
                    let hi = state.opacity_from.max(state.opacity.target);
                    state.opacity_from = state.opacity.value.clamp(lo, hi);
                    if timed && !options.preserve_delay {
                        if let Some(op_p) = opacity_params {
                            state.opacity.configure_params(op_p);
                        }
                    }
                    if !self.line_fade_transition || self.reduce_motion || options.initial {
                        state.opacity.jump(opacity_target);
                    } else {
                        state.opacity.move_to(opacity_target, 0.0);
                    }
                }

                if (state.word_opacity.target - word_opacity_target).abs() > 0.0001 {
                    let lo = state.word_opacity_from.min(state.word_opacity.target);
                    let hi = state.word_opacity_from.max(state.word_opacity.target);
                    state.word_opacity_from = state.word_opacity.value.clamp(lo, hi);
                    if timed && !options.preserve_delay {
                        if let Some(op_p) = opacity_params {
                            state.word_opacity.configure_params(op_p);
                        }
                    }
                    if !self.line_fade_transition || self.reduce_motion || options.initial {
                        state.word_opacity.jump(word_opacity_target);
                    } else {
                        state.word_opacity.move_to(word_opacity_target, 0.0);
                    }
                }

                state.blur.move_to(blur_target);
            }

            if stagger {
                let state = &self.line_states[index];
                let line_top = state.offset_top + target + state.background_offset;
                if reverse_stagger {
                    if line_top <= viewport_height {
                        delay += base_delay;
                    }
                } else {
                    let bottom_correction = self.background_states[index]
                        .as_ref()
                        .filter(|bg| !bg.is_before)
                        .map(|bg| {
                            (if bg.is_active { bg.height } else { 0.0 }) - bg.layout_height
                        })
                        .unwrap_or(0.0);
                    let line_bottom = line_top + state.offset_height + bottom_correction;
                    if line_bottom >= 0.0 {
                        delay += base_delay;
                    }
                }
            }

            self.bind_completed_fade(index);
        }

        for inter in &mut self.interludes {
            if options.preserve_delay {
                inter.y.retarget(target);
            } else {
                inter.y.configure_params(params);
                inter.y.move_to(target, 0.0);
            }
        }
    }

    fn render_background_state(&mut self, index: usize, force: bool) {
        let mut need_reset_motion = false;
        if let Some(Some(state)) = self.background_states.get_mut(index) {
            let ref_val = if state.travel_ref.abs() > 0.0001 {
                state.travel_ref
            } else {
                state.hidden_target
            };
            let progress = if ref_val.abs() > 0.0001 {
                clamp01(1.0 - state.slide.value / ref_val)
            } else if state.is_active {
                1.0
            } else {
                0.0
            };
            let height = (state.height * progress * 100.0).round() / 100.0;
            state.layout_height = height;
            let slide = (state.slide.value * 10000.0).round() / 10000.0;
            let scale = (state.scale.value * 10000.0).round() / 10000.0;
            let opacity = clamp01(state.opacity.value / 0.3) * 0.3;
            state.rendered_opacity = opacity;
            let slot_compensation = if state.is_before {
                height - state.height
            } else {
                0.0
            };
            state.translate_y = slot_compensation + slide;
            state.rendered_scale = scale;

            let hidden = !state.is_active
                && (opacity < BACKGROUND_VISIBILITY_CUTOFF || scale < 0.01);
            if hidden && !state.last_hidden {
                need_reset_motion = true;
            }
            if force || hidden != state.last_hidden {
                state.last_hidden = hidden;
            }
        }
        if need_reset_motion {
            self.reset_background_word_motion(index);
        }
    }

    fn step_motion(&mut self, now_ms: f64, force: bool) {
        if self.line_states.is_empty() {
            return;
        }
        let delta = if self.last_motion_time_ms > 0.0 {
            ((now_ms - self.last_motion_time_ms) / 1000.0).max(0.0)
        } else {
            0.0
        };
        self.last_motion_time_ms = now_ms;

        let fade_keys: Vec<usize> = self.completed_fades.keys().copied().collect();
        for idx in fade_keys {
            self.bind_completed_fade(idx);
        }

        let instant = self.reduce_motion;
        for i in 0..self.background_states.len() {
            if let Some(state) = self.background_states[i].as_mut() {
                if instant {
                    let st = state.slide.queued_target.unwrap_or(state.slide.target);
                    state.slide.jump(st);
                    let sct = state.scale.target;
                    state.scale.jump(sct);
                    let ot = state.opacity.target;
                    state.opacity.jump(ot);
                } else {
                    state.slide.update(delta);
                    state.scale.update(delta);
                    state.opacity.update(delta);
                }
            }
            if self.background_states[i].is_some() {
                self.render_background_state(i, force);
            }
        }

        self.sync_background_layout(false);

        if instant {
            let rt = self.readability.target;
            self.readability.jump(rt);
        } else {
            self.readability.update(delta);
        }

        let pressed_idx = self.pressed_index;
        for i in 0..self.line_states.len() {
            let state = &mut self.line_states[i];
            if instant {
                let yt = state.y.queued_target.unwrap_or(state.y.target);
                state.y.jump(yt);
                let st = state.scale.queued_target.unwrap_or(state.scale.target);
                state.scale.jump(st);
                let ot = state.opacity.queued_target.unwrap_or(state.opacity.target);
                state.opacity.jump(ot);
                let wot = state.word_opacity.target;
                state.word_opacity.jump(wot);
                let bt = state.blur.target;
                state.blur.jump(bt);
                let ht = state.hover.inner.target;
                state.hover.inner.jump(ht);
                let hbt = state.hover_blur.target;
                state.hover_blur.jump(hbt);
                let pt = if i as isize == pressed_idx {
                    1.0
                } else {
                    state.press.inner.target
                };
                state.press.inner.jump(pt);
            } else {
                state.y.update(delta);
                state.scale.update(delta);
                state.opacity.update(delta);
                state.word_opacity.update(delta);
                state.blur.update(delta);
                state.hover.update(delta);
                state.hover_blur.update(delta);
                state.press.update(delta);
            }
            self.render_line_position(i, force);
        }

        self.step_completed_fades();

        for i in 0..self.interludes.len() {
            if instant {
                let yt = self.interludes[i]
                    .y
                    .queued_target
                    .unwrap_or(self.interludes[i].y.target);
                self.interludes[i].y.jump(yt);
            } else {
                self.interludes[i].y.update(delta);
            }
            self.render_interlude_position(i, force);
        }
    }

    fn render_line_position(&mut self, index: usize, _force: bool) {
        let readability_val = self.readability.value;
        let interaction_enabled = self.interaction_enabled;
        let is_bg = self.lines[index].is_background;
        let state = &mut self.line_states[index];

        let y = ((state.y.value + state.background_offset) * 10000.0).round() / 10000.0;
        let focus_scale = state.scale.value;
        let press = state.press.inner.value;
        let scale = (focus_scale * press * 100000.0).round() / 100000.0;
        let is_right_origin = state.is_rtl != state.is_duet;
        let press_x = if press == 1.0 {
            0.0
        } else {
            state.offset_width
                * 0.5
                * focus_scale
                * (1.0 - press)
                * if is_right_origin { -1.0 } else { 1.0 }
        };
        state.last_y = y;
        state.last_press_x = press_x;
        state.last_scale = scale;

        let alpha_val = |alpha: &SpringValue, from: f64| {
            alpha
                .value
                .clamp(from.min(alpha.target), from.max(alpha.target))
        };
        let mut bright = alpha_val(&state.opacity, state.opacity_from);
        let mut dim = alpha_val(&state.word_opacity, state.word_opacity_from);
        if interaction_enabled && !state.is_active && !is_bg {
            let hover = clamp01(readability_val);
            bright += (HOVER_OPACITY - bright).max(0.0) * hover;
            dim += (HOVER_OPACITY - dim).max(0.0) * hover;
        }
        let opacity = (bright * 10000.0).round() / 10000.0;
        state.last_opacity = opacity;

        let dark_alpha = if bright > 0.001 {
            (clamp01(dim / bright) * 10000.0).round() / 10000.0
        } else {
            1.0
        };
        state.last_dark_alpha = dark_alpha;

        let radius = state.blur.value * (1.0 - clamp01(state.hover_blur.value));
        let blur = if radius <= 0.1 {
            0.0
        } else {
            (radius * 10000.0).round() / 10000.0
        };
        state.last_blur = blur;
    }

    fn render_interlude_position(&mut self, index: usize, _force: bool) {
        let inter = &mut self.interludes[index];
        inter.last_y = ((inter.y.value + inter.background_offset) * 10000.0).round() / 10000.0;
    }

    fn update_fill(&mut self, position: f64, indices: &[usize]) {
        let mut targets: Vec<usize> = indices.to_vec();
        for &k in self.fill_tails.keys() {
            if !targets.contains(&k) {
                targets.push(k);
            }
        }
        for active in targets {
            self.paint_single_line_fill(active, position, false);
            self.paint_single_line_fill(active, position, true);
            self.paint_pronunciation_line_fill(active, position);
            let lead_end = self.fill_geos.get(&active).map(|g| g.fill_end).unwrap_or(0.0);
            let bg_end = self
                .background_fill_geos
                .get(&active)
                .map(|g| g.fill_end)
                .unwrap_or(0.0);
            let pron_end = self
                .pronunciation_fill_geos
                .get(&active)
                .map(|g| g.fill_end)
                .unwrap_or(0.0);
            let end = lead_end.max(bg_end).max(pron_end);
            let headstart = if self.accelerate_fill && !self.reduce_motion {
                ANIMATION_HEADSTART
            } else {
                0.0
            };
            if let Some(line) = self.lines.get(active) {
                if position < end && position >= line.time - headstart {
                    self.fill_tails.insert(active, end);
                } else {
                    self.fill_tails.remove(&active);
                }
            }
        }
    }

    fn paint_pronunciation_line_fill(&mut self, active: usize, position: f64) {
        let Some(pwords) = self.pronunciation_chunk_words.get(active) else {
            return;
        };
        if pwords.is_empty() {
            return;
        }
        let Some(geo) = self.pronunciation_fill_geos.get_mut(&active) else {
            return;
        };
        let frontiers = line_fill_frontiers_for(
            &self.lines,
            &self.sung_ends,
            active,
            geo,
            pwords,
            position,
            self.accelerate_fill,
            self.reduce_motion,
        );
        let Some(plans) = self.pronunciation_word_motions.get_mut(active) else {
            return;
        };
        for (index, plan) in plans.iter_mut().enumerate() {
            let Some(word_run) = geo.word_runs.get(index) else {
                continue;
            };
            let frontier = frontiers.get(word_run.run_index).copied().unwrap_or(0.0);
            let raw_fill = frontier - word_run.offset - geo.fade_width;
            let word_width = geo.widths.get(index).copied().unwrap_or(0.0);
            plan.fade_width = geo.fade_width;
            plan.fill = raw_fill.clamp(-geo.fade_width, word_width);
        }
    }

    fn paint_single_line_fill(&mut self, active: usize, position: f64, is_background: bool) {
        let words = match self.lines.get(active) {
            Some(l) if is_background => &l.background_words,
            Some(l) => &l.words,
            None => return,
        };
        if words.is_empty() {
            return;
        }
        let geo_map = if is_background {
            &mut self.background_fill_geos
        } else {
            &mut self.fill_geos
        };
        let Some(geo) = geo_map.get_mut(&active) else {
            return;
        };
        let frontiers = line_fill_frontiers_for(
            &self.lines,
            &self.sung_ends,
            active,
            geo,
            words,
            position,
            self.accelerate_fill,
            self.reduce_motion,
        );
        let plans = if is_background {
            &mut self.background_word_motions[active]
        } else {
            &mut self.word_motions[active]
        };

        for (index, plan) in plans.iter_mut().enumerate() {
            let Some(word_run) = geo.word_runs.get(index) else {
                continue;
            };
            let frontier = frontiers.get(word_run.run_index).copied().unwrap_or(0.0);
            let raw_fill = frontier - word_run.offset - geo.fade_width;
            let word_width = geo.widths.get(index).copied().unwrap_or(0.0);
            let fill = raw_fill.clamp(-geo.fade_width, word_width);
            plan.fade_width = geo.fade_width;

            if !plan.chars.is_empty() {
                let glyph_widths = geo.char_widths.get(index).and_then(|o| o.as_ref());
                let char_runs = geo.char_runs.get(index).and_then(|o| o.as_ref());
                for (c, ch) in plan.chars.iter_mut().enumerate() {
                    let (cr_idx, cr_off) = char_runs
                        .and_then(|cr| cr.get(c))
                        .map(|r| (r.run_index, r.offset))
                        .unwrap_or((word_run.run_index, word_run.offset));
                    let f = frontiers.get(cr_idx).copied().unwrap_or(0.0);
                    let raw_local = f - cr_off - geo.fade_width;
                    let char_width = glyph_widths
                        .and_then(|gw| gw.get(c).copied())
                        .unwrap_or(word_width);
                    ch.fill = raw_local.clamp(-geo.fade_width, char_width);
                }
            } else {
                plan.fill = fill;
            }
        }
    }

    fn update_word_motion(&mut self, position: f64, indices: &[usize]) {
        let reduce = self.reduce_motion;
        for &active in indices {
            let rise_peak = if self.lines.get(active).is_some_and(|l| l.is_background) {
                BACKGROUND_WORD_RISE_PEAK
            } else {
                WORD_RISE_PEAK
            };
            if let Some(words) = self.word_motions.get_mut(active) {
                Self::update_word_plans(words, position, rise_peak, reduce);
            }
        }
    }

    fn update_background_word_motion(&mut self, position: f64, indices: &[usize]) {
        if self.reduce_motion {
            for index in 0..self.background_word_motions.len() {
                self.reset_background_word_motion(index);
            }
            return;
        }
        for &active in indices {
            if let Some(Some(bg)) = self.background_states.get(active) {
                if !bg.is_active {
                    continue;
                }
            }
            if let Some(words) = self.background_word_motions.get_mut(active) {
                Self::update_word_plans(words, position, BACKGROUND_WORD_RISE_PEAK, false);
            }
        }
    }

    fn reset_background_word_motion(&mut self, index: usize) {
        if let Some(words) = self.background_word_motions.get_mut(index) {
            for w in words.iter_mut() {
                w.dy = 0.0;
                for ch in &mut w.chars {
                    ch.dx = 0.0;
                    ch.dy = 0.0;
                    ch.scale = 1.0;
                    if ch.has_glow {
                        ch.glow_opacity = 0.0;
                    }
                }
            }
        }
    }

    fn update_word_plans(
        words: &mut [WordPlan],
        position: f64,
        rise_peak: f64,
        reduce_motion: bool,
    ) {
        let effective_position = if reduce_motion {
            position
        } else {
            position + ANIMATION_HEADSTART
        };
        for word in words.iter_mut() {
            let elapsed = (effective_position - word.start) * 1000.0;
            let Some(params) = &word.params else {
                let offset = if elapsed <= 0.0 {
                    0.0
                } else {
                    word_rise_offset(elapsed) * (rise_peak / WORD_RISE_PEAK)
                };
                word.dy = offset;
                for ch in &mut word.chars {
                    ch.dy = offset;
                    ch.dx = 0.0;
                    ch.scale = 1.0;
                }
                continue;
            };

            let span_ms = params.span_duration * 1000.0;
            let advance = word.avg_advance;
            let glow_level = if params.glow > 0.0 {
                let t = effective_position - params.start;
                params.glow
                    * (spring_progress(t, params.response)
                        - syllable_spring_progress(t - params.glow_off))
                    .max(0.0)
            } else {
                0.0
            };

            for ch in &mut word.chars {
                let local = elapsed - ch.delay_ms;
                let mut dx = 0.0_f64;
                let mut dy = 0.0_f64;
                let mut scale = 1.0_f64;

                if local >= span_ms {
                    dy = rise_peak;
                } else if local > 0.0 {
                    let time = local / 1000.0;
                    let s0 = spring_progress(time, params.response);
                    let s1 = spring_progress(time - params.hold, params.response2);
                    let s11 = if params.cjk {
                        syllable_spring_progress(time)
                    } else {
                        spring_progress(time, params.response)
                    };
                    let pulse = if params.emphasis > 0.0 && !reduce_motion {
                        (s0 - s1).max(0.0)
                    } else {
                        0.0
                    };
                    scale = if params.scale_delta > 0.0 && pulse > 0.0 {
                        (1.0 + params.scale_delta).powf(pulse)
                    } else {
                        1.0
                    };
                    dy = rise_peak * (s11 + params.lift_extra * pulse);
                    dx = ch.offset * params.scale_delta * pulse * advance;
                }

                ch.dx = dx;
                ch.dy = dy;
                ch.scale = scale;
                if ch.has_glow {
                    ch.glow_opacity = (glow_level * 1000.0).round() / 1000.0;
                }
            }
        }
    }

    fn hide_interlude(inter: &mut InterludeState, position: f64) {
        inter.anim_active = false;
        inter.anchor = None;
        inter.last_position = Some(position);
        inter.group_opacity = 0.0;
        inter.group_scale = 0.0;
        inter.dot_opacities = [0.0, 0.0, 0.0];
    }

    fn update_interlude_dots(&mut self, position: f64) {
        let active_idx = self.interlude_index;
        for (index, inter) in self.interludes.iter_mut().enumerate() {
            if index as isize != active_idx || position < inter.start || position >= inter.end {
                Self::hide_interlude(inter, position);
                continue;
            }
            let was_active = inter.anim_active;
            let last_pos = inter.last_position;
            inter.anim_active = true;
            let seek = last_pos.is_some_and(|lp| (position - lp).abs() > 0.6);
            if !was_active || inter.anchor.is_none() || seek {
                inter.anchor = Some(position);
            }
            inter.last_position = Some(position);

            let anchor = inter.anchor.unwrap_or(position);
            let duration = inter.end - anchor;
            let elapsed = position - anchor;
            if elapsed > duration {
                Self::hide_interlude(inter, position);
                continue;
            }

            let breathe_duration = duration / (duration / 4.5).ceil().max(1.0);
            let mut scale =
                (1.5 * PI - (elapsed / breathe_duration) * 2.0 * PI).sin() / 20.0 + 1.0;
            let mut opacity = 1.0_f64;

            if elapsed < 2.0 {
                scale *= ease_out_expo(elapsed / 2.0);
            }
            if elapsed < 0.5 {
                opacity = 0.0;
            } else if elapsed < 1.0 {
                opacity *= (elapsed - 0.5) / 0.5;
            }

            let remaining = duration - elapsed;
            if remaining < 0.75 {
                scale *= 1.0 - ease_in_out_back((0.75 - remaining) / 0.75 / 2.0);
            }
            if remaining < 0.375 {
                opacity *= clamp01(remaining / 0.375);
            }

            let dots_duration = (duration - 0.75).max(0.0);
            inter.group_scale = scale.max(0.0) * 0.95;
            inter.group_opacity = opacity;

            for dot_idx in 0..3 {
                let fraction = if dots_duration > 0.0 {
                    ((elapsed - (dots_duration / 3.0) * dot_idx as f64) * 3.0) / dots_duration
                        * 0.75
                } else {
                    0.25
                };
                let dot_opacity = if dots_duration > 0.0 {
                    fraction.clamp(0.25, 1.0)
                } else {
                    0.25
                };
                inter.dot_opacities[dot_idx] = clamp01(opacity * dot_opacity);
            }
        }
    }

    pub fn has_active_motion(&self) -> bool {
        if self.readability.is_moving() || !self.completed_fades.is_empty() {
            return true;
        }
        for st in &self.line_states {
            if st.y.is_moving()
                || st.scale.is_moving()
                || st.opacity.is_moving()
                || st.word_opacity.is_moving()
                || st.blur.is_moving()
                || st.hover.is_moving()
                || st.hover_blur.is_moving()
                || st.press.is_moving()
            {
                return true;
            }
        }
        for bg in self.background_states.iter().flatten() {
            if bg.slide.is_moving() || bg.scale.is_moving() || bg.opacity.is_moving() {
                return true;
            }
        }
        for inter in &self.interludes {
            if inter.y.is_moving() {
                return true;
            }
        }
        false
    }

    fn serialize_word_plans(plans: &[WordPlan]) -> Vec<FrameWordState> {
        plans
            .iter()
            .map(|p| FrameWordState {
                fill: p.fill,
                fade_width: p.fade_width,
                dy: p.dy,
                chars: p
                    .chars
                    .iter()
                    .map(|c| FrameCharState {
                        dx: c.dx,
                        dy: c.dy,
                        scale: c.scale,
                        glow: c.glow_opacity,
                        fill: c.fill,
                    })
                    .collect(),
            })
            .collect()
    }

    pub fn serialize_frame(&self) -> Option<String> {
        let lines = self
            .line_states
            .iter()
            .enumerate()
            .map(|(i, st)| {
                let hover_opacity = clamp01(st.hover.inner.value);
                let hover_visible = !(st.hover.inner.value <= 0.001 && st.hover.inner.target == 0.0);
                let bg = self.background_states[i].as_ref().map(|b| FrameBackgroundState {
                    active: b.is_active,
                    hidden: b.last_hidden,
                    layout_height: b.layout_height,
                    translate_y: b.translate_y,
                    scale: b.rendered_scale,
                    opacity: b.rendered_opacity,
                    words: Self::serialize_word_plans(&self.background_word_motions[i]),
                });
                FrameLineState {
                    index: i,
                    active: st.is_active,
                    near: st.is_near,
                    far: st.is_far,
                    completed: st.is_completed,
                    hovered: st.is_hovered,
                    y: if st.last_y.is_finite() {
                        st.offset_top + st.last_y
                    } else {
                        st.offset_top
                    },
                    width: st.offset_width,
                    height: st.offset_height
                        + self.background_states[i]
                            .as_ref()
                            .map(|b| b.layout_height)
                            .unwrap_or(0.0),
                    press_x: st.last_press_x,
                    scale: if st.last_scale.is_finite() {
                        st.last_scale
                    } else {
                        1.0
                    },
                    opacity: if st.last_opacity.is_finite() {
                        st.last_opacity
                    } else {
                        0.175
                    },
                    completed_opacity: st.completed_opacity,
                    dark_alpha: if st.last_dark_alpha.is_finite() {
                        st.last_dark_alpha
                    } else {
                        1.0
                    },
                    blur: if st.last_blur.is_finite() {
                        st.last_blur
                    } else {
                        0.0
                    },
                    hover_opacity,
                    hover_visible,
                    words: Self::serialize_word_plans(&self.word_motions[i]),
                    pron_words: Self::serialize_word_plans(&self.pronunciation_word_motions[i]),
                    background: bg,
                }
            })
            .collect();

        let interludes = self
            .interludes
            .iter()
            .enumerate()
            .map(|(i, inter)| FrameInterludeState {
                index: i,
                before: inter.before,
                active: inter.dom_active,
                y: if inter.last_y.is_finite() {
                    inter.offset_top + inter.last_y
                } else {
                    inter.offset_top
                },
                group_scale: inter.group_scale,
                group_opacity: inter.group_opacity,
                dot_opacities: inter.dot_opacities,
            })
            .collect();

        let payload = FramePayload {
            is_playing: self.playing,
            is_scrolling: self.is_scrolling,
            is_empty: self.lines.is_empty(),
            active_index: self.active_index,
            anchor_index: self.anchor_index,
            interlude_index: self.interlude_index,
            has_active_motion: self.has_active_motion(),
            lines,
            interludes,
        };
        serde_json::to_string(&payload).ok()
    }
}
