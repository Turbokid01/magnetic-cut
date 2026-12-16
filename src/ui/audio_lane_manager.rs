//! Audio lane manager - Collapsible role lanes with solo/mute

use crate::model::*;
use std::collections::HashMap;
use uuid::Uuid;

/// Audio lane manager state
#[derive(Debug, Clone)]
pub struct AudioLaneState {
    pub lanes: HashMap<Role, LaneConfig>,
    pub primary_lane_height: f32,
    pub connected_video_height: f32,
    pub audio_lane_expanded_height: f32,
    pub audio_lane_collapsed_height: f32,
    pub role_label_width: f32,
    pub ruler_height: f32,
}

impl Default for AudioLaneState {
    fn default() -> Self {
        let mut lanes = HashMap::new();
        lanes.insert(Role::dialogue(), LaneConfig::default_dialogue());
        lanes.insert(Role::music(), LaneConfig::default_music());
        lanes.insert(Role::effects(), LaneConfig::default_effects());

        Self {
            lanes,
            primary_lane_height: 80.0,
            connected_video_height: 60.0,
            audio_lane_expanded_height: 60.0,
            audio_lane_collapsed_height: 24.0,
            role_label_width: 120.0,
            ruler_height: 32.0,
        }
    }
}

/// Configuration for a single audio lane
#[derive(Debug, Clone)]
pub struct LaneConfig {
    pub role: Role,
    pub visible: bool,
    pub expanded: bool,
    pub solo: bool,
    pub mute: bool,
    pub height: f32,
    pub color: [f32; 4],
    pub clip_count: usize,
    pub total_duration: FrameCount,
}

impl LaneConfig {
    pub fn default_dialogue() -> Self {
        Self {
            role: Role::dialogue(),
            visible: true,
            expanded: true,
            solo: false,
            mute: false,
            height: 60.0,
            color: [0.2, 0.78, 0.35, 1.0], // #34C759
            clip_count: 0,
            total_duration: 0,
        }
    }

    pub fn default_music() -> Self {
        Self {
            role: Role::music(),
            visible: true,
            expanded: true,
            solo: false,
            mute: false,
            height: 60.0,
            color: [1.0, 0.58, 0.0, 1.0], // #FF9500
            clip_count: 0,
            total_duration: 0,
        }
    }

    pub fn default_effects() -> Self {
        Self {
            role: Role::effects(),
            visible: true,
            expanded: true,
            solo: false,
            mute: false,
            height: 60.0,
            color: [1.0, 0.23, 0.19, 1.0], // #FF3B30
            clip_count: 0,
            total_duration: 0,
        }
    }

    pub fn effective_height(&self, state: &AudioLaneState) -> f32 {
        if !self.visible { return 0.0; }
        if self.expanded { self.height } else { state.audio_lane_collapsed_height }
    }
}

/// Computed lane layout
#[derive(Debug, Clone)]
pub struct LaneLayout {
    pub primary: LaneInfo,
    pub connected_video: Vec<LaneInfo>,
    pub audio: Vec<LaneInfo>,
    pub total_height: f32,
}

#[derive(Debug, Clone)]
pub struct LaneInfo {
    pub role: Option<Role>, // None for primary
    pub lane_index: i32,
    pub y_position: f32,
    pub height: f32,
    pub visible: bool,
    pub expanded: bool,
    pub solo: bool,
    pub mute: bool,
    pub color: [f32; 4],
    pub label: String,
    pub clip_count: usize,
}

/// Hit test result
#[derive(Debug, Clone)]
pub struct LaneHit {
    pub lane_info: LaneInfo,
    pub clip_id: Option<Uuid>,
    pub local_y: f32, // Y within lane
}

/// Audio lane manager
pub struct AudioLaneManager {
    state: AudioLaneState,
}

impl AudioLaneManager {
    pub fn new() -> Self {
        Self { state: AudioLaneState::default() }
    }

    pub fn state(&self) -> &AudioLaneState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut AudioLaneState {
        &mut self.state
    }

    /// Calculate layout for current timeline
    pub fn calculate_layout(
        &mut self,
        timeline: &Timeline,
        view_state: &TimelineViewState,
    ) -> LaneLayout {
        let mut layout = LaneLayout {
            primary: LaneInfo {
                role: None,
                lane_index: -1,
                y_position: self.state.ruler_height,
                height: self.state.primary_lane_height,
                visible: true,
                expanded: true,
                solo: false,
                mute: false,
                color: [0.15, 0.15, 0.18, 1.0],
                label: "Primary".to_string(),
                clip_count: timeline.primary.clips.len(),
            },
            connected_video: Vec::new(),
            audio: Vec::new(),
            total_height: 0.0,
        };

        // Update lane configs from view state
        self.sync_from_view_state(view_state);

        // Connected video lanes (above primary)
        let mut y = layout.primary.y_position - self.state.connected_video_height;
        let video_clips: HashMap<u32, Vec<&ConnectedClip>> = HashMap::new();
        // Group by lane_index

        // Audio lanes (below primary)
        y = layout.primary.y_position + self.state.primary_lane_height + 4.0;

        let role_order = [Role::dialogue(), Role::music(), Role::effects()];

        for role in role_order {
            let Some(config) = self.state.lanes.get(&role) else { continue };
            if !config.visible { continue; }

            let clips: Vec<&ConnectedClip> = timeline.connected_clips.iter()
                .filter(|c| c.role == role)
                .collect();

            let height = config.effective_height(&self.state);
            let label = if config.expanded { role.0.clone() } else { format!("{} ({})", role.0, clips.len()) };

            let lane = LaneInfo {
                role: Some(role.clone()),
                lane_index: config.height as i32, // placeholder
                y_position: y,
                height,
                visible: config.visible,
                expanded: config.expanded,
                solo: config.solo,
                mute: config.mute,
                color: config.color,
                label,
                clip_count: clips.len(),
            };

            y += height + 2.0;
            layout.audio.push(lane);
        }

        layout.total_height = y + 4.0;
        layout
    }

    fn sync_from_view_state(&mut self, view_state: &TimelineViewState) {
        for role in &view_state.expanded_roles {
            if let Some(config) = self.state.lanes.get_mut(role) {
                config.expanded = true;
            }
        }

        // Note: view_state doesn't have solo/mute - would need to be added
    }

    /// Toggle lane visibility
    pub fn toggle_visibility(&mut self, role: &Role) {
        if let Some(config) = self.state.lanes.get_mut(role) {
            config.visible = !config.visible;
        }
    }

    /// Toggle lane expanded state
    pub fn toggle_expanded(&mut self, role: &Role) {
        if let Some(config) = self.state.lanes.get_mut(role) {
            config.expanded = !config.expanded;
        }
    }

    /// Set solo state (exclusive)
    pub fn set_solo(&mut self, role: &Role, solo: bool) {
        if solo {
            // Turn off solo for all other lanes
            for config in self.state.lanes.values_mut() {
                config.solo = false;
            }
        }
        if let Some(config) = self.state.lanes.get_mut(role) {
            config.solo = solo;
        }
    }

    /// Set mute state
    pub fn set_mute(&mut self, role: &Role, mute: bool) {
        if let Some(config) = self.state.lanes.get_mut(role) {
            config.mute = mute;
        }
    }

    /// Set lane height
    pub fn set_height(&mut self, role: &Role, height: f32) {
        if let Some(config) = self.state.lanes.get_mut(role) {
            config.height = height.clamp(32.0, 200.0);
        }
    }

    /// Hit test - which lane at Y position
    pub fn hit_test(&self, layout: &LaneLayout, y: f32) -> Option<LaneHit> {
        // Check primary
        if layout.primary.visible && y >= layout.primary.y_position && y < layout.primary.y_position + layout.primary.height {
            return Some(LaneHit {
                lane_info: layout.primary.clone(),
                clip_id: None,
                local_y: y - layout.primary.y_position,
            });
        }

        // Check connected video
        for lane in &layout.connected_video {
            if lane.visible && y >= lane.y_position && y < lane.y_position + lane.height {
                return Some(LaneHit {
                    lane_info: lane.clone(),
                    clip_id: None, // Would check clip at local_y
                    local_y: y - lane.y_position,
                });
            }
        }

        // Check audio lanes
        for lane in &layout.audio {
            if lane.visible && y >= lane.y_position && y < lane.y_position + lane.height {
                return Some(LaneHit {
                    lane_info: lane.clone(),
                    clip_id: None,
                    local_y: y - lane.y_position,
                });
            }
        }

        None
    }

    /// Get render commands for lanes
    pub fn render_lanes(&self, layout: &LaneLayout, viewport: &crate::render::timeline_renderer::Viewport) -> Vec<LaneRenderCommand> {
        let mut commands = Vec::new();

        // Primary lane background
        commands.push(LaneRenderCommand::LaneBackground {
            rect: crate::render::timeline_renderer::Rect::new(
                0.0,
                layout.primary.y_position,
                viewport.canvas_width,
                layout.primary.height,
            ),
            color: layout.primary.color,
        });

        // Primary lane divider
        commands.push(LaneRenderCommand::LaneDivider {
            rect: crate::render::timeline_renderer::Rect::new(
                0.0,
                layout.primary.y_position + layout.primary.height,
                viewport.canvas_width,
                2.0,
            ),
            color: [0.3, 0.3, 0.35, 1.0],
        });

        // Connected video lanes
        for lane in &layout.connected_video {
            commands.push(LaneRenderCommand::LaneBackground {
                rect: crate::render::timeline_renderer::Rect::new(
                    0.0,
                    lane.y_position,
                    viewport.canvas_width,
                    lane.height,
                ),
                color: lane.color,
            });
            commands.push(LaneRenderCommand::LaneDivider { ... });
        }

        // Audio lanes
        for lane in &layout.audio {
            // Role label
            commands.push(LaneRenderCommand::RoleLabel {
                rect: crate::render::timeline_renderer::Rect::new(
                    0.0,
                    lane.y_position,
                    self.state.role_label_width,
                    lane.height,
                ),
                label: lane.label.clone(),
                color: lane.color,
                solo: lane.solo,
                mute: lane.mute,
                expanded: lane.expanded,
            });

            // Lane background
            let bg_color = if lane.expanded {
                [0.12, 0.12, 0.15, 1.0]
            } else {
                // Darker when collapsed
                [
                    lane.color[0] * 0.3,
                    lane.color[1] * 0.3,
                    lane.color[2] * 0.3,
                    1.0,
                ]
            };

            commands.push(LaneRenderCommand::LaneBackground {
                rect: crate::render::timeline_renderer::Rect::new(
                    self.state.role_label_width,
                    lane.y_position,
                    viewport.canvas_width - self.state.role_label_width,
                    lane.height,
                ),
                color: bg_color,
            });

            // Solo/Mute indicators
            if lane.solo {
                commands.push(LaneRenderCommand::SoloIndicator {
                    rect: crate::render::timeline_renderer::Rect::new(
                        self.state.role_label_width - 16.0,
                        lane.y_position + 4.0,
                        12.0,
                        12.0,
                    ),
                });
            }
            if lane.mute {
                commands.push(LaneRenderCommand::MuteIndicator { ... });
            }

            // Expand/collapse chevron
            commands.push(LaneRenderCommand::ExpandChevron {
                rect: crate::render::timeline_renderer::Rect::new(
                    self.state.role_label_width - 32.0,
                    lane.y_position + lane.height * 0.5 - 8.0,
                    16.0,
                    16.0,
                },
                expanded: lane.expanded,
            });

            // Lane divider
            commands.push(LaneRenderCommand::LaneDivider { ... });
        }

        commands
    }
}

/// Lane render commands
#[derive(Debug, Clone)]
pub enum LaneRenderCommand {
    LaneBackground { rect: crate::render::timeline_renderer::Rect, color: [f32; 4] },
    LaneDivider { rect: crate::render::timeline_renderer::Rect, color: [f32; 4] },
    RoleLabel { rect: crate::render::timeline_renderer::Rect, label: String, color: [f32; 4], solo: bool, mute: bool, expanded: bool },
    SoloIndicator { rect: crate::render::timeline_renderer::Rect },
    MuteIndicator { rect: crate::render::timeline_renderer::Rect },
    ExpandChevron { rect: crate::render::timeline_renderer::Rect, expanded: bool },
}

use std::collections::HashMap;