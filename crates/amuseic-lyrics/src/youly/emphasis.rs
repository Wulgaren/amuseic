use serde::{Deserialize, Serialize};

use super::constants::{
    EMPHASIS_DRIFT_RESYNC_MS, EMPHASIS_FALL_MAX_MS, EMPHASIS_FRAME_COUNT, EMPHASIS_FRAME_STEPS,
    EMPHASIS_GLOW_MAX_SCALE, EMPHASIS_GLOW_RAMP_DIVISOR, EMPHASIS_LIFT_EM, EMPHASIS_SCALE_GAIN,
    EMPHASIS_SPREAD_EM,
};
use super::easing::spring_progress;
use super::text_utils::js_to_fixed;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EmphasisParams {
    pub delay: f64,
    pub hold: f64,
    pub response: f64,
    pub emphasis: f64,
    pub glow: f64,
    pub span_duration: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EmphasisFrame {
    pub offset: f64,
    pub translate_x_em: f64,
    pub translate_y_val: f64,
    pub scale: f64,
    pub transform_css: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EmphasisSample {
    pub translate_x_em: f64,
    pub translate_y_em: f64,
    pub scale: f64,
    pub glow_opacity: f64,
    pub is_active: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CharEmphasisState {
    pub char_index: usize,
    pub start_delay_ms: f64,
    pub span_duration_ms: f64,
    pub end_ms: f64,
    pub is_active: bool,
    pub is_running: bool,
    pub anim_time_ms: f64,
    pub anchor_wall_ms: f64,
    pub playback_rate: f64,
    pub glow_epoch_ms: f64,
    pub fall_start_anim_ms: Option<f64>,
    pub fall_start_wall_ms: Option<f64>,
    pub fall_remaining_ms: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WordEmphasisRuntime {
    pub word_start_ms: f64,
    pub word_duration_ms: f64,
    pub char_count: usize,
    pub elevation_em: f64,
    pub params: EmphasisParams,
    pub triggered: bool,
    pub deferred_cleanup: bool,
    pub chars: Vec<CharEmphasisState>,
}

impl WordEmphasisRuntime {
    pub fn prepare(
        word_start_ms: f64,
        word_duration_ms: f64,
        char_count: usize,
        elevation_em: f64,
    ) -> Self {
        let duration_sec = (word_duration_ms / 1000.0).max(0.001);
        let params = if char_count > 0 {
            get_emphasis_params(duration_sec, char_count)
        } else {
            EmphasisParams {
                delay: 0.0,
                hold: 0.0,
                response: duration_sec,
                emphasis: 0.0,
                glow: 0.0,
                span_duration: 0.0,
            }
        };
        let span_duration_ms = params.span_duration * 1000.0;
        let mut chars = Vec::with_capacity(char_count);
        for i in 0..char_count {
            let start_delay_ms = (i as f64 + 1.0) * params.delay * 1000.0;
            chars.push(CharEmphasisState {
                char_index: i,
                start_delay_ms,
                span_duration_ms,
                end_ms: span_duration_ms + start_delay_ms,
                is_active: false,
                is_running: false,
                anim_time_ms: 0.0,
                anchor_wall_ms: 0.0,
                playback_rate: 1.0,
                glow_epoch_ms: 0.0,
                fall_start_anim_ms: None,
                fall_start_wall_ms: None,
                fall_remaining_ms: 0.0,
            });
        }
        Self {
            word_start_ms,
            word_duration_ms,
            char_count,
            elevation_em,
            params,
            triggered: false,
            deferred_cleanup: false,
            chars,
        }
    }

    fn live_char_time(c: &CharEmphasisState, now_ms: f64) -> f64 {
        let t = if c.is_running {
            c.anim_time_ms + (now_ms - c.anchor_wall_ms).max(0.0) * c.playback_rate
        } else {
            c.anim_time_ms
        };
        t.clamp(0.0, c.end_ms)
    }

    pub fn trigger(
        &mut self,
        current_time_ms: f64,
        is_playing: bool,
        playback_rate: f64,
        now_ms: f64,
    ) {
        if self.char_count == 0 {
            return;
        }
        let elapsed = current_time_ms - self.word_start_ms;
        if elapsed < 0.0 {
            return;
        }
        let rate = if playback_rate.is_finite() && playback_rate > 0.0 {
            playback_rate
        } else {
            1.0
        };
        self.triggered = true;
        self.deferred_cleanup = false;

        for c in &mut self.chars {
            c.is_active = true;
            c.fall_start_anim_ms = None;
            c.fall_start_wall_ms = None;
            c.fall_remaining_ms = 0.0;
            c.anim_time_ms = elapsed.min(c.end_ms);
            c.anchor_wall_ms = now_ms;
            c.playback_rate = rate;
            c.is_running = is_playing && elapsed < c.end_ms;
            c.glow_epoch_ms = elapsed;
        }
    }

    pub fn sync(
        &mut self,
        current_time_ms: f64,
        is_playing: bool,
        playback_rate: f64,
        now_ms: f64,
    ) {
        if !self.triggered || self.chars.is_empty() {
            return;
        }
        let elapsed = current_time_ms - self.word_start_ms;
        if elapsed < 0.0 {
            return;
        }
        let rate = if playback_rate.is_finite() && playback_rate > 0.0 {
            playback_rate
        } else {
            1.0
        };
        let first = &self.chars[0];
        let target_t = elapsed.min(first.end_ms);
        let cur_t = Self::live_char_time(first, now_ms);
        let should_be_running = is_playing && elapsed < first.end_ms;
        if should_be_running == first.is_running
            && (first.playback_rate - rate).abs() < f64::EPSILON
            && cur_t.is_finite()
            && (cur_t - target_t).abs() <= EMPHASIS_DRIFT_RESYNC_MS
        {
            return;
        }

        for c in &mut self.chars {
            let ct = elapsed.min(c.end_ms);
            c.playback_rate = rate;
            c.anim_time_ms = ct;
            c.anchor_wall_ms = now_ms;
            c.is_running = is_playing && elapsed < c.end_ms;
        }
    }

    pub fn is_running(&self, now_ms: f64) -> bool {
        if !self.triggered {
            return false;
        }
        self.chars.iter().any(|c| {
            let t = Self::live_char_time(c, now_ms);
            c.is_active && t < c.end_ms
        })
    }

    pub fn defer_cleanup_and_start_fall(&mut self, now_ms: f64) {
        if !self.triggered {
            return;
        }
        self.deferred_cleanup = true;
        for c in &mut self.chars {
            let cur = Self::live_char_time(c, now_ms);
            let remaining = c.end_ms - cur;
            if remaining > 0.0 {
                c.fall_start_anim_ms = Some(cur);
                c.fall_start_wall_ms = Some(now_ms);
                c.fall_remaining_ms = remaining;
            }
        }
    }

    pub fn poll_deferred_cleanup(&mut self, now_ms: f64) -> bool {
        if !self.deferred_cleanup {
            return false;
        }
        if !self.is_running(now_ms) {
            self.clear();
            return true;
        }
        false
    }

    pub fn clear(&mut self) {
        self.triggered = false;
        self.deferred_cleanup = false;
        for c in &mut self.chars {
            c.is_active = false;
            c.is_running = false;
            c.anim_time_ms = 0.0;
            c.fall_start_anim_ms = None;
            c.fall_start_wall_ms = None;
            c.fall_remaining_ms = 0.0;
        }
    }

    pub fn eval_char_sample(&self, char_index: usize, now_ms: f64) -> EmphasisSample {
        let Some(c) = self.chars.get(char_index) else {
            return EmphasisSample {
                translate_x_em: 0.0,
                translate_y_em: 0.0,
                scale: 1.0,
                glow_opacity: 0.0,
                is_active: false,
            };
        };
        if !self.triggered || !c.is_active {
            return EmphasisSample {
                translate_x_em: 0.0,
                translate_y_em: 0.0,
                scale: 1.0,
                glow_opacity: 0.0,
                is_active: false,
            };
        }

        let live_elapsed = Self::live_char_time(c, now_ms);
        let mut sample = eval_emphasis_at_elapsed_ms(
            self.word_duration_ms,
            self.char_count,
            char_index,
            live_elapsed,
            self.elevation_em,
        );

        if let (Some(fall_start_anim), Some(fall_start_wall)) =
            (c.fall_start_anim_ms, c.fall_start_wall_ms)
        {
            let elapsed_since_deact = (now_ms - fall_start_wall).max(0.0);
            let fall_em = eval_emphasis_fall_em(
                self.word_duration_ms,
                self.char_count,
                char_index,
                fall_start_anim + elapsed_since_deact,
                elapsed_since_deact,
                self.elevation_em,
            );
            sample.translate_y_em += fall_em;
        }

        sample
    }
}

pub fn get_emphasis_params(duration: f64, count: usize) -> EmphasisParams {
    let count_f = count as f64;
    let delay = ((duration / count_f) * 0.4).min(0.4);
    let hold = (2.0 * duration) / count_f;
    let response = 3.0_f64.min(duration);
    let emphasis = (duration - 1.0).clamp(0.0, 1.0);
    let glow =
        EMPHASIS_GLOW_MAX_SCALE * ((duration - 1.0) / EMPHASIS_GLOW_RAMP_DIVISOR).clamp(0.0, 1.0);
    let span_duration = hold + response * 2.0;
    EmphasisParams {
        delay,
        hold,
        response,
        emphasis,
        glow,
        span_duration,
    }
}

#[inline]
fn eval_emphasis_step(
    frame: usize,
    side: f64,
    params: &EmphasisParams,
    elevation_num: f64,
) -> (f64, f64, f64) {
    let time = (params.span_duration * frame as f64) / EMPHASIS_FRAME_STEPS as f64;
    let rise = if frame == EMPHASIS_FRAME_STEPS {
        1.0
    } else {
        spring_progress(time, params.response)
    };
    let envelope = if frame == EMPHASIS_FRAME_STEPS {
        0.0
    } else {
        rise * (1.0 - spring_progress(time - params.hold, params.response))
    };
    let x = side * EMPHASIS_SPREAD_EM * params.emphasis * envelope;
    let y = elevation_num * rise - EMPHASIS_LIFT_EM * params.emphasis * envelope;
    let scale = 1.0 + EMPHASIS_SCALE_GAIN * params.emphasis * envelope;
    (x, y, scale)
}

pub fn get_emphasis_frames(
    duration: f64,
    count: usize,
    index: usize,
    elevation_num: f64,
    elevation_unit: &str,
) -> Vec<EmphasisFrame> {
    let params = get_emphasis_params(duration, count);
    let half = 1.0_f64.max((count as f64 - 1.0) / 2.0);
    let side = (index as f64 - (count as f64 - 1.0) / 2.0) / half;

    let mut frames = Vec::with_capacity(EMPHASIS_FRAME_COUNT);
    for frame in 0..=EMPHASIS_FRAME_STEPS {
        let (x, y, scale) = eval_emphasis_step(frame, side, &params, elevation_num);

        let transform_css = format!(
            "translate3d({}em, {}{}, 1px) scale({})",
            js_to_fixed(x, 4),
            js_to_fixed(y, 4),
            elevation_unit,
            js_to_fixed(scale, 4)
        );
        frames.push(EmphasisFrame {
            offset: frame as f64 / EMPHASIS_FRAME_STEPS as f64,
            translate_x_em: x,
            translate_y_val: y,
            scale,
            transform_css,
        });
    }
    frames
}

pub fn eval_char_glow(progress: f64, max_glow: f64) -> f64 {
    if max_glow <= 0.0 || progress <= 0.0 || progress >= 1.0 {
        return 0.0;
    }
    let factor = if progress < 0.15 {
        0.8 * (progress / 0.15)
    } else if progress < 0.30 {
        0.8 + 0.2 * ((progress - 0.15) / 0.15)
    } else if progress < 0.60 {
        1.0 - 0.7 * ((progress - 0.30) / 0.30)
    } else {
        0.3 * (1.0 - (progress - 0.60) / 0.40)
    };
    max_glow * factor
}

pub fn eval_emphasis_fall_em_at_snapshot(
    word_duration_ms: f64,
    char_count: usize,
    char_index: usize,
    cur_at_deact_ms: f64,
    elapsed_since_deactivate_ms: f64,
    elevation_em: f64,
) -> f64 {
    if char_count == 0 || elapsed_since_deactivate_ms <= 0.0 {
        return 0.0;
    }
    let duration_sec = (word_duration_ms / 1000.0).max(0.001);
    let params = get_emphasis_params(duration_sec, char_count);
    let start_delay_ms = (char_index as f64 + 1.0) * params.delay * 1000.0;
    let total_end_ms = start_delay_ms + params.span_duration * 1000.0;
    let remaining = (total_end_ms - cur_at_deact_ms).max(0.0);
    if remaining <= 0.0 || elapsed_since_deactivate_ms >= remaining {
        return -elevation_em;
    }
    let fall_ms = EMPHASIS_FALL_MAX_MS.min(remaining);
    let ms = elapsed_since_deactivate_ms.min(remaining);
    let r = (ms / fall_ms).clamp(0.0, 1.0);
    let ramp = r * r * (3.0 - 2.0 * r);
    let t = (cur_at_deact_ms + ms - start_delay_ms) / 1000.0;
    let rise = spring_progress(t, params.response);
    (-elevation_em) * rise * ramp
}

pub fn eval_emphasis_fall_em(
    word_duration_ms: f64,
    char_count: usize,
    char_index: usize,
    elapsed_since_word_ms: f64,
    elapsed_since_deactivate_ms: f64,
    elevation_em: f64,
) -> f64 {
    eval_emphasis_fall_em_at_snapshot(
        word_duration_ms,
        char_count,
        char_index,
        elapsed_since_word_ms - elapsed_since_deactivate_ms,
        elapsed_since_deactivate_ms,
        elevation_em,
    )
}

pub fn eval_emphasis_at_elapsed_ms(
    word_duration_ms: f64,
    char_count: usize,
    char_index: usize,
    elapsed_ms: f64,
    elevation_em: f64,
) -> EmphasisSample {
    if char_count == 0 {
        return EmphasisSample {
            translate_x_em: 0.0,
            translate_y_em: 0.0,
            scale: 1.0,
            glow_opacity: 0.0,
            is_active: false,
        };
    }
    let duration_sec = (word_duration_ms / 1000.0).max(0.001);
    let params = get_emphasis_params(duration_sec, char_count);
    let start_delay_ms = (char_index as f64 + 1.0) * params.delay * 1000.0;
    let span_duration_ms = params.span_duration * 1000.0;

    if elapsed_ms < 0.0 {
        return EmphasisSample {
            translate_x_em: 0.0,
            translate_y_em: 0.0,
            scale: 1.0,
            glow_opacity: 0.0,
            is_active: false,
        };
    }

    let local_ms = elapsed_ms - start_delay_ms;
    let t_norm = if span_duration_ms > 0.0 {
        (local_ms / span_duration_ms).clamp(0.0, 1.0)
    } else {
        1.0
    };

    let half = 1.0_f64.max((char_count as f64 - 1.0) / 2.0);
    let side = (char_index as f64 - (char_count as f64 - 1.0) / 2.0) / half;
    let pos_f = t_norm * EMPHASIS_FRAME_STEPS as f64;
    let idx_lo = (pos_f.floor() as usize).min(EMPHASIS_FRAME_STEPS);
    let idx_hi = (idx_lo + 1).min(EMPHASIS_FRAME_STEPS);
    let frac = pos_f - idx_lo as f64;

    let (ax, ay, asc) = eval_emphasis_step(idx_lo, side, &params, elevation_em);
    let (tx, ty, sc) = if idx_hi == idx_lo || frac == 0.0 {
        (ax, ay, asc)
    } else {
        let (bx, by, bsc) = eval_emphasis_step(idx_hi, side, &params, elevation_em);
        (
            ax + (bx - ax) * frac,
            ay + (by - ay) * frac,
            asc + (bsc - asc) * frac,
        )
    };

    let glow = if params.glow > 0.0 && local_ms >= 0.0 && local_ms <= span_duration_ms {
        eval_char_glow(t_norm, params.glow)
    } else {
        0.0
    };

    EmphasisSample {
        translate_x_em: tx,
        translate_y_em: ty,
        scale: sc,
        glow_opacity: glow,
        is_active: elapsed_ms >= 0.0 && elapsed_ms <= (span_duration_ms + start_delay_ms),
    }
}
