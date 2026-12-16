//! Toolbar - Main toolbar with tools, transport, and status

use crate::model::*;
use crate::ui::timeline_panel::ToolMode;

/// Toolbar state
#[derive(Debug, Clone)]
pub struct ToolbarState {
    pub tool_mode: ToolMode,
    pub playback_state: PlaybackState,
    pub project_name: Option<String>,
    pub timeline_name: Option<String>,
    pub frame_rate: u32,
    pub resolution: String,
    pub zoom_level: f64,
    pub playhead_position: FrameCount,
    pub duration: FrameCount,
    pub audio_meters: Vec<ChannelMeter>,
    pub cpu_usage: f32,
    pub gpu_usage: f32,
    pub dropped_frames: u32,
}

impl Default for ToolbarState {
    fn default() -> Self {
        Self {
            tool_mode: ToolMode::Select,
            playback_state: PlaybackState::default(),
            project_name: None,
            timeline_name: None,
            frame_rate: 30,
            resolution: "1920x1080".to_string(),
            zoom_level: 30.0,
            playhead_position: 0,
            duration: 0,
            audio_meters: Vec::new(),
            cpu_usage: 0.0,
            gpu_usage: 0.0,
            dropped_frames: 0,
        }
    }
}

/// Playback state for toolbar
#[derive(Debug, Clone, Default)]
pub struct PlaybackState {
    pub is_playing: bool,
    pub speed: f32,
    pub direction: i32,
    pub loop_enabled: bool,
    pub play_around: bool,
}

/// Channel meter for toolbar
#[derive(Debug, Clone)]
pub struct ChannelMeter {
    pub name: String,
    pub level: f32,      // 0.0 - 1.0
    pub peak: f32,       // 0.0 - 1.0
    pub clipping: bool,
}

/// Main toolbar
pub struct Toolbar {
    state: ToolbarState,
}

impl Toolbar {
    pub fn new() -> Self {
        Self { state: ToolbarState::default() }
    }

    pub fn state(&self) -> &ToolbarState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut ToolbarState {
        &mut self.state
    }

    /// Set tool mode
    pub fn set_tool_mode(&mut self, mode: ToolMode) {
        self.state.tool_mode = mode;
    }

    /// Update playback state
    pub fn set_playback_state(&mut self, state: PlaybackState) {
        self.state.playback_state = state;
    }

    /// Update playhead position
    pub fn set_playhead(&mut self, frame: FrameCount, duration: FrameCount, frame_rate: u32) {
        self.state.playhead_position = frame;
        self.state.duration = duration;
        self.state.frame_rate = frame_rate;
    }

    /// Update audio meters
    pub fn set_audio_meters(&mut self, meters: Vec<ChannelMeter>) {
        self.state.audio_meters = meters;
    }

    /// Update performance stats
    pub fn set_performance(&mut self, cpu: f32, gpu: f32, dropped: u32) {
        self.state.cpu_usage = cpu;
        self.state.gpu_usage = gpu;
        self.state.dropped_frames = dropped;
    }

    /// Get render commands
    pub fn render(&self, rect: Rect) -> Vec<ToolbarRenderCommand> {
        let mut commands = Vec::new();

        // Left section: Tools
        commands.push(ToolbarRenderCommand::ToolGroup {
            rect: Rect::new(rect.x, rect.y, 300.0, rect.height),
            tools: vec![
                ToolButton { mode: ToolMode::Select, label: "Select", shortcut: "A", icon: "cursor" },
                ToolButton { mode: ToolMode::Position, label: "Position", shortcut: "P", icon: "move" },
                ToolButton { mode: ToolMode::Trim, label: "Trim", shortcut: "T", icon: "trim" },
                ToolButton { mode: ToolMode::Blade, label: "Blade", shortcut: "B", icon: "scissors" },
                ToolButton { mode: ToolMode::Hand, label: "Hand", shortcut: "H", icon: "hand" },
                ToolButton { mode: ToolMode::Zoom, label: "Zoom", shortcut: "Z", icon: "zoom" },
                ToolButton { mode: ToolMode::Range, label: "Range", shortcut: "R", icon: "range" },
            ],
            active: self.state.tool_mode,
        });

        // Center: Transport controls
        let center_x = rect.x + 320.0;
        commands.push(ToolbarRenderCommand::TransportControls {
            rect: Rect::new(center_x, rect.y, 300.0, rect.height),
            playback: self.state.playback_state.clone(),
            playhead: self.state.playhead_position,
            duration: self.state.duration,
            frame_rate: self.state.frame_rate,
        });

        // Right section: Project info, zoom, performance
        let right_x = rect.x + rect.width - 400.0;
        commands.push(ToolbarRenderCommand::StatusSection {
            rect: Rect::new(right_x, rect.y, 400.0, rect.height),
            project_name: self.state.project_name.clone(),
            timeline_name: self.state.timeline_name.clone(),
            frame_rate: self.state.frame_rate,
            resolution: self.state.resolution.clone(),
            zoom_level: self.state.zoom_level,
            audio_meters: self.state.audio_meters.clone(),
            cpu_usage: self.state.cpu_usage,
            gpu_usage: self.state.gpu_usage,
            dropped_frames: self.state.dropped_frames,
        });

        commands
    }
}

/// Toolbar render commands
#[derive(Debug, Clone)]
pub enum ToolbarRenderCommand {
    ToolGroup { rect: Rect, tools: Vec<ToolButton>, active: ToolMode },
    TransportControls { rect: Rect, playback: PlaybackState, playhead: FrameCount, duration: FrameCount, frame_rate: u32 },
    StatusSection { rect: Rect, project_name: Option<String>, timeline_name: Option<String>, frame_rate: u32, resolution: String, zoom_level: f64, audio_meters: Vec<ChannelMeter>, cpu_usage: f32, gpu_usage: f32, dropped_frames: u32 },
}

/// Tool button definition
#[derive(Debug, Clone)]
pub struct ToolButton {
    pub mode: ToolMode,
    pub label: String,
    pub shortcut: String,
    pub icon: String,
}

/// Rect for UI layout
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self { x, y, width, height }
    }
}