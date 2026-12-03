use std::f64::consts::PI;

use super::constants::*;

#[inline]
pub fn clamp01(value: f64) -> f64 {
    if value < 0.0 {
        0.0
    } else if value > 1.0 {
        1.0
    } else {
        value
    }
}

#[inline]
pub fn ease_out_expo(value: f64) -> f64 {
    if value == 1.0 {
        1.0
    } else {
        1.0 - 2.0_f64.powf(-10.0 * value)
    }
}

#[inline]
pub fn ease_in_out_back(value: f64) -> f64 {
    let c1 = 1.70158_f64;
    let c2 = c1 * 1.525_f64;
    if value < 0.5 {
        ((2.0 * value).powi(2) * ((c2 + 1.0) * 2.0 * value - c2)) / 2.0
    } else {
        ((2.0 * value - 2.0).powi(2) * ((c2 + 1.0) * (value * 2.0 - 2.0) + c2) + 2.0) / 2.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpringParams {
    pub stiffness: f64,
    pub damping: f64,
    pub mass: f64,
}

impl SpringParams {
    pub const fn new(stiffness: f64, damping: f64, mass: f64) -> Self {
        Self {
            stiffness,
            damping,
            mass,
        }
    }

    pub const fn seek() -> Self {
        Self::new(SEEK_SPRING_STIFFNESS, SEEK_SPRING_DAMPING, SEEK_SPRING_MASS)
    }

    pub const fn active_scale() -> Self {
        Self::new(
            ACTIVE_SCALE_SPRING_STIFFNESS,
            ACTIVE_SCALE_SPRING_DAMPING,
            ACTIVE_SCALE_SPRING_MASS,
        )
    }

    pub fn inactive_scale() -> Self {
        let omega = (2.0 * PI) / INACTIVE_SCALE_RESPONSE;
        Self::new(omega * omega, 2.0 * omega, 1.0)
    }

    pub const fn opacity() -> Self {
        Self::new(
            OPACITY_SPRING_STIFFNESS,
            OPACITY_SPRING_DAMPING,
            OPACITY_SPRING_MASS,
        )
    }

    pub fn urgent_opacity() -> Self {
        let omega = SETTLE_LOG_1_PERCENT / OPACITY_RESPONSE;
        Self::new(omega * omega, 2.0 * omega, 1.0)
    }

    pub const fn hover() -> Self {
        Self::new(
            HOVER_SPRING_STIFFNESS,
            HOVER_SPRING_DAMPING,
            HOVER_SPRING_MASS,
        )
    }

    pub const fn press() -> Self {
        Self::new(
            PRESS_SPRING_STIFFNESS,
            PRESS_SPRING_DAMPING,
            PRESS_SPRING_MASS,
        )
    }

    pub const fn release() -> Self {
        Self::new(
            RELEASE_SPRING_STIFFNESS,
            RELEASE_SPRING_DAMPING,
            RELEASE_SPRING_MASS,
        )
    }

    pub fn scroll() -> Self {
        Self::new(
            SCROLL_SPRING_STIFFNESS,
            2.0 * SCROLL_SPRING_STIFFNESS.sqrt(),
            SCROLL_SPRING_MASS,
        )
    }

    pub fn slow() -> Self {
        line_spring_params(LONG_GAP_MS)
    }
}

pub fn line_spring_params(interval_ms: f64) -> SpringParams {
    let gap_ms = if interval_ms.is_finite() {
        interval_ms
    } else {
        0.0
    };
    let blend = clamp01((gap_ms - SNAP_GAP_MS) / (LONG_GAP_MS - SNAP_GAP_MS));
    let response = 0.48 + 0.27 * blend;
    let omega = (2.0 * PI) / response;
    let stiffness = omega * omega;
    let damping = omega * (1.8 - 0.24 * blend);
    SpringParams::new(stiffness, damping, 1.0)
}

pub fn line_spring_settle_time(interval_ms: f64) -> f64 {
    let p = line_spring_params(interval_ms);
    let omega = (p.stiffness / p.mass).sqrt();
    let zeta = p.damping / (2.0 * p.mass * omega);
    (1000.0 + 1000.0 * zeta / (1.0 - zeta * zeta).sqrt()).ln() / (zeta * omega)
}

pub fn compress_spring_params(params: SpringParams, time_left: f64) -> SpringParams {
    if !time_left.is_finite() || time_left >= URGENT_SETTLE_THRESHOLD {
        return params;
    }
    let mass = params.mass;
    let omega = (params.stiffness / mass).sqrt();
    let zeta = (params.damping / (2.0 * (params.stiffness * mass).sqrt())).clamp(0.1, 1.0);
    let settle_time = SETTLE_LOG_1_PERCENT / (zeta * omega);
    if settle_time - time_left < -URGENT_SETTLE_SLACK {
        return params;
    }
    let duration = (time_left - URGENT_SETTLE_OFFSET)
        .max(URGENT_SETTLE_MIN)
        .max(0.01);
    let compressed_omega = SETTLE_LOG_1_PERCENT / duration;
    let stiffness = mass * compressed_omega * compressed_omega;
    let damping = 2.0 * (stiffness * mass).sqrt();
    SpringParams::new(stiffness, damping, mass)
}

#[inline]
pub fn spring_position(time: f64, frequency: f64, damping: f64) -> f64 {
    let omega = (frequency * frequency - damping * damping).sqrt();
    let decay = (-damping * time).exp();
    decay * ((omega * time).cos() + (damping / omega) * (omega * time).sin())
}

#[inline]
pub fn word_rise_offset(elapsed_ms: f64) -> f64 {
    if elapsed_ms <= 0.0 {
        return 0.0;
    }
    if elapsed_ms >= WORD_RISE_DURATION_MS {
        return WORD_RISE_PEAK;
    }
    let rise = 1.0 - spring_position(elapsed_ms / 1000.0, 14.0_f64.sqrt(), WORD_RISE_DAMPING_HALF);
    WORD_RISE_PEAK * rise
}

#[inline]
pub fn spring_progress(time: f64, response: f64) -> f64 {
    if time <= 0.0 {
        return 0.0;
    }
    let phase = (2.0 * PI * time) / response.max(0.001);
    1.0 - (1.0 + phase) * (-phase).exp()
}

#[inline]
pub fn syllable_spring_progress(time: f64) -> f64 {
    if time <= 0.0 {
        return 0.0;
    }
    if time >= WORD_RISE_DURATION_MS / 1000.0 {
        return 1.0;
    }
    1.0 - spring_position(time, 14.0_f64.sqrt(), WORD_RISE_DAMPING_HALF)
}

#[inline]
pub fn background_hidden_offset(is_before: bool, bg_height: f64, parent_height: f64) -> f64 {
    if is_before {
        if bg_height > 0.0 {
            bg_height * 0.55
        } else {
            44.0
        }
    } else {
        let basis = if parent_height > 0.0 {
            parent_height
        } else {
            bg_height
        };
        if basis > 0.0 {
            -basis * 0.5
        } else {
            -44.0
        }
    }
}

#[inline]
pub fn background_appear_offset(is_before: bool, bg_height: f64, parent_height: f64) -> f64 {
    let lead_height = if parent_height > 0.0 {
        parent_height
    } else {
        bg_height
    };
    let backing_height = if bg_height > 0.0 {
        bg_height
    } else {
        parent_height
    };
    let distance = lead_height * 0.5 + backing_height * 0.5;
    if distance <= 0.0 {
        if is_before { 44.0 } else { -44.0 }
    } else if is_before {
        distance
    } else {
        -distance
    }
}

#[derive(Debug, Clone)]
pub struct SpringValue {
    pub value: f64,
    pub target: f64,
    pub velocity: f64,
    pub precision: f64,
    pub mass: f64,
    pub stiffness: f64,
    pub damping: f64,
    pub queued_target: Option<f64>,
    pub queued_delay: f64,
    elapsed: f64,
    delta: f64,
    leftover: f64,
    pub underdamped: bool,
    pub omega: f64,
    frequency: f64,
    decay: f64,
}

impl SpringValue {
    pub fn new(value: f64, precision: f64) -> Self {
        let slow = SpringParams::slow();
        let mut s = Self {
            value,
            target: value,
            velocity: 0.0,
            precision,
            mass: slow.mass,
            stiffness: slow.stiffness,
            damping: slow.damping,
            queued_target: None,
            queued_delay: 0.0,
            elapsed: 0.0,
            delta: 0.0,
            leftover: 0.0,
            underdamped: false,
            omega: 0.0,
            frequency: 0.0,
            decay: 0.0,
        };
        s.reset_solver();
        s
    }

    pub fn reset_solver(&mut self) {
        let delta = self.target - self.value;
        let velocity = self.velocity;
        let ratio = self.damping / (2.0 * (self.stiffness * self.mass).sqrt());

        self.delta = delta;
        self.elapsed = 0.0;

        if ratio >= 1.0 {
            self.underdamped = false;
            self.omega = -(self.stiffness / self.mass).sqrt();
            self.leftover = -self.omega * delta - velocity;
            return;
        }

        let frequency = (4.0 * self.mass * self.stiffness - self.damping * self.damping).sqrt();
        self.underdamped = true;
        self.frequency = frequency / (2.0 * self.mass);
        self.decay = -self.damping / (2.0 * self.mass);
        self.leftover = (self.damping * delta - 2.0 * self.mass * velocity) / frequency;
    }

    pub fn configure(&mut self, stiffness: f64, damping: f64, mass: f64) {
        if stiffness == self.stiffness && damping == self.damping && mass == self.mass {
            return;
        }
        self.stiffness = stiffness;
        self.damping = damping;
        self.mass = mass;
        self.reset_solver();
    }

    pub fn configure_params(&mut self, params: SpringParams) {
        self.configure(params.stiffness, params.damping, params.mass);
    }

    pub fn jump(&mut self, value: f64) {
        self.value = value;
        self.target = value;
        self.velocity = 0.0;
        self.queued_target = None;
        self.queued_delay = 0.0;
        self.reset_solver();
    }

    pub fn shift_by(&mut self, delta: f64) {
        self.value += delta;
        self.target += delta;
        if let Some(qt) = self.queued_target.as_mut() {
            *qt += delta;
        }
        self.reset_solver();
    }

    pub fn move_to(&mut self, value: f64, delay: f64) {
        if delay > 0.0 {
            self.queued_target = Some(value);
            self.queued_delay = delay;
            return;
        }
        self.queued_target = None;
        self.queued_delay = 0.0;
        if (self.target - value).abs() < 0.001 {
            return;
        }
        self.target = value;
        self.reset_solver();
    }

    pub fn retarget(&mut self, value: f64) {
        if self.queued_target.is_some() {
            self.queued_target = Some(value);
            return;
        }
        if (self.target - value).abs() < 0.001 {
            return;
        }
        self.target = value;
        self.reset_solver();
    }

    fn advance(&mut self, delta: f64) {
        self.elapsed += delta;
        let time = self.elapsed;

        if !self.underdamped {
            let decay = (self.omega * time).exp();
            self.value = self.target - (self.delta + time * self.leftover) * decay;
            self.velocity =
                -decay * (self.leftover + self.omega * (self.delta + time * self.leftover));
            return;
        }

        let decay = (self.decay * time).exp();
        let angle = self.frequency * time;
        let cosine = angle.cos();
        let sine = angle.sin();
        self.value = self.target - decay * (self.delta * cosine + self.leftover * sine);
        self.velocity = -decay
            * ((self.decay * self.delta + self.frequency * self.leftover) * cosine
                + (self.decay * self.leftover - self.frequency * self.delta) * sine);
    }

    pub fn update(&mut self, delta: f64) {
        if self.queued_target.is_none() && self.value == self.target && self.velocity == 0.0 {
            return;
        }
        let mut step = delta.max(0.0).min(MAX_FRAME_DELTA);
        if step <= 0.0 {
            return;
        }

        if self.queued_target.is_some() {
            let waiting = step.min(self.queued_delay);
            if waiting > 0.0 {
                self.advance(waiting);
                self.queued_delay -= waiting;
                step -= waiting;
            }
            if self.queued_delay <= 0.0 {
                let target = self.queued_target.take().unwrap_or(self.target);
                self.queued_delay = 0.0;
                if (self.target - target).abs() >= 0.001 {
                    self.target = target;
                    self.reset_solver();
                }
                if step > 0.0 {
                    self.advance(step);
                }
            }
        } else {
            self.advance(step);
        }

        if self.queued_target.is_none()
            && (self.target - self.value).abs() < self.precision
            && self.velocity.abs() < self.precision
        {
            self.value = self.target;
            self.velocity = 0.0;
        }
    }

    #[inline]
    pub fn is_moving(&self) -> bool {
        self.queued_target.is_some() || self.value != self.target || self.velocity != 0.0
    }
}

#[derive(Debug, Clone)]
pub struct PointerSpring {
    pub inner: SpringValue,
}

impl PointerSpring {
    pub fn new(value: f64) -> Self {
        let mut inner = SpringValue::new(value, 0.0);
        inner.configure_params(SpringParams::hover());
        Self { inner }
    }

    pub fn update(&mut self, delta: f64) {
        self.inner.update(delta);
        let drag = if self.inner.underdamped {
            self.inner.damping / self.inner.mass
        } else {
            -2.0 * self.inner.omega
        };
        let acceleration = (self.inner.target - self.inner.value) * self.inner.stiffness
            / self.inner.mass
            - drag * self.inner.velocity;
        if (self.inner.target - self.inner.value).abs() < 0.01
            && self.inner.velocity < 0.01
            && acceleration < 0.01
        {
            let target = self.inner.target;
            self.inner.jump(target);
        }
    }

    #[inline]
    pub fn is_moving(&self) -> bool {
        self.inner.is_moving()
    }
}

/// Cubic-bezier(0.33, 0, 0.2, 0.1) tween using 24-iteration bisection.
#[derive(Debug, Clone)]
pub struct BlurValue {
    pub duration: f64,
    pub value: f64,
    pub from: f64,
    pub target: f64,
    elapsed: f64,
}

impl BlurValue {
    pub fn new(value: f64, duration: f64) -> Self {
        Self {
            duration,
            value,
            from: value,
            target: value,
            elapsed: duration,
        }
    }

    pub fn jump(&mut self, value: f64) {
        self.value = value;
        self.from = value;
        self.target = value;
        self.elapsed = self.duration;
    }

    pub fn move_to(&mut self, value: f64) {
        if (self.target - value).abs() <= 0.01 {
            return;
        }
        self.from = self.value;
        self.target = value;
        self.elapsed = 0.0;
    }

    pub fn update(&mut self, delta: f64) {
        if self.value == self.target {
            return;
        }
        self.elapsed += delta.max(0.0).min(MAX_FRAME_DELTA);
        if self.elapsed >= self.duration {
            self.value = self.target;
            return;
        }
        let progress = self.elapsed / self.duration;
        let mut low = 0.0_f64;
        let mut high = 1.0_f64;
        for _ in 0..24 {
            let t = (low + high) / 2.0;
            let one_minus_t = 1.0 - t;
            let x = 3.0 * one_minus_t * one_minus_t * t * 0.33
                + 3.0 * one_minus_t * t * t * 0.2
                + t * t * t;
            if x < progress {
                low = t;
            } else {
                high = t;
            }
        }
        let t = (low + high) / 2.0;
        let eased = 3.0 * (1.0 - t) * t * t * 0.1 + t * t * t;
        self.value = self.from + (self.target - self.from) * eased;
    }

    #[inline]
    pub fn is_moving(&self) -> bool {
        self.value != self.target
    }
}
