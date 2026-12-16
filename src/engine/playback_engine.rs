//! Playback engine: shuttle control, frame stepping, and playhead management

use crate::model::*;
use std::time::Instant;

/// Playback state tracking the current transport state
#[derive(Debug, Clone, PartialEq)]
pub struct PlaybackState {
    pub is_playing: bool,
    pub direction: Direction,
    pub speed: f32,
    pub current_frame: FrameCount,
    pub loop_enabled: bool,
    pub play_range: Option<FrameRange>,
}

impl Default for PlaybackState {
    fn default() -> Self {
        Self {
            is_playing: false,
            direction: Direction::Forward,
            speed: 1.0,
            current_frame: 0,
            loop_enabled: false,
            play_range: None,
        }
    }
}

impl PlaybackState {
    /// Create a new playback state at the given frame
    pub fn new(frame: FrameCount) -> Self {
        Self {
            current_frame: frame,
            ..Default::default()
        }
    }

    /// Check if playback is at the start of timeline
    pub fn is_at_start(&self) -> bool {
        self.current_frame == 0
    }

    /// Check if playback is at the end of timeline (or play range)
    pub fn is_at_end(&self, timeline_duration: FrameCount) -> bool {
        let end = self.play_range.map(|r| r.end).unwrap_or(timeline_duration);
        self.current_frame >= end.saturating_sub(1)
    }

    /// Get effective speed (combining direction and speed)
    pub fn effective_speed(&self) -> f32 {
        self.direction as i32 as f32 * self.speed
    }

    /// Set play range for play-around functionality
    pub fn set_play_range(&mut self, range: FrameRange) {
        self.play_range = Some(range);
        // Clamp current frame to range
        if self.current_frame < range.start {
            self.current_frame = range.start;
        } else if self.current_frame >= range.end {
            self.current_frame = range.end.saturating_sub(1);
        }
    }

    /// Clear play range
    pub fn clear_play_range(&mut self) {
        self.play_range = None;
    }

    /// Get the effective end frame (either play range end or timeline duration)
    pub fn effective_end(&self, timeline_duration: FrameCount) -> FrameCount {
        self.play_range.map(|r| r.end).unwrap_or(timeline_duration)
    }

    /// Get the effective start frame (either play range start or 0)
    pub fn effective_start(&self) -> FrameCount {
        self.play_range.map(|r| r.start).unwrap_or(0)
    }
}

/// Shuttle control implementing J/K/L keyboard behavior for professional editing
#[derive(Debug, Clone)]
pub struct ShuttleControl {
    // Speed tiers for forward (L) and reverse (J)
    forward_speeds: [f32; 5],
    reverse_speeds: [f32; 5],
    slow_forward_speeds: [f32; 2],
    slow_reverse_speeds: [f32; 2],

    // Current speed indices
    forward_speed_idx: usize,
    reverse_speed_idx: usize,
    slow_forward_speed_idx: usize,
    slow_reverse_speed_idx: usize,

    // Tap tracking for speed cycling
    last_j_tap: Option<Instant>,
    last_k_tap: Option<Instant>,
    last_l_tap: Option<Instant>,
    tap_window_ms: u128,

    // K-hold state for slow motion
    k_held: bool,
    k_hold_start: Option<Instant>,
    k_hold_threshold_ms: u128,

    // Current shuttle state
    current_direction: Direction,
    current_speed: f32,
    is_shuttling: bool,
}

impl Default for ShuttleControl {
    fn default() -> Self {
        Self {
            // Standard shuttle speeds: 1x, 2x, 4x, 8x, 16x
            forward_speeds: [1.0, 2.0, 4.0, 8.0, 16.0],
            reverse_speeds: [1.0, 2.0, 4.0, 8.0, 16.0],
            // Slow motion speeds (with K held): 0.5x, 0.25x
            slow_forward_speeds: [0.5, 0.25],
            slow_reverse_speeds: [0.5, 0.25],

            forward_speed_idx: 0,
            reverse_speed_idx: 0,
            slow_forward_speed_idx: 0,
            slow_reverse_speed_idx: 0,

            last_j_tap: None,
            last_k_tap: None,
            last_l_tap: None,
            tap_window_ms: 500, // 500ms window for multi-tap speed cycling

            k_held: false,
            k_hold_start: None,
            k_hold_threshold_ms: 150, // Hold K for 150ms to enable slow-mo mode

            current_direction: Direction::Forward,
            current_speed: 0.0,
            is_shuttling: false,
        }
    }
}

impl ShuttleControl {
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the tap window duration for speed cycling
    pub fn with_tap_window_ms(mut self, ms: u128) -> Self {
        self.tap_window_ms = ms;
        self
    }

    /// Set the K-hold threshold for slow motion
    pub fn with_k_hold_threshold_ms(mut self, ms: u128) -> Self {
        self.k_hold_threshold_ms = ms;
        self
    }

    /// Check if K is currently held (for slow motion modifier)
    pub fn is_k_held(&self) -> bool {
        self.k_held
    }

    /// Call when K key is pressed down
    pub fn k_down(&mut self) {
        self.k_held = true;
        self.k_hold_start = Some(Instant::now());
        self.last_k_tap = Some(Instant::now());
    }

    /// Call when K key is released
    pub fn k_up(&mut self) -> ShuttleAction {
        self.k_held = false;
        self.k_hold_start = None;

        // If K was tapped quickly (not held), it's a pause command
        if let Some(start) = self.last_k_tap {
            if start.elapsed().as_millis() < self.k_hold_threshold_ms {
                return ShuttleAction::Pause;
            }
        }

        ShuttleAction::None
    }

    /// Tap J - cycles reverse speeds (1x -> 2x -> 4x -> 8x -> 16x)
    /// With K held: cycles slow motion reverse (0.5x -> 0.25x)
    pub fn tap_j(&mut self) -> ShuttleAction {
        let now = Instant::now();

        // Check if this is a rapid tap (within tap window) to cycle speed
        let is_rapid_tap = self.last_j_tap.map_or(false, |last| {
            now.duration_since(last).as_millis() < self.tap_window_ms
        });

        if is_rapid_tap {
            // Cycle to next speed
            if self.k_held {
                // Slow motion reverse with K held
                self.slow_reverse_speed_idx = (self.slow_reverse_speed_idx + 1) % self.slow_reverse_speeds.len();
                self.current_speed = self.slow_reverse_speeds[self.slow_reverse_speed_idx];
                self.current_direction = Direction::Reverse;
            } else {
                // Normal reverse speeds
                self.reverse_speed_idx = (self.reverse_speed_idx + 1) % self.reverse_speeds.len();
                self.current_speed = self.reverse_speeds[self.reverse_speed_idx];
                self.current_direction = Direction::Reverse;
            }
        } else {
            // First tap or tap after window expired - start at 1x
            if self.k_held {
                self.slow_reverse_speed_idx = 0;
                self.current_speed = self.slow_reverse_speeds[0];
                self.current_direction = Direction::Reverse;
            } else {
                self.reverse_speed_idx = 0;
                self.current_speed = self.reverse_speeds[0];
                self.current_direction = Direction::Reverse;
            }
        }

        self.last_j_tap = Some(now);
        self.is_shuttling = true;

        ShuttleAction::Shuttle {
            direction: self.current_direction,
            speed: self.current_speed,
        }
    }

    /// Tap K - pauses playback
    pub fn tap_k(&mut self) -> ShuttleAction {
        let now = Instant::now();
        self.last_k_tap = Some(now);

        // If we were shuttling, stop
        if self.is_shuttling {
            self.is_shuttling = false;
            self.current_speed = 0.0;
            return ShuttleAction::Pause;
        }

        ShuttleAction::Pause
    }

    /// Tap L - cycles forward speeds (1x -> 2x -> 4x -> 8x -> 16x)
    /// With K held: cycles slow motion forward (0.5x -> 0.25x)
    pub fn tap_l(&mut self) -> ShuttleAction {
        let now = Instant::now();

        let is_rapid_tap = self.last_l_tap.map_or(false, |last| {
            now.duration_since(last).as_millis() < self.tap_window_ms
        });

        if is_rapid_tap {
            if self.k_held {
                // Slow motion forward with K held
                self.slow_forward_speed_idx = (self.slow_forward_speed_idx + 1) % self.slow_forward_speeds.len();
                self.current_speed = self.slow_forward_speeds[self.slow_forward_speed_idx];
                self.current_direction = Direction::Forward;
            } else {
                // Normal forward speeds
                self.forward_speed_idx = (self.forward_speed_idx + 1) % self.forward_speeds.len();
                self.current_speed = self.forward_speeds[self.forward_speed_idx];
                self.current_direction = Direction::Forward;
            }
        } else {
            if self.k_held {
                self.slow_forward_speed_idx = 0;
                self.current_speed = self.slow_forward_speeds[0];
                self.current_direction = Direction::Forward;
            } else {
                self.forward_speed_idx = 0;
                self.current_speed = self.forward_speeds[0];
                self.current_direction = Direction::Forward;
            }
        }

        self.last_l_tap = Some(now);
        self.is_shuttling = true;

        ShuttleAction::Shuttle {
            direction: self.current_direction,
            speed: self.current_speed,
        }
    }

    /// Hold K and tap J - slow motion reverse (0.5x, 0.25x)
    /// This is an explicit API for when K is held programmatically
    pub fn hold_k_tap_j(&mut self) -> ShuttleAction {
        self.k_held = true;
        self.tap_j()
    }

    /// Hold K and tap L - slow motion forward (0.5x, 0.25x)
    pub fn hold_k_tap_l(&mut self) -> ShuttleAction {
        self.k_held = true;
        self.tap_l()
    }

    /// Release K hold (call when K key released after hold)
    pub fn release_k_hold(&mut self) {
        self.k_held = false;
        self.k_hold_start = None;
    }

    /// Get current shuttle state without changing it
    pub fn current_state(&self) -> (Direction, f32, bool) {
        (self.current_direction, self.current_speed, self.is_shuttling)
    }

    /// Reset all shuttle state
    pub fn reset(&mut self) {
        self.forward_speed_idx = 0;
        self.reverse_speed_idx = 0;
        self.slow_forward_speed_idx = 0;
        self.slow_reverse_speed_idx = 0;
        self.last_j_tap = None;
        self.last_k_tap = None;
        self.last_l_tap = None;
        self.k_held = false;
        self.k_hold_start = None;
        self.current_direction = Direction::Forward;
        self.current_speed = 0.0;
        self.is_shuttling = false;
    }

    /// Apply shuttle action to playback state
    pub fn apply_to_state(&self, state: &mut PlaybackState) {
        if self.is_shuttling {
            state.is_playing = true;
            state.direction = self.current_direction;
            state.speed = self.current_speed;
        } else {
            state.is_playing = false;
            state.speed = 0.0;
        }
    }
}

/// Actions returned by shuttle control
#[derive(Debug, Clone, PartialEq)]
pub enum ShuttleAction {
    Shuttle { direction: Direction, speed: f32 },
    Pause,
    None,
}

/// Frame stepping control for precise navigation
#[derive(Debug, Clone)]
pub struct FrameStepping {
    frames_per_second: u32,
}

impl FrameStepping {
    pub fn new(frames_per_second: u32) -> Self {
        Self { frames_per_second }
    }

    /// Step by delta frames (±1 frame with arrow keys)
    pub fn step(&self, current: FrameCount, delta: i64, timeline_duration: FrameCount) -> FrameCount {
        let new_pos = (current as i64 + delta).clamp(0, timeline_duration as i64);
        new_pos as FrameCount
    }

    /// Step by large increment (±10 frames with Shift+arrow)
    pub fn step_large(&self, current: FrameCount, delta: i64, timeline_duration: FrameCount) -> FrameCount {
        let large_delta = delta * 10;
        let new_pos = (current as i64 + large_delta).clamp(0, timeline_duration as i64);
        new_pos as FrameCount
    }

    /// Step by one second (±1 second with Option/Alt+arrow)
    pub fn step_second(&self, current: FrameCount, delta: i64, timeline_duration: FrameCount) -> FrameCount {
        let second_delta = delta * self.frames_per_second as i64;
        let new_pos = (current as i64 + second_delta).clamp(0, timeline_duration as i64);
        new_pos as FrameCount
    }

    /// Jump to next/previous edit point (Cmd/Ctrl+arrow)
    pub fn jump_to_edit_point(
        &self,
        current: FrameCount,
        direction: Direction,
        edit_points: &[FrameCount],
        timeline_duration: FrameCount,
    ) -> FrameCount {
        match direction {
            Direction::Forward => {
                // Find next edit point after current
                edit_points
                    .iter()
                    .find(|&&p| p > current)
                    .copied()
                    .unwrap_or(timeline_duration)
            }
            Direction::Reverse => {
                // Find previous edit point before current
                edit_points
                    .iter()
                    .rev()
                    .find(|&&p| p < current)
                    .copied()
                    .unwrap_or(0)
            }
        }
    }
}

/// Main playback engine coordinating all playback functionality
#[derive(Debug, Clone)]
pub struct PlaybackEngine {
    state: PlaybackState,
    shuttle: ShuttleControl,
    stepper: FrameStepping,
    last_update: Option<Instant>,
}

impl PlaybackEngine {
    pub fn new(frames_per_second: u32) -> Self {
        Self {
            state: PlaybackState::default(),
            shuttle: ShuttleControl::new(),
            stepper: FrameStepping::new(frames_per_second),
            last_update: None,
        }
    }

    /// Create with custom shuttle settings
    pub fn with_shuttle_settings(
        frames_per_second: u32,
        tap_window_ms: u128,
        k_hold_threshold_ms: u128,
    ) -> Self {
        Self {
            state: PlaybackState::default(),
            shuttle: ShuttleControl::new()
                .with_tap_window_ms(tap_window_ms)
                .with_k_hold_threshold_ms(k_hold_threshold_ms),
            stepper: FrameStepping::new(frames_per_second),
            last_update: None,
        }
    }

    /// Get mutable reference to playback state
    pub fn state_mut(&mut self) -> &mut PlaybackState {
        &mut self.state
    }

    /// Get immutable reference to playback state
    pub fn state(&self) -> &PlaybackState {
        &self.state
    }

    /// Get mutable reference to shuttle control
    pub fn shuttle_mut(&mut self) -> &mut ShuttleControl {
        &mut self.shuttle
    }

    /// Get immutable reference to shuttle control
    pub fn shuttle(&self) -> &ShuttleControl {
        &self.shuttle
    }

    /// Get frame stepping control
    pub fn stepper(&self) -> &FrameStepping {
        &self.stepper
    }

    /// Update playhead position based on elapsed time
    /// Returns the new frame position
    pub fn update(&mut self, delta_time: f32, timeline_duration: FrameCount) -> FrameCount {
        if !self.state.is_playing || self.state.speed == 0.0 {
            return self.state.current_frame;
        }

        // Calculate frame delta based on speed and direction
        let frame_delta = (delta_time * self.state.speed * self.state.direction as i32 as f32 * self.frames_per_second() as f32) as i64;

        let new_frame = (self.state.current_frame as i64 + frame_delta) as FrameCount;

        // Handle boundaries with looping or play range
        let start = self.state.effective_start();
        let end = self.state.effective_end(timeline_duration);

        let clamped_frame = if new_frame < start {
            if self.state.loop_enabled {
                end.saturating_sub(1)
            } else {
                start
            }
        } else if new_frame >= end {
            if self.state.loop_enabled {
                start
            } else {
                end.saturating_sub(1)
            }
        } else {
            new_frame
        };

        self.state.current_frame = clamped_frame;
        self.last_update = Some(Instant::now());

        clamped_frame
    }

    /// Get frames per second from stepper
    pub fn frames_per_second(&self) -> u32 {
        self.stepper.frames_per_second
    }

    /// Set frames per second (e.g., when project frame rate changes)
    pub fn set_frames_per_second(&mut self, fps: u32) {
        self.stepper.frames_per_second = fps;
    }

    /// Get current timecode as string
    pub fn get_current_timecode(&self, settings: &ProjectSettings) -> Timecode {
        let fps = settings.frame_rate as f64;
        let frame = self.state.current_frame as f64;
        let total_seconds = frame / fps;

        let hours = (total_seconds / 3600.0).floor() as u32;
        let minutes = ((total_seconds % 3600.0) / 60.0).floor() as u32;
        let seconds = (total_seconds % 60.0).floor() as u32;
        let frames = ((total_seconds % 1.0) * fps).round() as u32;

        format!("{:02}:{:02}:{:02}:{:02}", hours, minutes, seconds, frames)
    }

    /// Set playhead to specific frame
    pub fn set_playhead(&mut self, frame: FrameCount, timeline_duration: FrameCount) {
        let clamped = frame.min(timeline_duration.saturating_sub(1));
        self.state.current_frame = clamped.max(self.state.effective_start());
    }

    /// Play around current playhead (pre-roll and post-roll)
    pub fn play_around(&mut self, pre_roll: FrameCount, post_roll: FrameCount, timeline_duration: FrameCount) {
        let current = self.state.current_frame;
        let start = current.saturating_sub(pre_roll);
        let end = (current + post_roll).min(timeline_duration);

        self.state.set_play_range(FrameRange::new(start, end));
        self.state.current_frame = start;
        self.state.is_playing = true;
        self.state.direction = Direction::Forward;
        self.state.speed = 1.0;
    }

    /// Start playing from current position
    pub fn play(&mut self, direction: Direction, speed: f32) {
        self.state.is_playing = true;
        self.state.direction = direction;
        self.state.speed = speed.abs();
        self.shuttle.reset(); // Reset shuttle when explicitly playing
    }

    /// Pause playback
    pub fn pause(&mut self) {
        self.state.is_playing = false;
        self.state.speed = 0.0;
    }

    /// Toggle play/pause
    pub fn toggle_play(&mut self) {
        if self.state.is_playing {
            self.pause();
        } else {
            self.play(Direction::Forward, 1.0);
        }
    }

    /// Stop playback and reset to start of play range or timeline
    pub fn stop(&mut self, timeline_duration: FrameCount) {
        self.state.is_playing = false;
        self.state.speed = 0.0;
        self.state.current_frame = self.state.effective_start().min(timeline_duration.saturating_sub(1));
        self.shuttle.reset();
    }

    /// Enable/disable looping
    pub fn set_loop(&mut self, enabled: bool) {
        self.state.loop_enabled = enabled;
    }

    /// Step by single frame
    pub fn step_frame(&mut self, delta: i64, timeline_duration: FrameCount) -> FrameCount {
        self.pause(); // Stop playback when stepping
        self.state.current_frame = self.stepper.step(self.state.current_frame, delta, timeline_duration);
        self.state.current_frame
    }

    /// Step by 10 frames (large step)
    pub fn step_frame_large(&mut self, delta: i64, timeline_duration: FrameCount) -> FrameCount {
        self.pause();
        self.state.current_frame = self.stepper.step_large(self.state.current_frame, delta, timeline_duration);
        self.state.current_frame
    }

    /// Step by 1 second
    pub fn step_second(&mut self, delta: i64, timeline_duration: FrameCount) -> FrameCount {
        self.pause();
        self.state.current_frame = self.stepper.step_second(self.state.current_frame, delta, timeline_duration);
        self.state.current_frame
    }

    /// Jump to next/previous edit point
    pub fn jump_to_edit_point(&mut self, direction: Direction, edit_points: &[FrameCount], timeline_duration: FrameCount) -> FrameCount {
        self.pause();
        self.state.current_frame = self.stepper.jump_to_edit_point(
            self.state.current_frame,
            direction,
            edit_points,
            timeline_duration,
        );
        self.state.current_frame
    }

    /// Handle J key press (tap)
    pub fn handle_j_tap(&mut self) -> ShuttleAction {
        self.shuttle.tap_j()
    }

    /// Handle K key down
    pub fn handle_k_down(&mut self) {
        self.shuttle.k_down();
    }

    /// Handle K key up
    pub fn handle_k_up(&mut self) -> ShuttleAction {
        self.shuttle.k_up()
    }

    /// Handle L key press (tap)
    pub fn handle_l_tap(&mut self) -> ShuttleAction {
        self.shuttle.tap_l()
    }

    /// Apply current shuttle state to playback
    pub fn apply_shuttle(&mut self) {
        self.shuttle.apply_to_state(&mut self.state);
    }

    /// Get current playback speed as display string (e.g., "2x", "0.5x", "-4x")
    pub fn speed_display(&self) -> String {
        if !self.state.is_playing || self.state.speed == 0.0 {
            "⏸".to_string()
        } else {
            let dir_char = if self.state.direction == Direction::Forward { "" } else { "-" };
            format!("{}{:.1}x", dir_char, self.state.speed)
        }
    }

    /// Check if currently playing
    pub fn is_playing(&self) -> bool {
        self.state.is_playing
    }

    /// Get current frame
    pub fn current_frame(&self) -> FrameCount {
        self.state.current_frame
    }

    /// Get playback direction
    pub fn direction(&self) -> Direction {
        self.state.direction
    }

    /// Get playback speed
    pub fn speed(&self) -> f32 {
        self.state.speed
    }

    /// Check if looping is enabled
    pub fn is_looping(&self) -> bool {
        self.state.loop_enabled
    }

    /// Get play range if set
    pub fn play_range(&self) -> Option<FrameRange> {
        self.state.play_range
    }

    /// Reset engine to initial state
    pub fn reset(&mut self, frame: FrameCount) {
        self.state = PlaybackState::new(frame);
        self.shuttle.reset();
        self.last_update = None;
    }
}

impl Default for PlaybackEngine {
    fn default() -> Self {
        Self::new(30) // Default 30 fps
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_settings() -> ProjectSettings {
        ProjectSettings {
            frame_rate: 30,
            resolution: Resolution::hd(),
            audio_sample_rate: 48000,
            color_space: "Rec.709".to_string(),
        }
    }

    #[test]
    fn test_playback_state_default() {
        let state = PlaybackState::default();
        assert!(!state.is_playing);
        assert_eq!(state.direction, Direction::Forward);
        assert_eq!(state.speed, 1.0);
        assert_eq!(state.current_frame, 0);
        assert!(!state.loop_enabled);
        assert_eq!(state.play_range, None);
    }

    #[test]
    fn test_playback_state_effective_speed() {
        let mut state = PlaybackState::default();
        state.direction = Direction::Forward;
        state.speed = 2.0;
        assert_eq!(state.effective_speed(), 2.0);

        state.direction = Direction::Reverse;
        assert_eq!(state.effective_speed(), -2.0);
    }

    #[test]
    fn test_playback_state_play_range() {
        let mut state = PlaybackState::default();
        state.set_play_range(FrameRange::new(100, 200));
        assert_eq!(state.play_range, Some(FrameRange::new(100, 200)));
        assert_eq!(state.effective_start(), 100);
        assert_eq!(state.effective_end(500), 200);

        state.clear_play_range();
        assert_eq!(state.play_range, None);
        assert_eq!(state.effective_start(), 0);
        assert_eq!(state.effective_end(500), 500);
    }

    #[test]
    fn test_shuttle_control_tap_l() {
        let mut shuttle = ShuttleControl::new();

        // First tap L -> 1x forward
        let action = shuttle.tap_l();
        assert_eq!(action, ShuttleAction::Shuttle { direction: Direction::Forward, speed: 1.0 });
        assert!(shuttle.is_shuttling);

        // Rapid tap L -> 2x forward
        let action = shuttle.tap_l();
        assert_eq!(action, ShuttleAction::Shuttle { direction: Direction::Forward, speed: 2.0 });

        // Cycle through all speeds
        shuttle.tap_l(); // 4x
        shuttle.tap_l(); // 8x
        let action = shuttle.tap_l(); // 16x
        assert_eq!(action, ShuttleAction::Shuttle { direction: Direction::Forward, speed: 16.0 });

        // Next tap cycles back to 1x
        let action = shuttle.tap_l();
        assert_eq!(action, ShuttleAction::Shuttle { direction: Direction::Forward, speed: 1.0 });
    }

    #[test]
    fn test_shuttle_control_tap_j() {
        let mut shuttle = ShuttleControl::new();

        // First tap J -> 1x reverse
        let action = shuttle.tap_j();
        assert_eq!(action, ShuttleAction::Shuttle { direction: Direction::Reverse, speed: 1.0 });

        // Rapid tap J -> 2x reverse
        let action = shuttle.tap_j();
        assert_eq!(action, ShuttleAction::Shuttle { direction: Direction::Reverse, speed: 2.0 });
    }

    #[test]
    fn test_shuttle_control_tap_k() {
        let mut shuttle = ShuttleControl::new();

        // Tap K without shuttling -> Pause
        let action = shuttle.tap_k();
        assert_eq!(action, ShuttleAction::Pause);

        // Start shuttling
        shuttle.tap_l();
        assert!(shuttle.is_shuttling);

        // Tap K while shuttling -> Pause and stop shuttle
        let action = shuttle.tap_k();
        assert_eq!(action, ShuttleAction::Pause);
        assert!(!shuttle.is_shuttling);
    }

    #[test]
    fn test_shuttle_control_hold_k_tap_l() {
        let mut shuttle = ShuttleControl::new();

        // Hold K then tap L -> slow motion forward
        let action = shuttle.hold_k_tap_l();
        assert_eq!(action, ShuttleAction::Shuttle { direction: Direction::Forward, speed: 0.5 });

        // Tap L again while K held -> 0.25x
        let action = shuttle.hold_k_tap_l();
        assert_eq!(action, ShuttleAction::Shuttle { direction: Direction::Forward, speed: 0.25 });

        // Tap L again -> cycles back to 0.5x
        let action = shuttle.hold_k_tap_l();
        assert_eq!(action, ShuttleAction::Shuttle { direction: Direction::Forward, speed: 0.5 });
    }

    #[test]
    fn test_shuttle_control_hold_k_tap_j() {
        let mut shuttle = ShuttleControl::new();

        // Hold K then tap J -> slow motion reverse
        let action = shuttle.hold_k_tap_j();
        assert_eq!(action, ShuttleAction::Shuttle { direction: Direction::Reverse, speed: 0.5 });

        // Tap J again -> 0.25x reverse
        let action = shuttle.hold_k_tap_j();
        assert_eq!(action, ShuttleAction::Shuttle { direction: Direction::Reverse, speed: 0.25 });
    }

    #[test]
    fn test_frame_stepping() {
        let stepper = FrameStepping::new(30);

        // Single frame step
        assert_eq!(stepper.step(100, 1, 1000), 101);
        assert_eq!(stepper.step(100, -1, 1000), 99);

        // Clamp at boundaries
        assert_eq!(stepper.step(0, -1, 1000), 0);
        assert_eq!(stepper.step(999, 1, 1000), 999); // max is duration - 1

        // Large step (10 frames)
        assert_eq!(stepper.step_large(100, 1, 1000), 110);
        assert_eq!(stepper.step_large(100, -1, 1000), 90);

        // Second step (30 frames at 30fps)
        assert_eq!(stepper.step_second(100, 1, 1000), 130);
        assert_eq!(stepper.step_second(100, -1, 1000), 70);
    }

    #[test]
    fn test_frame_stepping_jump_to_edit_point() {
        let stepper = FrameStepping::new(30);
        let edit_points = vec![0, 100, 200, 300, 400];

        // Forward from 150 -> 200
        assert_eq!(stepper.jump_to_edit_point(150, Direction::Forward, &edit_points, 500), 200);

        // Forward from 450 -> 500 (end)
        assert_eq!(stepper.jump_to_edit_point(450, Direction::Forward, &edit_points, 500), 500);

        // Reverse from 150 -> 100
        assert_eq!(stepper.jump_to_edit_point(150, Direction::Reverse, &edit_points, 500), 100);

        // Reverse from 50 -> 0
        assert_eq!(stepper.jump_to_edit_point(50, Direction::Reverse, &edit_points, 500), 0);
    }

    #[test]
    fn test_playback_engine_update() {
        let mut engine = PlaybackEngine::new(30);
        engine.play(Direction::Forward, 1.0);

        // Update with 1/30 second (1 frame at 30fps, 1x speed)
        let new_frame = engine.update(1.0/30.0, 1000);
        assert_eq!(new_frame, 1);

        // Update with 1 second at 2x speed
        engine.play(Direction::Forward, 2.0);
        let new_frame = engine.update(1.0, 1000);
        assert_eq!(new_frame, 61); // 1 + 2*30 = 61
    }

    #[test]
    fn test_playback_engine_update_reverse() {
        let mut engine = PlaybackEngine::new(30);
        engine.set_playhead(100, 1000);
        engine.play(Direction::Reverse, 1.0);

        // Update with 1/30 second
        let new_frame = engine.update(1.0/30.0, 1000);
        assert_eq!(new_frame, 99);
    }

    #[test]
    fn test_playback_engine_loop() {
        let mut engine = PlaybackEngine::new(30);
        engine.set_playhead(999, 1000);
        engine.play(Direction::Forward, 1.0);
        engine.set_loop(true);

        // Update past end -> should loop to start
        let new_frame = engine.update(1.0/30.0, 1000);
        assert_eq!(new_frame, 0);
    }

    #[test]
    fn test_playback_engine_play_around() {
        let mut engine = PlaybackEngine::new(30);
        engine.set_playhead(500, 1000);

        // Play around with 1 second pre/post roll (30 frames each)
        engine.play_around(30, 30, 1000);

        assert_eq!(engine.state.current_frame, 470); // start of range
        assert_eq!(engine.state.play_range, Some(FrameRange::new(470, 530)));
        assert!(engine.state.is_playing);
        assert_eq!(engine.state.speed, 1.0);
    }

    #[test]
    fn test_playback_engine_step_frame() {
        let mut engine = PlaybackEngine::new(30);
        engine.set_playhead(100, 1000);

        // Step forward 1 frame
        engine.step_frame(1, 1000);
        assert_eq!(engine.current_frame(), 101);

        // Step backward 1 frame
        engine.step_frame(-1, 1000);
        assert_eq!(engine.current_frame(), 100);
    }

    #[test]
    fn test_playback_engine_jump_to_edit_point() {
        let mut engine = PlaybackEngine::new(30);
        engine.set_playhead(150, 1000);
        let edit_points = vec![0, 100, 200, 300];

        engine.jump_to_edit_point(Direction::Forward, &edit_points, 1000);
        assert_eq!(engine.current_frame(), 200);

        engine.jump_to_edit_point(Direction::Reverse, &edit_points, 1000);
        assert_eq!(engine.current_frame(), 100);
    }

    #[test]
    fn test_playback_engine_get_timecode() {
        let mut engine = PlaybackEngine::new(30);
        let settings = test_settings();

        // At frame 0 -> 00:00:00:00
        assert_eq!(engine.get_current_timecode(&settings), "00:00:00:00");

        // At frame 30 (1 second) -> 00:00:01:00
        engine.set_playhead(30, 1000);
        assert_eq!(engine.get_current_timecode(&settings), "00:00:01:00");

        // At frame 3600 (2 minutes at 30fps) -> 00:02:00:00
        engine.set_playhead(3600, 1000);
        assert_eq!(engine.get_current_timecode(&settings), "00:02:00:00");
    }

    #[test]
    fn test_playback_engine_speed_display() {
        let mut engine = PlaybackEngine::new(30);

        // Paused
        assert_eq!(engine.speed_display(), "⏸");

        // Playing forward 1x
        engine.play(Direction::Forward, 1.0);
        assert_eq!(engine.speed_display(), "1.0x");

        // Playing forward 2x
        engine.play(Direction::Forward, 2.0);
        assert_eq!(engine.speed_display(), "2.0x");

        // Playing reverse 4x
        engine.play(Direction::Reverse, 4.0);
        assert_eq!(engine.speed_display(), "-4.0x");
    }

    #[test]
    fn test_shuttle_apply_to_state() {
        let mut engine = PlaybackEngine::new(30);

        // Tap L to start shuttle
        engine.handle_l_tap();
        engine.apply_shuttle();

        assert!(engine.is_playing());
        assert_eq!(engine.direction(), Direction::Forward);
        assert_eq!(engine.speed(), 1.0);

        // Tap L again for 2x
        engine.handle_l_tap();
        engine.apply_shuttle();

        assert_eq!(engine.speed(), 2.0);

        // Tap K to pause
        engine.handle_k_down();
        engine.handle_k_up();
        engine.apply_shuttle();

        assert!(!engine.is_playing());
        assert_eq!(engine.speed(), 0.0);
    }
}