//! Timeline data model: Primary storyline, connected clips, secondary storylines, compound clips

use super::types::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Base clip on a storyline (primary or secondary)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoryClip {
    pub id: Uuid,
    pub media_ref: Uuid,
    pub name: String,
    pub start: FrameCount,
    pub duration: FrameCount,
    pub media_in: FrameCount,
    pub media_out: FrameCount,
    pub role: Role,
    pub is_gap: bool,
    pub gap_color: Option<String>,
    pub compound_timeline_id: Option<Uuid>,
}

impl StoryClip {
    pub fn new(
        media_ref: Uuid,
        name: String,
        start: FrameCount,
        duration: FrameCount,
        media_in: FrameCount,
        media_out: FrameCount,
        role: Role,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            media_ref,
            name,
            start,
            duration,
            media_in,
            media_out,
            role,
            is_gap: false,
            gap_color: None,
            compound_timeline_id: None,
        }
    }

    pub fn gap(start: FrameCount, duration: FrameCount, color: Option<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            media_ref: Uuid::nil(),
            name: "Gap".to_string(),
            start,
            duration,
            media_in: 0,
            media_out: 0,
            role: Role::video(),
            is_gap: true,
            gap_color: color,
            compound_timeline_id: None,
        }
    }

    pub fn end(&self) -> FrameCount {
        self.start + self.duration
    }

    pub fn media_duration(&self) -> FrameCount {
        self.media_out.saturating_sub(self.media_in)
    }

    pub fn set_start(&mut self, new_start: FrameCount) {
        self.start = new_start;
    }

    pub fn set_duration(&mut self, new_duration: FrameCount) {
        self.duration = new_duration;
    }
}

/// Primary storyline (the magnetic spine)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrimaryStoryline {
    pub id: Uuid,
    pub clips: Vec<StoryClip>,
}

impl PrimaryStoryline {
    pub fn new() -> Self {
        Self {
            id: Uuid::new_v4(),
            clips: Vec::new(),
        }
    }

    pub fn total_duration(&self) -> FrameCount {
        self.clips.last().map(|c| c.end()).unwrap_or(0)
    }

    pub fn clip_at(&self, frame: FrameCount) -> Option<&StoryClip> {
        self.clips.iter().find(|c| c.start <= frame && frame < c.end())
    }

    pub fn clip_at_mut(&mut self, frame: FrameCount) -> Option<&mut StoryClip> {
        self.clips.iter_mut().find(|c| c.start <= frame && frame < c.end())
    }

    pub fn clip_index_at(&self, frame: FrameCount) -> Option<usize> {
        self.clips.iter().position(|c| c.start <= frame && frame < c.end())
    }

    pub fn clip_by_id(&self, id: Uuid) -> Option<&StoryClip> {
        self.clips.iter().find(|c| c.id == id)
    }

    pub fn clip_by_id_mut(&mut self, id: Uuid) -> Option<&mut StoryClip> {
        self.clips.iter_mut().find(|c| c.id == id)
    }

    pub fn clip_index_by_id(&self, id: Uuid) -> Option<usize> {
        self.clips.iter().position(|c| c.id == id)
    }

    pub fn edit_points(&self) -> Vec<FrameCount> {
        let mut points = vec![0];
        for clip in &self.clips {
            points.push(clip.end());
        }
        points
    }

    /// Insert clip at frame position, rippling subsequent clips
    pub fn ripple_insert(&mut self, mut clip: StoryClip, at: FrameCount) {
        clip.start = at;
        let delta = clip.duration;

        // Ripple subsequent clips
        for c in &mut self.clips {
            if c.start >= at {
                c.start += delta;
            }
        }

        // Insert in sorted order
        let insert_idx = self.clips.partition_point(|c| c.start < at);
        self.clips.insert(insert_idx, clip);
    }

    /// Remove clip and ripple close the gap
    pub fn ripple_delete(&mut self, clip_id: Uuid) -> Option<StoryClip> {
        let idx = self.clip_index_by_id(clip_id)?;
        let clip = self.clips.remove(idx);
        let delta = clip.duration;

        // Ripple subsequent clips left
        for c in &mut self.clips[idx..] {
            c.start = c.start.saturating_sub(delta);
        }

        Some(clip)
    }

    /// Ripple trim: change clip duration, ripple subsequent clips
    pub fn ripple_trim(&mut self, clip_id: Uuid, new_duration: FrameCount, edge: Edge) -> bool {
        let idx = match self.clip_index_by_id(clip_id) {
            Some(i) => i,
            None => return false,
        };

        let clip = &mut self.clips[idx];
        let old_duration = clip.duration;
        let delta = new_duration as i64 - old_duration as i64;

        match edge {
            Edge::Start => {
                clip.start = clip.start.saturating_add_signed(delta);
                clip.duration = new_duration;
                clip.media_in = clip.media_in.saturating_add_signed(delta);
            }
            Edge::End => {
                clip.duration = new_duration;
                clip.media_out = clip.media_out.saturating_add_signed(delta);
            }
        }

        // Ripple subsequent clips
        if delta != 0 {
            for c in &mut self.clips[idx + 1..] {
                c.start = c.start.saturating_add_signed(delta);
            }
        }

        true
    }

    /// Roll edit: move edit point between two adjacent clips
    pub fn roll_edit(&mut self, edit_point_idx: usize, delta: i64) -> bool {
        if edit_point_idx == 0 || edit_point_idx >= self.clips.len() {
            return false;
        }

        let left = &mut self.clips[edit_point_idx - 1];
        let right = &mut self.clips[edit_point_idx];

        // Left clip loses/gains from end, right clip loses/gains from start
        let left_max_change = left.duration as i64;
        let right_max_change = right.duration as i64;

        let actual_delta = delta.clamp(-left_max_change, right_max_change);

        left.duration = (left.duration as i64 + actual_delta) as FrameCount;
        left.media_out = left.media_out.saturating_add_signed(actual_delta);

        right.start = right.start.saturating_add_signed(-actual_delta);
        right.duration = (right.duration as i64 - actual_delta) as FrameCount;
        right.media_in = right.media_in.saturating_add_signed(-actual_delta);

        // Ripple subsequent clips
        for c in &mut self.clips[edit_point_idx + 1..] {
            c.start = c.start.saturating_add_signed(-actual_delta);
        }

        true
    }
}

impl Default for PrimaryStoryline {
    fn default() -> Self {
        Self::new()
    }
}

/// Connected clip anchored to primary storyline
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectedClip {
    pub id: Uuid,
    pub media_ref: Uuid,
    pub name: String,
    pub anchor: FrameCount,      // Frame on primary storyline
    pub offset: FrameCount,      // Offset from anchor (can be negative conceptually, stored as unsigned with separate sign)
    pub offset_negative: bool,   // True if offset is negative (before anchor)
    pub duration: FrameCount,
    pub media_in: FrameCount,
    pub media_out: FrameCount,
    pub role: Role,
    pub lane_index: u32,
    pub connection_type: ConnectionType,
}

impl ConnectedClip {
    pub fn new(
        media_ref: Uuid,
        name: String,
        anchor: FrameCount,
        offset: FrameCount,
        offset_negative: bool,
        duration: FrameCount,
        media_in: FrameCount,
        media_out: FrameCount,
        role: Role,
        lane_index: u32,
        connection_type: ConnectionType,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            media_ref,
            name,
            anchor,
            offset,
            offset_negative,
            duration,
            media_in,
            media_out,
            role,
            lane_index,
            connection_type,
        }
    }

    pub fn absolute_position(&self, primary_start: FrameCount) -> FrameCount {
        let anchor_abs = primary_start + self.anchor;
        if self.offset_negative {
            anchor_abs.saturating_sub(self.offset)
        } else {
            anchor_abs + self.offset
        }
    }

    pub fn end(&self, primary_start: FrameCount) -> FrameCount {
        self.absolute_position(primary_start) + self.duration
    }
}

/// Secondary storyline (connected storyline with its own magnetic timeline)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecondaryStoryline {
    pub id: Uuid,
    pub anchor: FrameCount,
    pub offset: FrameCount,
    pub offset_negative: bool,
    pub clips: Vec<StoryClip>,
    pub lane_index: u32,
    pub role: Role,
}

impl SecondaryStoryline {
    pub fn new(anchor: FrameCount, role: Role, lane_index: u32) -> Self {
        Self {
            id: Uuid::new_v4(),
            anchor,
            offset: 0,
            offset_negative: false,
            clips: Vec::new(),
            lane_index,
            role,
        }
    }

    pub fn total_duration(&self) -> FrameCount {
        self.clips.last().map(|c| c.end()).unwrap_or(0)
    }

    pub fn absolute_start(&self, primary_start: FrameCount) -> FrameCount {
        let anchor_abs = primary_start + self.anchor;
        if self.offset_negative {
            anchor_abs.saturating_sub(self.offset)
        } else {
            anchor_abs + self.offset
        }
    }

    pub fn ripple_insert(&mut self, mut clip: StoryClip, at: FrameCount) {
        clip.start = at;
        let delta = clip.duration;

        for c in &mut self.clips {
            if c.start >= at {
                c.start += delta;
            }
        }

        let insert_idx = self.clips.partition_point(|c| c.start < at);
        self.clips.insert(insert_idx, clip);
    }

    pub fn ripple_delete(&mut self, clip_id: Uuid) -> Option<StoryClip> {
        let idx = self.clips.iter().position(|c| c.id == clip_id)?;
        let clip = self.clips.remove(idx);
        let delta = clip.duration;

        for c in &mut self.clips[idx..] {
            c.start = c.start.saturating_sub(delta);
        }

        Some(clip)
    }
}

/// Compound clip (nested timeline)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompoundClip {
    pub id: Uuid,
    pub name: String,
    pub timeline: Timeline,
    pub media_in: FrameCount,
    pub media_out: FrameCount,
}

impl CompoundClip {
    pub fn new(name: String, timeline: Timeline) -> Self {
        let duration = timeline.duration();
        Self {
            id: Uuid::new_v4(),
            name,
            timeline,
            media_in: 0,
            media_out: duration,
        }
    }

    pub fn duration(&self) -> FrameCount {
        self.media_out.saturating_sub(self.media_in)
    }
}

/// Complete timeline with all components
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Timeline {
    pub id: Uuid,
    pub name: String,
    pub settings: ProjectSettings,
    pub primary: PrimaryStoryline,
    pub connected_clips: Vec<ConnectedClip>,
    pub secondary_storylines: Vec<SecondaryStoryline>,
    pub compound_clips: Vec<CompoundClip>,
    pub roles: HashMap<Role, RoleDefinition>,
    pub selection: SelectionState,
    pub playhead: FrameCount,
    pub markers: Vec<Marker>,
}

impl Timeline {
    pub fn new(name: String, settings: ProjectSettings) -> Self {
        Self {
            id: Uuid::new_v4(),
            name,
            settings,
            primary: PrimaryStoryline::new(),
            connected_clips: Vec::new(),
            secondary_storylines: Vec::new(),
            compound_clips: Vec::new(),
            roles: RoleDefinition::default_roles(),
            selection: SelectionState::default(),
            playhead: 0,
            markers: Vec::new(),
        }
    }

    pub fn duration(&self) -> FrameCount {
        self.primary.total_duration()
    }

    pub fn clip_at(&self, frame: FrameCount) -> Option<&StoryClip> {
        self.primary.clip_at(frame)
    }

    pub fn connected_clips_at(&self, anchor: FrameCount) -> Vec<&ConnectedClip> {
        self.connected_clips
            .iter()
            .filter(|c| c.anchor == anchor)
            .collect()
    }

    pub fn get_media_ref(&self, id: Uuid) -> Option<&MediaRef> {
        // This would need a media pool - placeholder for now
        None
    }
}

impl Default for Timeline {
    fn default() -> Self {
        Self::new("Untitled".to_string(), ProjectSettings::default())
    }
}

/// Project file containing all timelines and media
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub version: u32,
    pub id: Uuid,
    pub name: String,
    pub created: chrono::DateTime<chrono::Utc>,
    pub modified: chrono::DateTime<chrono::Utc>,
    pub settings: ProjectSettings,
    pub media: Vec<MediaRef>,
    pub timelines: HashMap<Uuid, Timeline>,
    pub active_timeline: Uuid,
    pub window_state: WindowState,
}

impl Project {
    pub fn new(name: String, settings: ProjectSettings) -> Self {
        let mut timelines = HashMap::new();
        let main_timeline = Timeline::new("Main Timeline".to_string(), settings.clone());
        let main_id = main_timeline.id;
        timelines.insert(main_id, main_timeline);

        Self {
            version: 1,
            id: Uuid::new_v4(),
            name,
            created: chrono::Utc::now(),
            modified: chrono::Utc::now(),
            settings,
            media: Vec::new(),
            timelines,
            active_timeline: main_id,
            window_state: WindowState::default(),
        }
    }

    pub fn active_timeline(&self) -> Option<&Timeline> {
        self.timelines.get(&self.active_timeline)
    }

    pub fn active_timeline_mut(&mut self) -> Option<&mut Timeline> {
        self.timelines.get_mut(&self.active_timeline)
    }
}

/// Window UI state
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WindowState {
    pub media_browser: MediaBrowserState,
    pub preview_viewer: PreviewViewerState,
    pub inspector: InspectorState,
    pub timeline: TimelineViewState,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaBrowserState {
    pub view_mode: ViewMode,
    pub sort_by: SortBy,
    pub filter: MediaFilter,
    pub filmstrip_interval: FrameCount,
    pub selected_clips: Vec<Uuid>,
    pub browser_in_point: Option<FrameCount>,
    pub browser_out_point: Option<FrameCount>,
}

impl Default for MediaBrowserState {
    fn default() -> Self {
        Self {
            view_mode: ViewMode::Filmstrip,
            sort_by: SortBy::Date,
            filter: MediaFilter::default(),
            filmstrip_interval: 150,
            selected_clips: Vec::new(),
            browser_in_point: None,
            browser_out_point: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ViewMode {
    List,
    Filmstrip,
    Grid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SortBy {
    Name,
    Date,
    Duration,
    Type,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MediaFilter {
    pub media_type: Option<MediaType>,
    pub keyword: Option<String>,
    pub rating: Option<Rating>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Rating {
    Favorite,
    Rejected,
    None,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreviewViewerState {
    pub source: ViewerSource,
    pub timecode_format: TimecodeFormat,
    pub show_timecode: bool,
    pub transport: TransportState,
    pub overlays: OverlayState,
    pub playback_quality: PlaybackQuality,
    pub color_space: String,
    pub lut: Option<String>,
}

impl Default for PreviewViewerState {
    fn default() -> Self {
        Self {
            source: ViewerSource::Timeline,
            timecode_format: TimecodeFormat::Timecode,
            show_timecode: true,
            transport: TransportState::default(),
            overlays: OverlayState::default(),
            playback_quality: PlaybackQuality::Full,
            color_space: "Rec.709".to_string(),
            lut: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ViewerSource {
    Timeline,
    Browser,
    Source,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TimecodeFormat {
    Timecode,
    Frames,
    Seconds,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TransportState {
    pub playhead: FrameCount,
    pub duration: FrameCount,
    pub in_point: Option<FrameCount>,
    pub out_point: Option<FrameCount>,
    pub loop_playback: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OverlayState {
    pub safe_zones: bool,
    pub guides: bool,
    pub audio_meters: bool,
    pub timecode_burn_in: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PlaybackQuality {
    Full,
    Half,
    Proxy,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InspectorState {
    pub active_tab: InspectorTab,
    pub selected_items: Vec<Uuid>,
}

impl Default for InspectorState {
    fn default() -> Self {
        Self {
            active_tab: InspectorTab::Video,
            selected_items: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InspectorTab {
    Video,
    Audio,
    Color,
    Effects,
    Info,
    Metadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimelineViewState {
    pub zoom_level: f64,
    pub min_zoom: f64,
    pub max_zoom: f64,
    pub scroll_x: FrameCount,
    pub show_audio_lanes: bool,
    pub expanded_roles: Vec<Role>,
    pub lane_heights: HashMap<Role, f64>,
    pub show_waveforms: bool,
    pub show_filmstrips: bool,
    pub clip_name_visibility: ClipNameVisibility,
    pub playhead_position: FrameCount,
    pub playhead_locked: bool,
    pub selection: SelectionState,
    pub skim_position: Option<FrameCount>,
    pub markers: Vec<Marker>,
}

impl Default for TimelineViewState {
    fn default() -> Self {
        Self {
            zoom_level: 30.0,
            min_zoom: 1.0,
            max_zoom: 500.0,
            scroll_x: 0,
            show_audio_lanes: true,
            expanded_roles: vec![Role::dialogue(), Role::music(), Role::effects()],
            lane_heights: HashMap::new(),
            show_waveforms: true,
            show_filmstrips: true,
            clip_name_visibility: ClipNameVisibility::Auto,
            playhead_position: 0,
            playhead_locked: true,
            selection: SelectionState::default(),
            skim_position: None,
            markers: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ClipNameVisibility {
    Always,
    Auto,
    Never,
}