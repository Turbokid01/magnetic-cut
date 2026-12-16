//! Viewer panel - Preview playback with timecode, scopes, overlays

use crate::model::*;
use crate::render::viewer_renderer::{ViewerRenderer, ViewerFrame, OverlayData, ScopeData, AudioMeters, FitMode};
use crate::render::scope_renderer::{WaveformScope, VectorscopeScope, HistogramScope};
use std::collections::HashMap;
use uuid::Uuid;

/// Viewer panel state
#[derive(Debug, Clone)]
pub struct ViewerPanelState {
    pub source: ViewerSource,
    pub timecode_format: TimecodeFormat,
    pub show_timecode: bool,
    pub timecode_position: TimecodePosition,
    pub show_safe_zones: bool,
    pub safe_zone_type: SafeZoneType,
    pub show_guides: bool,
    pub guide_type: GuideType,
    pub show_audio_meters: bool,
    pub show_focus_peaking: bool,
    pub show_zebra: bool,
    pub zebra_threshold: f32,
    pub playback_quality: PlaybackQuality,
    pub fit_mode: FitMode,
    pub color_space: String,
    pub lut: Option<String>,
    pub scopes: ScopesState,
}

impl Default for ViewerPanelState {
    fn default() -> Self {
        Self {
            source: ViewerSource::Timeline,
            timecode_format: TimecodeFormat::Timecode,
            show_timecode: true,
            timecode_position: TimecodePosition::BottomCenter,
            show_safe_zones: false,
            safe_zone_type: SafeZoneType::Both,
            show_guides: false,
            guide_type: GuideType::RuleOfThirds,
            show_audio_meters: true,
            show_focus_peaking: false,
            show_zebra: false,
            zebra_threshold: 0.95,
            playback_quality: PlaybackQuality::Full,
            fit_mode: FitMode::Fit,
            color_space: "Rec.709".to_string(),
            lut: None,
            scopes: ScopesState::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewerSource {
    Timeline,
    Browser,
    Source,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimecodeFormat {
    Timecode,
    Frames,
    Seconds,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimecodePosition {
    TopLeft,
    TopCenter,
    TopRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SafeZoneType {
    TitleSafe,
    ActionSafe,
    Both,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuideType {
    RuleOfThirds,
    CenterCross,
    GoldenRatio,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackQuality {
    Full,
    Half,
    Proxy,
}

#[derive(Debug, Clone, Default)]
pub struct ScopesState {
    pub waveform: bool,
    pub vectorscope: bool,
    pub histogram: bool,
    pub waveform_mode: crate::render::viewer_renderer::WaveformMode,
    pub vectorscope_mode: crate::render::viewer_renderer::VectorscopeMode,
    pub histogram_mode: crate::render::viewer_renderer::HistogramMode,
}

/// Main viewer panel
pub struct ViewerPanel {
    state: ViewerPanelState,
    renderer: ViewerRenderer,
    current_frame: Option<ViewerFrame>,
    scope_data: ScopeData,
    audio_meters: AudioMeters,
    last_frame_time: f64,
    frame_duration: f32,
}

impl ViewerPanel {
    pub fn new() -> Self {
        Self {
            state: ViewerPanelState::default(),
            renderer: ViewerRenderer::new(),
            current_frame: None,
            scope_data: ScopeData::default(),
            audio_meters: AudioMeters::default(),
            last_frame_time: 0.0,
            frame_duration: 1.0 / 30.0,
        }
    }

    pub fn state(&self) -> &ViewerPanelState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut ViewerPanelState {
        &mut self.state
    }

    /// Initialize renderer
    pub fn initialize(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        self.renderer.initialize(device, queue);
    }

    /// Set viewport size
    pub fn set_size(&mut self, width: u32, height: u32) {
        self.renderer.set_viewport_size(width, height);
    }

    /// Set current frame for display
    pub fn set_frame(&mut self, frame: ViewerFrame) {
        self.current_frame = Some(frame);
    }

    /// Update playback time
    pub fn update_time(&mut self, current_frame: FrameCount, frame_rate: u32, duration: FrameCount) {
        let timecode = self.frame_to_timecode(current_frame, frame_rate);
        self.renderer.set_overlay_data(OverlayData {
            show_timecode: self.state.show_timecode,
            timecode,
            timecode_position: self.state.timecode_position,
            show_safe_zones: self.state.show_safe_zones,
            safe_zone_type: self.state.safe_zone_type,
            show_guides: self.state.show_guides,
            guide_type: self.state.guide_type,
            show_audio_meters: self.state.show_audio_meters,
            audio_meters: self.audio_meters.clone(),
            show_focus_peaking: self.state.show_focus_peaking,
            focus_peaking_color: [1.0, 0.0, 1.0, 1.0],
            show_zebra: self.state.show_zebra,
            zebra_threshold: self.state.zebra_threshold,
        });
    }

    /// Update audio meters
    pub fn update_audio_meters(&mut self, meters: AudioMeters) {
        self.audio_meters = meters;
        self.renderer.update_audio_meters(meters);
    }

    /// Update scopes
    pub fn update_scopes(&mut self, scope_data: ScopeData) {
        self.scope_data = scope_data;
        self.renderer.set_scope_data(scope_data);
    }

    /// Generate scope data from current frame
    pub fn generate_scopes(&mut self, frame: &ViewerFrame) {
        use crate::render::viewer_renderer::generate_scope_data;
        let scope_data = generate_scope_data(
            frame,
            self.state.scopes.waveform_mode,
            self.state.scopes.vectorscope_mode,
            self.state.scopes.histogram_mode,
        );
        self.update_scopes(scope_data);
    }

    /// Render the viewer
    pub fn render(&mut self, pass: &wgpu::RenderPass, encoder: &mut wgpu::CommandEncoder) {
        if let Some(frame) = &self.current_frame {
            self.renderer.present_frame(frame.clone());
            self.generate_scopes(frame);
        }

        self.renderer.render(pass, encoder);
    }

    /// Toggle timecode display
    pub fn toggle_timecode(&mut self) {
        self.state.show_timecode = !self.state.show_timecode;
    }

    /// Toggle safe zones
    pub fn toggle_safe_zones(&mut self) {
        self.state.show_safe_zones = !self.state.show_safe_zones;
    }

    /// Toggle guides
    pub fn toggle_guides(&mut self) {
        self.state.show_guides = !self.state.show_guides;
    }

    /// Toggle audio meters
    pub fn toggle_audio_meters(&mut self) {
        self.state.show_audio_meters = !self.state.show_audio_meters;
    }

    /// Toggle scopes
    pub fn toggle_waveform(&mut self) {
        self.state.scopes.waveform = !self.state.scopes.waveform;
    }

    pub fn toggle_vectorscope(&mut self) {
        self.state.scopes.vectorscope = !self.state.scopes.vectorscope;
    }

    pub fn toggle_histogram(&mut self) {
        self.state.scopes.histogram = !self.state.scopes.histogram;
    }

    /// Set fit mode
    pub fn set_fit_mode(&mut self, mode: FitMode) {
        self.state.fit_mode = mode;
        self.renderer.set_fit_mode(mode);
    }

    /// Set timecode format
    pub fn set_timecode_format(&mut self, format: TimecodeFormat) {
        self.state.timecode_format = format;
    }

    /// Set timecode position
    pub fn set_timecode_position(&mut self, position: TimecodePosition) {
        self.state.timecode_position = position;
    }

    /// Set safe zone type
    pub fn set_safe_zone_type(&mut self, zone_type: SafeZoneType) {
        self.state.safe_zone_type = zone_type;
    }

    /// Set guide type
    pub fn set_guide_type(&mut self, guide_type: GuideType) {
        self.state.guide_type = guide_type;
    }

    /// Set playback quality
    pub fn set_playback_quality(&mut self, quality: PlaybackQuality) {
        self.state.playback_quality = quality;
    }

    /// Set color space
    pub fn set_color_space(&mut self, space: String) {
        self.state.color_space = space;
    }

    /// Set LUT
    pub fn set_lut(&mut self, lut: Option<String>) {
        self.state.lut = lut;
    }

    /// Set zebra threshold
    pub fn set_zebra_threshold(&mut self, threshold: f32) {
        self.state.zebra_threshold = threshold.clamp(0.0, 1.0);
    }

    /// Get render commands for viewer UI (not the video frame)
    pub fn render_ui(&self, rect: Rect) -> Vec<ViewerRenderCommand> {
        let mut commands = Vec::new();

        // Top bar: source selector, timecode, quality
        commands.push(ViewerRenderCommand::TopBar {
            rect: Rect::new(rect.x, rect.y, rect.width, 32.0),
            source: self.state.source,
            timecode: self.current_frame.as_ref().map(|f| f.timecode.clone()).unwrap_or_default(),
            timecode_format: self.state.timecode_format,
            playback_quality: self.state.playback_quality,
        });

        // Bottom bar: transport controls, scopes toggle
        let bottom_y = rect.y + rect.height - 40.0;
        commands.push(ViewerRenderCommand::BottomBar {
            rect: Rect::new(rect.x, bottom_y, rect.width, 40.0),
            transport: TransportState {
                playhead: self.current_frame.as_ref().map(|f| f.timestamp).unwrap_or(0),
                duration: 0, // Would be set externally
                in_point: None,
                out_point: None,
                loop_playback: false,
            },
            scopes: self.state.scopes.clone(),
        });

        // Scope overlays (if enabled)
        if self.state.scopes.waveform || self.state.scopes.vectorscope || self.state.scopes.histogram {
            let scope_height = rect.height / 4;
            let scope_y = rect.y + rect.height - scope_height - 40.0;

            if self.state.scopes.waveform {
                commands.push(ViewerRenderCommand::Scope {
                    rect: Rect::new(rect.x, scope_y, rect.width / 3.0, scope_height),
                    scope_type: ScopeType::Waveform,
                    mode: self.state.scopes.waveform_mode,
                });
            }
            if self.state.scopes.vectorscope {
                commands.push(ViewerRenderCommand::Scope {
                    rect: Rect::new(rect.x + rect.width / 3.0, scope_y, rect.width / 3.0, scope_height),
                    scope_type: ScopeType::Vectorscope,
                    mode: self.state.scopes.vectorscope_mode,
                });
            }
            if self.state.scopes.histogram {
                commands.push(ViewerRenderCommand::Scope {
                    rect: Rect::new(rect.x + 2.0 * rect.width / 3.0, scope_y, rect.width / 3.0, scope_height),
                    scope_type: ScopeType::Histogram,
                    mode: self.state.scopes.histogram_mode,
                });
            }
        }

        commands
    }

    fn frame_to_timecode(&self, frame: FrameCount, frame_rate: u32) -> Timecode {
        let fps = frame_rate as f64;
        let total_seconds = frame as f64 / fps;
        let hours = (total_seconds / 3600.0).floor() as u32;
        let minutes = ((total_seconds % 3600.0) / 60.0).floor() as u32;
        let seconds = (total_seconds % 60.0).floor() as u32;
        let frames = ((total_seconds % 1.0) * fps).round() as u32;
        format!("{:02}:{:02}:{:02}:{:02}", hours, minutes, seconds, frames)
    }
}

/// Viewer render commands
#[derive(Debug, Clone)]
pub enum ViewerRenderCommand {
    TopBar { rect: Rect, source: ViewerSource, timecode: Timecode, timecode_format: TimecodeFormat, playback_quality: PlaybackQuality },
    BottomBar { rect: Rect, transport: TransportState, scopes: ScopesState },
    Scope { rect: Rect, scope_type: ScopeType, mode: ScopeMode },
    Overlay { rect: Rect, overlay_type: OverlayType },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScopeType {
    Waveform,
    Vectorscope,
    Histogram,
}

#[derive(Debug, Clone)]
pub enum ScopeMode {
    Waveform(crate::render::viewer_renderer::WaveformMode),
    Vectorscope(crate::render::viewer_renderer::VectorscopeMode),
    Histogram(crate::render::viewer_renderer::HistogramMode),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayType {
    Timecode,
    SafeZones,
    Guides,
    AudioMeters,
    FocusPeaking,
    Zebra,
}

/// Transport state for UI
#[derive(Debug, Clone, Default)]
pub struct TransportState {
    pub playhead: FrameCount,
    pub duration: FrameCount,
    pub in_point: Option<FrameCount>,
    pub out_point: Option<FrameCount>,
    pub loop_playback: bool,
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

mod wgpu {
    pub struct Device;
    pub struct Queue;
    pub struct RenderPass;
    pub struct CommandEncoder;
}