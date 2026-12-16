//! Core type definitions for the video editor data model

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Frame-accurate time representation (non-negative integer frames at project frame rate)
pub type FrameCount = u64;

/// Timecode in "HH:MM:SS:FF" format
pub type Timecode = String;

/// Media type classification
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MediaType {
    Video,
    Audio,
    Image,
}

/// Project settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectSettings {
    pub frame_rate: u32,
    pub resolution: Resolution,
    pub audio_sample_rate: u32,
    pub color_space: String,
}

impl Default for ProjectSettings {
    fn default() -> Self {
        Self {
            frame_rate: 30,
            resolution: Resolution::hd(),
            audio_sample_rate: 48000,
            color_space: "Rec.709".to_string(),
        }
    }
}

/// Video resolution
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Resolution {
    pub width: u32,
    pub height: u32,
}

impl Resolution {
    pub fn hd() -> Self {
        Self { width: 1920, height: 1080 }
    }
    pub fn uhd_4k() -> Self {
        Self { width: 3840, height: 2160 }
    }
    pub fn aspect_ratio(&self) -> f32 {
        self.width as f32 / self.height as f32
    }
}

/// Media reference (source file + metadata)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaRef {
    pub id: Uuid,
    pub path: String,
    pub media_type: MediaType,
    pub duration: FrameCount,
    pub metadata: MediaMetadata,
}

/// Media metadata extracted from file
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MediaMetadata {
    pub frame_rate: Option<u32>,
    pub resolution: Option<Resolution>,
    pub audio_channels: Option<u32>,
    pub duration_seconds: Option<f64>,
    pub codec: Option<String>,
    pub bit_rate: Option<u64>,
}

/// Role classification for clips (video/audio/titles/etc.)
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Role(pub String);

impl Role {
    pub fn video() -> Self {
        Self("video".to_string())
    }
    pub fn dialogue() -> Self {
        Self("dialogue".to_string())
    }
    pub fn music() -> Self {
        Self("music".to_string())
    }
    pub fn effects() -> Self {
        Self("effects".to_string())
    }
    pub fn titles() -> Self {
        Self("titles".to_string())
    }
    pub fn caption() -> Self {
        Self("caption".to_string())
    }
    pub fn custom(name: impl Into<String>) -> Self {
        Self(name.into())
    }
}

impl std::fmt::Display for Role {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for Role {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(s.to_string()))
    }
}

/// Role definition with UI properties
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoleDefinition {
    pub name: Role,
    pub color: String,
    pub is_audio: bool,
    pub default_lane: i32,
    pub soloable: bool,
    pub mutable: bool,
}

impl RoleDefinition {
    pub fn default_roles() -> HashMap<Role, RoleDefinition> {
        let mut roles = HashMap::new();
        roles.insert(
            Role::video(),
            RoleDefinition {
                name: Role::video(),
                color: "#007AFF".to_string(),
                is_audio: false,
                default_lane: -1,
                soloable: false,
                mutable: false,
            },
        );
        roles.insert(
            Role::dialogue(),
            RoleDefinition {
                name: Role::dialogue(),
                color: "#34C759".to_string(),
                is_audio: true,
                default_lane: 0,
                soloable: true,
                mutable: true,
            },
        );
        roles.insert(
            Role::music(),
            RoleDefinition {
                name: Role::music(),
                color: "#FF9500".to_string(),
                is_audio: true,
                default_lane: 1,
                soloable: true,
                mutable: true,
            },
        );
        roles.insert(
            Role::effects(),
            RoleDefinition {
                name: Role::effects(),
                color: "#FF3B30".to_string(),
                is_audio: true,
                default_lane: 2,
                soloable: true,
                mutable: true,
            },
        );
        roles.insert(
            Role::titles(),
            RoleDefinition {
                name: Role::titles(),
                color: "#AF52DE".to_string(),
                is_audio: false,
                default_lane: 3,
                soloable: false,
                mutable: true,
            },
        );
        roles
    }
}

/// Connection type for connected clips
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ConnectionType {
    Video,
    Audio,
    Title,
    Effect,
}

/// Tool mode for editing
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ToolMode {
    Select,
    Position,
    Trim,
    Blade,
    Hand,
    Zoom,
}

/// Trim operation type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TrimType {
    Roll,
    Slip,
    Slide,
    Extend,
}

/// Edit point edge
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Edge {
    Start,
    End,
}

/// Playback direction
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    Forward = 1,
    Reverse = -1,
}

/// Selection state
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SelectionState {
    pub clips: Vec<Uuid>,
    pub range: Option<FrameRange>,
    pub edit_points: Vec<EditPoint>,
}

/// Frame range (inclusive start, exclusive end)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FrameRange {
    pub start: FrameCount,
    pub end: FrameCount,
}

impl FrameRange {
    pub fn new(start: FrameCount, end: FrameCount) -> Self {
        Self { start, end }
    }
    pub fn duration(&self) -> FrameCount {
        self.end.saturating_sub(self.start)
    }
    pub fn contains(&self, frame: FrameCount) -> bool {
        frame >= self.start && frame < self.end
    }
}

/// Edit point for trimming operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditPoint {
    pub timeline_id: Uuid,
    pub clip_id: Uuid,
    pub edge: Edge,
    pub frame: FrameCount,
}

/// Marker on timeline
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Marker {
    pub id: Uuid,
    pub frame: FrameCount,
    pub name: String,
    pub color: String,
    pub note: Option<String>,
}