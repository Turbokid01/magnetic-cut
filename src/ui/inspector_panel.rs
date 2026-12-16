//! Inspector panel - Video/Audio/Color/Effects/Info/Metadata tabs

use crate::model::*;
use std::collections::HashMap;
use uuid::Uuid;

/// Inspector panel state
#[derive(Debug, Clone)]
pub struct InspectorPanelState {
    pub active_tab: InspectorTab,
    pub selected_items: Vec<Uuid>,
    pub video_tab: VideoTabState,
    pub audio_tab: AudioTabState,
    pub color_tab: ColorTabState,
    pub effects_tab: EffectsTabState,
    pub info_tab: InfoTabState,
    pub metadata_tab: MetadataTabState,
}

impl Default for InspectorPanelState {
    fn default() -> Self {
        Self {
            active_tab: InspectorTab::Video,
            selected_items: Vec::new(),
            video_tab: VideoTabState::default(),
            audio_tab: AudioTabState::default(),
            color_tab: ColorTabState::default(),
            effects_tab: EffectsTabState::default(),
            info_tab: InfoTabState::default(),
            metadata_tab: MetadataTabState::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InspectorTab {
    Video,
    Audio,
    Color,
    Effects,
    Info,
    Metadata,
}

/// Video tab state
#[derive(Debug, Clone, Default)]
pub struct VideoTabState {
    pub transform: TransformState,
    pub crop: CropState,
    pub opacity: f32,
    pub blend_mode: BlendMode,
    pub color_correction: ColorCorrectionState,
}

#[derive(Debug, Clone, Default)]
pub struct TransformState {
    pub x: f32,
    pub y: f32,
    pub rotation: f32,      // degrees
    pub scale_x: f32,
    pub scale_y: f32,
    pub anchor_x: f32,      // 0.0 - 1.0
    pub anchor_y: f32,      // 0.0 - 1.0
}

#[derive(Debug, Clone, Default)]
pub struct CropState {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlendMode {
    Normal,
    Multiply,
    Screen,
    Overlay,
    Darken,
    Lighten,
    ColorDodge,
    ColorBurn,
    HardLight,
    SoftLight,
    Difference,
    Exclusion,
    Hue,
    Saturation,
    Color,
    Luminosity,
    Add,
    Subtract,
}

impl Default for BlendMode {
    fn default() -> Self {
        Self::Normal
    }
}

#[derive(Debug, Clone, Default)]
pub struct ColorCorrectionState {
    pub exposure: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub temperature: f32,
    pub tint: f32,
    pub highlights: f32,
    pub shadows: f32,
    pub whites: f32,
    pub blacks: f32,
    pub vibrance: f32,
}

/// Audio tab state
#[derive(Debug, Clone, Default)]
pub struct AudioTabState {
    pub volume_db: f32,
    pub pan: f32,           // -1.0 to 1.0
    pub eq_bands: Vec<EqBand>,
    pub effects: Vec<AudioEffectState>,
    pub role: Role,
    pub solo: bool,
    pub mute: bool,
}

#[derive(Debug, Clone)]
pub struct EqBand {
    pub index: usize,
    pub enabled: bool,
    pub filter_type: EqFilterType,
    pub frequency: f32,
    pub gain: f32,
    pub q: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EqFilterType {
    Peaking,
    LowShelf,
    HighShelf,
    LowPass,
    HighPass,
    BandPass,
    Notch,
}

#[derive(Debug, Clone)]
pub struct AudioEffectState {
    pub name: String,
    pub enabled: bool,
    pub parameters: HashMap<String, f32>,
    pub preset: Option<String>,
}

/// Color tab state (Full grading panel)
#[derive(Debug, Clone, Default)]
pub struct ColorTabState {
    pub wheels: ColorWheelsState,
    pub curves: CurvesState,
    pub scopes: ScopesState,
    pub lut: LutState,
}

#[derive(Debug, Clone, Default)]
pub struct ColorWheelsState {
    pub lift: ColorWheel,
    pub gamma: ColorWheel,
    pub gain: ColorWheel,
    pub offset: ColorWheel,
    pub global_hue: f32,       // Master hue offset
    pub global_saturation: f32, // Master saturation
    pub global_luma: f32,       // Master luma offset
}

#[derive(Debug, Clone, Default)]
pub struct ColorWheel {
    pub hue: f32,        // 0.0 - 360.0
    pub saturation: f32, // 0.0 - 1.0
    pub luma: f32,       // -1.0 to 1.0
}

impl ColorWheel {
    pub fn reset(&mut self) {
        self.hue = 0.0;
        self.saturation = 0.0;
        self.luma = 0.0;
    }

    pub fn to_lift_gamma_gain_offset(&self) -> (f32, f32, f32, f32) {
        // Convert to Lift/Gamma/Gain/Offset values
        (self.lift.luma, self.gamma.luma, self.gain.luma, self.offset.luma)
    }
}

#[derive(Debug, Clone, Default)]
pub struct CurvesState {
    pub rgb: Curve,
    pub red: Curve,
    pub green: Curve,
    pub blue: Curve,
    pub hue_vs_hue: Curve,
    pub hue_vs_sat: Curve,
    pub hue_vs_lum: Curve,
    pub lum_vs_sat: Curve,
    pub active_curve: CurveType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurveType {
    RGB,
    Red,
    Green,
    Blue,
    HueVsHue,
    HueVsSat,
    HueVsLum,
    LumVsSat,
}

#[derive(Debug, Clone)]
pub struct Curve {
    pub points: Vec<CurvePoint>,
    pub interpolate: CurveInterpolation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurveInterpolation {
    Linear,
    Smooth,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurvePoint {
    pub x: f32,  // 0.0 - 1.0
    pub y: f32,  // 0.0 - 1.0
}

impl Default for Curve {
    fn default() -> Self {
        Self {
            points: vec![
                CurvePoint { x: 0.0, y: 0.0 },
                CurvePoint { x: 1.0, y: 1.0 },
            ],
            interpolate: CurveInterpolation::Smooth,
        }
    }
}

impl Curve {
    pub fn evaluate(&self, x: f32) -> f32 {
        if self.points.len() < 2 { return x; }

        // Find segment
        for i in 0..self.points.len() - 1 {
            let p1 = self.points[i];
            let p2 = self.points[i + 1];
            if x >= p1.x && x <= p2.x {
                let t = (x - p1.x) / (p2.x - p1.x);
                return match self.interpolate {
                    CurveInterpolation::Linear => p1.y + t * (p2.y - p1.y),
                    CurveInterpolation::Smooth => {
                        // Catmull-Rom or Hermite interpolation
                        p1.y + t * (p2.y - p1.y) // Simplified
                    }
                    CurveInterpolation::Custom => p1.y + t * (p2.y - p1.y),
                };
            }
        }
        self.points.last().unwrap().y
    }

    pub fn add_point(&mut self, x: f32, y: f32) {
        self.points.push(CurvePoint { x: x.clamp(0.0, 1.0), y: y.clamp(0.0, 1.0) });
        self.points.sort_by(|a, b| a.x.partial_cmp(&b.x).unwrap());
    }

    pub fn remove_point(&mut self, index: usize) {
        if self.points.len() > 2 && index < self.points.len() {
            self.points.remove(index);
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ScopesState {
    pub waveform_enabled: bool,
    pub vectorscope_enabled: bool,
    pub histogram_enabled: bool,
    pub waveform_mode: WaveformMode,
    pub vectorscope_mode: VectorscopeMode,
    pub histogram_mode: HistogramMode,
}

#[derive(Debug, Clone, Default)]
pub struct LutState {
    pub input_lut: Option<String>,      // Path to camera LUT
    pub creative_lut: Option<String>,   // Path to creative LUT
    pub intensity: f32,                 // 0.0 - 1.0
    pub input_lut_strength: f32,        // 0.0 - 1.0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaveformMode {
    Luma,
    RGBParade,
    YCbCrParade,
    RGBOverlay,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VectorscopeMode {
    YUV,
    YCbCr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistogramMode {
    RGB,
    Luma,
    RGBOverlay,
}

/// Effects tab state
#[derive(Debug, Clone, Default)]
pub struct EffectsTabState {
    pub effect_stack: Vec<EffectState>,
    pub search_query: String,
    pub categories: Vec<EffectCategory>,
    pub selected_category: Option<String>,
}

#[derive(Debug, Clone)]
pub struct EffectState {
    pub id: Uuid,
    pub name: String,
    pub enabled: bool,
    pub parameters: HashMap<String, EffectParameter>,
    pub order: usize,
}

#[derive(Debug, Clone)]
pub struct EffectParameter {
    pub name: String,
    pub value: EffectValue,
    pub min: f32,
    pub max: f32,
    pub default: f32,
    pub unit: String,
}

#[derive(Debug, Clone)]
pub enum EffectValue {
    Float(f32),
    Int(i32),
    Bool(bool),
    Color([f32; 4]),
    String(String),
}

#[derive(Debug, Clone)]
pub struct EffectCategory {
    pub name: String,
    pub effects: Vec<EffectTemplate>,
}

#[derive(Debug, Clone)]
pub struct EffectTemplate {
    pub name: String,
    pub description: String,
    pub category: String,
    pub default_parameters: HashMap<String, EffectParameter>,
}

/// Info tab state
#[derive(Debug, Clone, Default)]
pub struct InfoTabState {
    pub name: String,
    pub duration: FrameCount,
    pub media_path: String,
    pub frame_rate: u32,
    pub resolution: String,
    pub codec: String,
    pub file_size: u64,
    pub created_date: String,
    pub modified_date: String,
}

/// Metadata tab state
#[derive(Debug, Clone, Default)]
pub struct MetadataTabState {
    pub camera: CameraMetadata,
    pub audio: AudioMetadata,
    pub gps: Option<GpsMetadata>,
    pub custom: HashMap<String, String>,
}

#[derive(Debug, Clone, Default)]
pub struct CameraMetadata {
    pub make: String,
    pub model: String,
    pub lens: String,
    pub iso: u32,
    pub aperture: f32,
    pub shutter_speed: String,
    pub focal_length: f32,
    pub white_balance: String,
    pub color_space: String,
}

#[derive(Debug, Clone, Default)]
pub struct AudioMetadata {
    pub sample_rate: u32,
    pub channels: u32,
    pub bit_depth: u32,
    pub codec: String,
    pub bit_rate: u64,
}

#[derive(Debug, Clone, Default)]
pub struct GpsMetadata {
    pub latitude: f64,
    pub longitude: f64,
    pub altitude: f64,
}

/// Main inspector panel
pub struct InspectorPanel {
    state: InspectorPanelState,
    parameter_cache: HashMap<Uuid, InspectorParameters>,
}

impl InspectorPanel {
    pub fn new() -> Self {
        Self {
            state: InspectorPanelState::default(),
            parameter_cache: HashMap::new(),
        }
    }

    pub fn state(&self) -> &InspectorPanelState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut InspectorPanelState {
        &mut self.state
    }

    /// Set selected items and update UI
    pub fn set_selection(&mut self, item_ids: Vec<Uuid>, project: &Project) {
        self.state.selected_items = item_ids;

        if let Some(first_id) = item_ids.first() {
            // Load parameters from first selected item
            if let Some(params) = self.parameter_cache.get(first_id) {
                self.apply_parameters(params);
            } else {
                self.load_parameters(*first_id, project);
            }
        }
    }

    fn load_parameters(&mut self, item_id: Uuid, project: &Project) {
        // Load from project
        if let Some(timeline) = project.active_timeline() {
            if let Some(clip) = timeline.primary.clip_by_id(item_id) {
                let params = InspectorParameters::from_clip(clip);
                self.parameter_cache.insert(item_id, params.clone());
                self.apply_parameters(&params);
            } else if let Some(clip) = timeline.connected_clips.iter().find(|c| c.id == item_id) {
                let params = InspectorParameters::from_connected_clip(clip);
                self.parameter_cache.insert(item_id, params.clone());
                self.apply_parameters(&params);
            }
        }
    }

    fn apply_parameters(&mut self, params: &InspectorParameters) {
        self.state.video_tab.transform = params.transform;
        self.state.video_tab.crop = params.crop;
        self.state.video_tab.opacity = params.opacity;
        self.state.video_tab.blend_mode = params.blend_mode;
        self.state.video_tab.color_correction = params.color_correction;
        self.state.audio_tab = params.audio;
        self.state.color_tab = params.color;
    }

    /// Get render commands for the panel
    pub fn render(&self, rect: Rect) -> Vec<InspectorRenderCommand> {
        let mut commands = Vec::new();

        // Tab bar
        commands.push(InspectorRenderCommand::TabBar {
            rect: Rect::new(rect.x, rect.y, rect.width, 32.0),
            tabs: vec![
                ("Video".to_string(), InspectorTab::Video),
                ("Audio".to_string(), InspectorTab::Audio),
                ("Color".to_string(), InspectorTab::Color),
                ("Effects".to_string(), InspectorTab::Effects),
                ("Info".to_string(), InspectorTab::Info),
                ("Metadata".to_string(), InspectorTab::Metadata),
            ],
            active: self.state.active_tab,
        });

        let content_y = rect.y + 36.0;
        let content_height = rect.height - 36.0;
        let content_rect = Rect::new(rect.x, content_y, rect.width, content_height);

        match self.state.active_tab {
            InspectorTab::Video => commands.extend(self.render_video_tab(content_rect)),
            InspectorTab::Audio => commands.extend(self.render_audio_tab(content_rect)),
            InspectorTab::Color => commands.extend(self.render_color_tab(content_rect)),
            InspectorTab::Effects => commands.extend(self.render_effects_tab(content_rect)),
            InspectorTab::Info => commands.extend(self.render_info_tab(content_rect)),
            InspectorTab::Metadata => commands.extend(self.render_metadata_tab(content_rect)),
        }

        commands
    }

    fn render_video_tab(&self, rect: Rect) -> Vec<InspectorRenderCommand> {
        let mut commands = Vec::new();
        let mut y = rect.y;
        let section_spacing = 16.0;
        let control_height = 28.0;

        // Transform section
        commands.push(InspectorRenderCommand::SectionHeader {
            rect: Rect::new(rect.x, y, rect.width, 24.0),
            title: "Transform".to_string(),
            expanded: true,
        });
        y += 28.0;

        commands.push(InspectorRenderCommand::Vector2Control {
            rect: Rect::new(rect.x, y, rect.width, control_height),
            label: "Position".to_string(),
            x: self.state.video_tab.transform.x,
            y: self.state.video_tab.transform.y,
            min: -10000.0,
            max: 10000.0,
        });
        y += control_height + 4.0;

        commands.push(InspectorRenderCommand::SliderControl {
            rect: Rect::new(rect.x, y, rect.width, control_height),
            label: "Rotation".to_string(),
            value: self.state.video_tab.transform.rotation,
            min: -360.0,
            max: 360.0,
            unit: "°".to_string(),
        });
        y += control_height + 4.0;

        commands.push(InspectorRenderCommand::Vector2Control {
            rect: Rect::new(rect.x, y, rect.width, control_height),
            label: "Scale".to_string(),
            x: self.state.video_tab.transform.scale_x,
            y: self.state.video_tab.transform.scale_y,
            min: 0.0,
            max: 10.0,
        });
        y += control_height + 4.0;

        commands.push(InspectorRenderCommand::Vector2Control {
            rect: Rect::new(rect.x, y, rect.width, control_height),
            label: "Anchor".to_string(),
            x: self.state.video_tab.transform.anchor_x,
            y: self.state.video_tab.transform.anchor_y,
            min: 0.0,
            max: 1.0,
        });
        y += control_height + section_spacing;

        // Crop section
        commands.push(InspectorRenderCommand::SectionHeader {
            rect: Rect::new(rect.x, y, rect.width, 24.0),
            title: "Crop".to_string(),
            expanded: true,
        });
        y += 28.0;

        for (label, value) in [
            ("Left", self.state.video_tab.crop.left),
            ("Right", self.state.video_tab.crop.right),
            ("Top", self.state.video_tab.crop.top),
            ("Bottom", self.state.video_tab.crop.bottom),
        ] {
            commands.push(InspectorRenderCommand::SliderControl {
                rect: Rect::new(rect.x, y, rect.width, control_height),
                label: label.to_string(),
                value,
                min: 0.0,
                max: 1.0,
                unit: "%".to_string(),
            });
            y += control_height + 4.0;
        }
        y += section_spacing;

        // Opacity & Blend
        commands.push(InspectorRenderCommand::SliderControl {
            rect: Rect::new(rect.x, y, rect.width, control_height),
            label: "Opacity".to_string(),
            value: self.state.video_tab.opacity,
            min: 0.0,
            max: 1.0,
            unit: "".to_string(),
        });
        y += control_height + 4.0;

        commands.push(InspectorRenderCommand::DropdownControl {
            rect: Rect::new(rect.x, y, rect.width, control_height),
            label: "Blend Mode".to_string(),
            selected: self.state.video_tab.blend_mode,
            options: vec![
                "Normal".to_string(), "Multiply".to_string(), "Screen".to_string(),
                "Overlay".to_string(), "Darken".to_string(), "Lighten".to_string(),
                "Color Dodge".to_string(), "Color Burn".to_string(), "Hard Light".to_string(),
                "Soft Light".to_string(), "Difference".to_string(), "Exclusion".to_string(),
                "Hue".to_string(), "Saturation".to_string(), "Color".to_string(), "Luminosity".to_string(),
            ],
        });
        y += control_height + section_spacing;

        // Color Correction
        commands.push(InspectorRenderCommand::SectionHeader {
            rect: Rect::new(rect.x, y, rect.width, 24.0),
            title: "Color Correction".to_string(),
            expanded: true,
        });
        y += 28.0;

        let cc = &self.state.video_tab.color_correction;
        for (label, value, min, max) in [
            ("Exposure", cc.exposure, -5.0, 5.0),
            ("Contrast", cc.contrast, -100.0, 100.0),
            ("Saturation", cc.saturation, 0.0, 2.0),
            ("Temperature", cc.temperature, -100.0, 100.0),
            ("Tint", cc.tint, -100.0, 100.0),
            ("Highlights", cc.highlights, -100.0, 100.0),
            ("Shadows", cc.shadows, -100.0, 100.0),
            ("Whites", cc.whites, -100.0, 100.0),
            ("Blacks", cc.blacks, -100.0, 100.0),
            ("Vibrance", cc.vibrance, -100.0, 100.0),
        ] {
            commands.push(InspectorRenderCommand::SliderControl {
                rect: Rect::new(rect.x, y, rect.width, control_height),
                label: label.to_string(),
                value,
                min,
                max,
                unit: "".to_string(),
            });
            y += control_height + 4.0;
        }

        commands
    }

    fn render_audio_tab(&self, rect: Rect) -> Vec<InspectorRenderCommand> {
        let mut commands = Vec::new();
        let mut y = rect.y;
        let control_height = 28.0;
        let section_spacing = 16.0;

        // Volume & Pan
        commands.push(InspectorRenderCommand::SliderControl {
            rect: Rect::new(rect.x, y, rect.width, control_height),
            label: "Volume".to_string(),
            value: self.state.audio_tab.volume_db,
            min: -60.0,
            max: 12.0,
            unit: "dB".to_string(),
        });
        y += control_height + 4.0;

        commands.push(InspectorRenderCommand::SliderControl {
            rect: Rect::new(rect.x, y, rect.width, control_height),
            label: "Pan".to_string(),
            value: self.state.audio_tab.pan,
            min: -1.0,
            max: 1.0,
            unit: "".to_string(),
        });
        y += control_height + 4.0;

        // Solo/Mute
        commands.push(InspectorRenderCommand::CheckboxControl {
            rect: Rect::new(rect.x, y, rect.width, control_height),
            label: "Solo".to_string(),
            value: self.state.audio_tab.solo,
        });
        y += control_height + 4.0;

        commands.push(InspectorRenderCommand::CheckboxControl {
            rect: Rect::new(rect.x, y, rect.width, control_height),
            label: "Mute".to_string(),
            value: self.state.audio_tab.mute,
        });
        y += control_height + section_spacing;

        // EQ
        commands.push(InspectorRenderCommand::SectionHeader {
            rect: Rect::new(rect.x, y, rect.width, 24.0),
            title: "Equalizer".to_string(),
            expanded: true,
        });
        y += 28.0;

        for band in &self.state.audio_tab.eq_bands {
            commands.push(InspectorRenderCommand::EqBandControl {
                rect: Rect::new(rect.x, y, rect.width, 80.0),
                band: band.clone(),
            });
            y += 84.0;
        }

        // Add band button
        commands.push(InspectorRenderCommand::Button {
            rect: Rect::new(rect.x, y, rect.width, control_height),
            label: "+ Add EQ Band".to_string(),
        });
        y += control_height + section_spacing;

        // Effects rack
        commands.push(InspectorRenderCommand::SectionHeader {
            rect: Rect::new(rect.x, y, rect.width, 24.0),
            title: "Audio Effects".to_string(),
            expanded: true,
        });
        y += 28.0;

        for effect in &self.state.audio_tab.effects {
            commands.push(InspectorRenderCommand::EffectRackItem {
                rect: Rect::new(rect.x, y, rect.width, 40.0),
                effect: effect.clone(),
            });
            y += 44.0;
        }

        commands
    }

    fn render_color_tab(&self, rect: Rect) -> Vec<InspectorRenderCommand> {
        let mut commands = Vec::new();
        let mut y = rect.y;
        let control_height = 28.0;
        let section_spacing = 16.0;

        // Color Wheels
        commands.push(InspectorRenderCommand::SectionHeader {
            rect: Rect::new(rect.x, y, rect.width, 24.0),
            title: "Color Wheels".to_string(),
            expanded: true,
        });
        y += 28.0;

        // Four wheels side by side
        let wheel_width = (rect.width - 36.0) / 4.0;
        let wheel_height = 160.0;

        let wheels = [
            ("Lift", &self.state.color_tab.wheels.lift),
            ("Gamma", &self.state.color_tab.wheels.gamma),
            ("Gain", &self.state.color_tab.wheels.gain),
            ("Offset", &self.state.color_tab.wheels.offset),
        ];

        for (i, (label, wheel)) in wheels.iter().enumerate() {
            commands.push(InspectorRenderCommand::ColorWheelControl {
                rect: Rect::new(
                    rect.x + i as f32 * (wheel_width + 12.0),
                    y,
                    wheel_width,
                    wheel_height + 32.0,
                ),
                label: label.to_string(),
                wheel: wheel.clone(),
            });
        }
        y += wheel_height + 32.0 + section_spacing;

        // Master controls
        commands.push(InspectorRenderCommand::SliderControl {
            rect: Rect::new(rect.x, y, rect.width, control_height),
            label: "Global Hue".to_string(),
            value: self.state.color_tab.wheels.global_hue,
            min: -180.0,
            max: 180.0,
            unit: "°".to_string(),
        });
        y += control_height + 4.0;

        commands.push(InspectorRenderCommand::SliderControl {
            rect: Rect::new(rect.x, y, rect.width, control_height),
            label: "Global Saturation".to_string(),
            value: self.state.color_tab.wheels.global_saturation,
            min: 0.0,
            max: 2.0,
            unit: "".to_string(),
        });
        y += control_height + 4.0

        commands.push(InspectorRenderCommand::SliderControl {
            rect: Rect::new(rect.x, y, rect.width, control_height),
            label: "Global Luma".to_string(),
            value: self.state.color_tab.wheels.global_luma,
            min: -1.0,
            max: 1.0,
            unit: "".to_string(),
        });
        y += control_height + section_spacing;

        // Curves
        commands.push(InspectorRenderCommand::SectionHeader {
            rect: Rect::new(rect.x, y, rect.width, 24.0),
            title: "Curves".to_string(),
            expanded: true,
        });
        y += 28.0

        commands.push(InspectorRenderCommand::CurvesControl {
            rect: Rect::new(rect.x, y, rect.width, 200.0),
            curves_state: self.state.color_tab.curves.clone(),
        });
        y += 204.0 + section_spacing;

        // Scopes
        commands.push(InspectorRenderCommand::SectionHeader {
            rect: Rect::new(rect.x, y, rect.width, 24.0),
            title: "Scopes".to_string(),
            expanded: true,
        });
        y += 28.0

        commands.push(InspectorRenderCommand::ScopesControl {
            rect: Rect::new(rect.x, y, rect.width, 150.0),
            scopes: self.state.color_tab.scopes.clone(),
        });
        y += 154.0 + section_spacing;

        // LUT
        commands.push(InspectorRenderCommand::SectionHeader {
            rect: Rect::new(rect.x, y, rect.width, 24.0),
            title: "LUT".to_string(),
            expanded: true,
        });
        y += 28.0

        commands.push(InspectorRenderCommand::LutControl {
            rect: Rect::new(rect.x, y, rect.width, 100.0),
            lut: self.state.color_tab.lut.clone(),
        });

        commands
    }

    fn render_effects_tab(&self, rect: Rect) -> Vec<InspectorRenderCommand> {
        let mut commands = Vec::new();
        let mut y = rect.y;
        let control_height = 28.0;

        // Search
        commands.push(InspectorRenderCommand::SearchControl {
            rect: Rect::new(rect.x, y, rect.width, control_height),
            placeholder: "Search effects...".to_string(),
            query: self.state.effects_tab.search_query.clone(),
        });
        y += control_height + 8.0;

        // Categories
        commands.push(InspectorRenderCommand::CategoryList {
            rect: Rect::new(rect.x, y, 150.0, rect.height - y - rect.y),
            categories: self.state.effects_tab.categories.iter().map(|c| c.name.clone()).collect(),
            selected: self.state.effects_tab.selected_category.clone(),
        });

        // Effect list (would be on right of categories)
        // Effect stack (at bottom)
        let stack_y = rect.y + 200.0;

        commands.push(InspectorRenderCommand::SectionHeader {
            rect: Rect::new(rect.x + 160.0, stack_y, rect.width - 160.0, 24.0),
            title: "Effect Stack".to_string(),
            expanded: true,
        });

        for (i, effect) in self.state.effects_tab.effect_stack.iter().enumerate() {
            commands.push(InspectorRenderCommand::EffectStackItem {
                rect: Rect::new(rect.x + 160.0, stack_y + 28.0 + i as f32 * 44.0, rect.width - 160.0, 40.0),
                effect: effect.clone(),
                index: i,
            });
        }

        commands
    }

    fn render_info_tab(&self, rect: Rect) -> Vec<InspectorRenderCommand> {
        let mut commands = Vec::new();
        let mut y = rect.y;
        let line_height = 24.0;

        let info = &self.state.info_tab;
        for (label, value) in [
            ("Name", info.name.as_str()),
            ("Duration", &format!("{} frames", info.duration)),
            ("Path", info.media_path.as_str()),
            ("Frame Rate", &format!("{} fps", info.frame_rate)),
            ("Resolution", info.resolution.as_str()),
            ("Codec", info.codec.as_str()),
            ("File Size", &format_bytes(info.file_size)),
            ("Created", info.created_date.as_str()),
            ("Modified", info.modified_date.as_str()),
        ] {
            commands.push(InspectorRenderCommand::InfoLine {
                rect: Rect::new(rect.x, y, rect.width, line_height),
                label: label.to_string(),
                value: value.to_string(),
            });
            y += line_height;
        }

        commands
    }

    fn render_metadata_tab(&self, rect: Rect) -> Vec<InspectorRenderCommand> {
        let mut commands = Vec::new();
        let mut y = rect.y;
        let line_height = 24.0;

        // Camera
        commands.push(InspectorRenderCommand::SectionHeader {
            rect: Rect::new(rect.x, y, rect.width, 24.0),
            title: "Camera".to_string(),
            expanded: true,
        });
        y += 28.0;

        let cam = &self.state.metadata_tab.camera;
        for (label, value) in [
            ("Make", cam.make.as_str()),
            ("Model", cam.model.as_str()),
            ("Lens", cam.lens.as_str()),
            ("ISO", &cam.iso.to_string()),
            ("Aperture", &format!("f/{:.1}", cam.aperture)),
            ("Shutter", cam.shutter_speed.as_str()),
            ("Focal Length", &format!("{:.1}mm", cam.focal_length)),
            ("White Balance", cam.white_balance.as_str()),
            ("Color Space", cam.color_space.as_str()),
        ] {
            if !value.is_empty() {
                commands.push(InspectorRenderCommand::InfoLine {
                    rect: Rect::new(rect.x, y, rect.width, line_height),
                    label: label.to_string(),
                    value: value.to_string(),
                });
                y += line_height;
            }
        }
        y += 8.0;

        // Audio
        commands.push(InspectorRenderCommand::SectionHeader {
            rect: Rect::new(rect.x, y, rect.width, 24.0),
            title: "Audio".to_string(),
            expanded: true,
        });
        y += 28.0;

        let aud = &self.state.metadata_tab.audio;
        for (label, value) in [
            ("Sample Rate", &format!("{} Hz", aud.sample_rate)),
            ("Channels", &aud.channels.to_string()),
            ("Bit Depth", &format!("{} bit", aud.bit_depth)),
            ("Codec", aud.codec.as_str()),
            ("Bit Rate", &format_bytes(aud.bit_rate)),
        ] {
            if !value.is_empty() {
                commands.push(InspectorRenderCommand::InfoLine {
                    rect: Rect::new(rect.x, y, rect.width, line_height),
                    label: label.to_string(),
                    value: value.to_string(),
                });
                y += line_height;
            }
        }

        commands
    }
}

/// Inspector render commands
#[derive(Debug, Clone)]
pub enum InspectorRenderCommand {
    TabBar { rect: Rect, tabs: Vec<(String, InspectorTab)>, active: InspectorTab },
    SectionHeader { rect: Rect, title: String, expanded: bool },
    SliderControl { rect: Rect, label: String, value: f32, min: f32, max: f32, unit: String },
    Vector2Control { rect: Rect, label: String, x: f32, y: f32, min: f32, max: f32 },
    DropdownControl { rect: Rect, label: String, selected: BlendMode, options: Vec<String> },
    CheckboxControl { rect: Rect, label: String, value: bool },
    ColorWheelControl { rect: Rect, label: String, wheel: ColorWheel },
    CurvesControl { rect: Rect, curves_state: CurvesState },
    ScopesControl { rect: Rect, scopes: ScopesState },
    LutControl { rect: Rect, lut: LutState },
    EqBandControl { rect: Rect, band: EqBand },
    EffectRackItem { rect: Rect, effect: AudioEffectState },
    EffectStackItem { rect: Rect, effect: EffectState, index: usize },
    SearchControl { rect: Rect, placeholder: String, query: String },
    CategoryList { rect: Rect, categories: Vec<String>, selected: Option<String> },
    InfoLine { rect: Rect, label: String, value: String },
    Button { rect: Rect, label: String },
}

/// Cached inspector parameters per item
#[derive(Debug, Clone)]
struct InspectorParameters {
    transform: TransformState,
    crop: CropState,
    opacity: f32,
    blend_mode: BlendMode,
    color_correction: ColorCorrectionState,
    audio: AudioTabState,
    color: ColorTabState,
}

impl InspectorParameters {
    fn from_clip(clip: &StoryClip) -> Self {
        Self {
            transform: TransformState::default(),
            crop: CropState::default(),
            opacity: 1.0,
            blend_mode: BlendMode::Normal,
            color_correction: ColorCorrectionState::default(),
            audio: AudioTabState::default(),
            color: ColorTabState::default(),
        }
    }

    fn from_connected_clip(clip: &ConnectedClip) -> Self {
        Self::from_clip(&StoryClip {
            id: clip.id,
            media_ref: clip.media_ref,
            name: clip.name.clone(),
            start: clip.anchor,
            duration: clip.duration,
            media_in: clip.media_in,
            media_out: clip.media_out,
            role: clip.role.clone(),
            is_gap: false,
            gap_color: None,
            compound_timeline_id: None,
        })
    }
}

fn format_bytes(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;

    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.2} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} bytes", bytes)
    }
}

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