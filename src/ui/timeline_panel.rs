//! Timeline panel - Main timeline UI with zoom, scroll, selection, tools

use crate::model::*;
use crate::render::timeline_renderer::{TimelineRenderer, RenderCommand, Viewport, ClipRenderData};
use crate::ui::audio_lane_manager::{AudioLaneManager, LaneLayout};
use std::collections::HashMap;
use uuid::Uuid;

/// Timeline panel state
#[derive(Debug, Clone)]
pub struct TimelinePanelState {
    pub view_state: TimelineViewState,
    pub tool_mode: ToolMode,
    pub zoom_center: Option<f32>, // X position to zoom around
    pub scroll_velocity: f32,     // For momentum scrolling
    pub marquee_select: Option<MarqueeSelection>,
    pub snap_enabled: bool,
    pub show_subframes: bool,
}

impl Default for TimelinePanelState {
    fn default() -> Self {
        Self {
            view_state: TimelineViewState::default(),
            tool_mode: ToolMode::Select,
            zoom_center: None,
            scroll_velocity: 0.0,
            marquee_select: None,
            snap_enabled: true,
            show_subframes: false,
        }
    }
}

/// Tool mode for editing
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolMode {
    Select,      // A - Selection tool
    Position,    // P - Position tool
    Trim,        // T - Trim tool
    Blade,       // B - Blade tool
    Hand,        // H - Hand tool (pan)
    Zoom,        // Z - Zoom tool
    Range,       // R - Range selection
}

impl Default for ToolMode {
    fn default() -> Self {
        Self::Select
    }
}

/// Marquee selection
#[derive(Debug, Clone)]
pub struct MarqueeSelection {
    pub start: (f32, f32),
    pub end: (f32, f32),
    pub frame_range: Option<FrameRange>,
}

/// Main timeline panel
pub struct TimelinePanel {
    state: TimelinePanelState,
    renderer: TimelineRenderer,
    audio_lane_manager: AudioLaneManager,
    lane_layout: Option<LaneLayout>,
    clip_textures: HashMap<Uuid, u64>,
}

impl TimelinePanel {
    pub fn new() -> Self {
        Self {
            state: TimelinePanelState::default(),
            renderer: TimelineRenderer::new(),
            audio_lane_manager: AudioLaneManager::new(),
            lane_layout: None,
            clip_textures: HashMap::new(),
        }
    }

    pub fn state(&self) -> &TimelinePanelState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut TimelinePanelState {
        &mut self.state
    }

    /// Initialize renderer
    pub fn initialize(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        self.renderer.initialize(device, queue);
    }

    /// Update layout from timeline
    pub fn update_layout(&mut self, timeline: &Timeline, view_state: &TimelineViewState) {
        self.lane_layout = Some(self.audio_lane_manager.calculate_layout(timeline, view_state));
        self.state.view_state = view_state.clone();
    }

    /// Handle keyboard input
    pub fn handle_key(&mut self, key: KeyEvent, timeline: &mut Timeline, project: &Project) -> bool {
        match key {
            // Tool modes
            KeyEvent::KeyA => { self.state.tool_mode = ToolMode::Select; true }
            KeyEvent::KeyP => { self.state.tool_mode = ToolMode::Position; true }
            KeyEvent::KeyT => { self.state.tool_mode = ToolMode::Trim; true }
            KeyEvent::KeyB => { self.state.tool_mode = ToolMode::Blade; true }
            KeyEvent::KeyH => { self.state.tool_mode = ToolMode::Hand; true }
            KeyEvent::KeyZ => { self.state.tool_mode = ToolMode::Zoom; true }
            KeyEvent::KeyR => { self.state.tool_mode = ToolMode::Range; true }

            // Zoom
            KeyEvent::Equals | KeyEvent::Plus => { self.zoom(1.2, None); true }
            KeyEvent::Minus => { self.zoom(1.0/1.2, None); true }
            KeyEvent::Key0 => { self.reset_zoom(); true }

            // Scroll
            KeyEvent::Home => { self.scroll_to_start(); true }
            KeyEvent::End => { self.scroll_to_end(timeline); true }

            // Playhead
            KeyEvent::Space => { /* Handled by playback */ false }
            KeyEvent::Backslash => { /* Play around */ false }
            KeyEvent::ShiftBackslash => { /* Loop */ false }

            // Selection
            KeyEvent::KeyX => { /* Clear in/out */ false }
            KeyEvent::Delete => { /* Ripple delete */ true }
            KeyEvent::ShiftDelete => { /* Lift delete */ true }

            // Undo/Redo
            KeyEvent::Z if cfg!(target_os = "macos") => { /* Undo */ true }
            KeyEvent::Y if cfg!(target_os = "macos") => { /* Redo */ true }
            KeyEvent::Z if cfg!(not(target_os = "macos")) => { /* Ctrl+Z */ true }
            KeyEvent::Y if cfg!(not(target_os = "macos")) => { /* Ctrl+Y */ true }

            _ => false,
        }
    }

    /// Handle mouse events
    pub fn handle_mouse(&mut self, event: MouseEvent, timeline: &Timeline, viewport: &Viewport) {
        match event {
            MouseEvent::Click { x, y, button, modifiers } => {
                if button == MouseButton::Left {
                    self.handle_click(x, y, modifiers, timeline, viewport);
                } else if button == MouseButton::Right {
                    self.handle_right_click(x, y, timeline, viewport);
                }
            }
            MouseEvent::DoubleClick { x, y, button, modifiers } => {
                if button == MouseButton::Left {
                    self.handle_double_click(x, y, timeline, viewport);
                }
            }
            MouseEvent::DragStart { x, y, button } => {
                if button == MouseButton::Left {
                    self.start_drag(x, y, timeline, viewport);
                } else if button == MouseButton::Middle || (button == MouseButton::Left && modifiers.cmd) {
                    self.start_pan(x, y);
                }
            }
            MouseEvent::DragMove { x, y } => {
                if self.state.marquee_select.is_some() {
                    self.update_marquee(x, y, viewport);
                } else if self.drag_active() {
                    self.update_drag(x, y, timeline, viewport);
                } else if self.pan_active() {
                    self.update_pan(x, y);
                }
            }
            MouseEvent::DragEnd { x, y } => {
                self.end_drag(x, y, timeline, viewport);
            }
            MouseEvent::Wheel { delta_x, delta_y } => {
                if modifiers.option || modifiers.alt {
                    // Horizontal scroll
                    self.scroll_horizontal(-delta_x);
                } else if modifiers.shift {
                    // Zoom
                    self.zoom_at(1.0 + delta_y * 0.001, self.state.zoom_center.unwrap_or(0.0));
                } else {
                    // Vertical scroll (lane scroll)
                    self.scroll_vertical(-delta_y);
                }
            }
            MouseEvent::Hover { x, y } => {
                self.update_hover(x, y, timeline, viewport);
            }
            _ => {}
        }
    }

    fn handle_click(&mut self, x: f32, y: f32, modifiers: Modifiers, timeline: &Timeline, viewport: &Viewport) {
        let frame = viewport.x_to_frame(x);

        match self.state.tool_mode {
            ToolMode::Select => {
                if modifiers.shift {
                    // Add to selection
                    if let Some(clip) = timeline.primary.clip_at(frame) {
                        timeline.selection.clips.push(clip.id);
                    }
                } else if modifiers.cmd || modifiers.ctrl {
                    // Toggle selection
                    if let Some(clip) = timeline.primary.clip_at(frame) {
                        if timeline.selection.clips.contains(&clip.id) {
                            timeline.selection.clips.retain(|&id| id != clip.id);
                        } else {
                            timeline.selection.clips.push(clip.id);
                        }
                    }
                } else {
                    // Set selection
                    if let Some(clip) = timeline.primary.clip_at(frame) {
                        timeline.selection.clips = vec![clip.id];
                    } else {
                        timeline.selection.clips.clear();
                        // Start marquee
                        self.state.marquee_select = Some(MarqueeSelection {
                            start: (x, y),
                            end: (x, y),
                            frame_range: None,
                        });
                    }
                }
            }
            ToolMode::Position => {
                // Position tool - move clip without ripple
                if let Some(clip) = timeline.primary.clip_at(frame) {
                    // Start position drag
                }
            }
            ToolMode::Trim => {
                // Trim tool - detect edge
                if let Some(clip) = timeline.primary.clip_at(frame) {
                    let dist_to_start = frame - clip.start;
                    let dist_to_end = clip.end() - frame;
                    if dist_to_start < dist_to_end {
                        // Trim start
                    } else {
                        // Trim end
                    }
                }
            }
            ToolMode::Blade => {
                // Blade tool - split at frame
                if let Some(clip) = timeline.primary.clip_at(frame) {
                    if frame > clip.start && frame < clip.end() {
                        // Split clip
                    }
                }
            }
            ToolMode::Range => {
                // Range selection
                self.state.marquee_select = Some(MarqueeSelection {
                    start: (x, y),
                    end: (x, y),
                    frame_range: Some(FrameRange::new(frame, frame)),
                });
            }
            _ => {}
        }
    }

    fn handle_double_click(&mut self, x: f32, y: f32, timeline: &Timeline, viewport: &Viewport) {
        let frame = viewport.x_to_frame(x);
        if let Some(clip) = timeline.primary.clip_at(frame) {
            // Open clip in viewer / select entire clip
            // Could also open clip in source viewer
        }
    }

    fn handle_right_click(&mut self, x: f32, y: f32, timeline: &Timeline, viewport: &Viewport) {
        // Show context menu
        let frame = viewport.x_to_frame(x);
    }

    fn start_drag(&mut self, x: f32, y: f32, timeline: &Timeline, viewport: &Viewport) {
        // Determine what we're dragging (clip, edit point, playhead, etc.)
    }

    fn update_drag(&mut self, x: f32, y: f32, timeline: &Timeline, viewport: &Viewport) {
        // Update drag position
    }

    fn end_drag(&mut self, x: f32, y: f32, timeline: &Timeline, viewport: &Viewport) {
        // Complete drag operation
    }

    fn start_pan(&mut self, x: f32, y: f32) {
        // Start hand tool pan
    }

    fn update_pan(&mut self, x: f32, y: f32) {
        // Update pan
    }

    fn pan_active(&self) -> bool {
        false
    }

    fn drag_active(&self) -> bool {
        false
    }

    fn update_marquee(&mut self, x: f32, y: f32, viewport: &Viewport) {
        if let Some(marquee) = &mut self.state.marquee_select {
            marquee.end = (x, y);
            let frame_start = viewport.x_to_frame(marquee.start.0.min(marquee.end.0));
            let frame_end = viewport.x_to_frame(marquee.start.0.max(marquee.end.0));
            marquee.frame_range = Some(FrameRange::new(frame_start, frame_end));
        }
    }

    fn scroll_to_start(&mut self) {
        self.state.view_state.scroll_x = 0;
    }

    fn scroll_to_end(&mut self, timeline: &Timeline) {
        let duration = timeline.duration();
        let visible_frames = (1920.0 * self.state.view_state.zoom_level) as FrameCount;
        self.state.view_state.scroll_x = duration.saturating_sub(visible_frames);
    }

    fn scroll_horizontal(&mut self, delta: f32) {
        let frame_delta = (delta * self.state.view_state.zoom_level) as FrameCount;
        self.state.view_state.scroll_x = self.state.view_state.scroll_x.saturating_add_signed(frame_delta);
    }

    fn scroll_vertical(&mut self, delta: f32) {
        // Scroll lanes
    }

    fn zoom(&mut self, factor: f32, center: Option<f32>) {
        let new_zoom = (self.state.view_state.zoom_level * factor as f64).clamp(
            self.state.view_state.min_zoom as f64,
            self.state.view_state.max_zoom as f64,
        ) as f64;

        if let Some(cx) = center.or(self.state.zoom_center) {
            // Zoom around center point
            let frame_at_center = (self.state.view_state.scroll_x as f64 + cx as f64 * self.state.view_state.zoom_level) as FrameCount;
            let new_cx = (frame_at_center as f64 - self.state.view_state.scroll_x as f64) / new_zoom;
            self.state.view_state.scroll_x = (frame_at_center as f64 - new_cx * new_zoom) as FrameCount;
        }

        self.state.view_state.zoom_level = new_zoom;
    }

    fn zoom_at(&mut self, factor: f32, center_x: f32) {
        self.zoom(factor, Some(center_x));
    }

    fn reset_zoom(&mut self) {
        self.state.view_state.zoom_level = 30.0;
        self.state.view_state.scroll_x = 0;
    }

    fn update_hover(&mut self, x: f32, y: f32, timeline: &Timeline, viewport: &Viewport) {
        // Update hover state for tooltips
    }

    /// Get render commands for timeline
    pub fn render(&mut self, timeline: &Timeline, view_state: &TimelineViewState, media_engine: &MediaEngine) -> Vec<RenderCommand> {
        self.renderer.prepare_frame(timeline, view_state, media_engine)
    }
}

/// Keyboard event
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyEvent {
    KeyA, KeyP, KeyT, KeyB, KeyH, KeyZ, KeyR,
    Equals, Plus, Minus, Key0,
    Home, End,
    Space,
    Backslash,
    ShiftBackslash,
    KeyX, KeyI, KeyO,
    Delete, ShiftDelete,
    Z, Y,
}

/// Mouse event
#[derive(Debug, Clone)]
pub enum MouseEvent {
    Click { x: f32, y: f32, button: MouseButton, modifiers: Modifiers },
    DoubleClick { x: f32, y: f32, button: MouseButton, modifiers: Modifiers },
    DragStart { x: f32, y: f32, button: MouseButton },
    DragMove { x: f32, y: f32 },
    DragEnd { x: f32, y: f32 },
    Wheel { delta_x: f32, delta_y: f32 },
    Hover { x: f32, y: f32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButton {
    Left, Right, Middle,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Modifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub cmd: bool,
    pub option: bool,
    pub alt: bool,
}

mod wgpu {
    pub struct Device;
    pub struct Queue;
}