//! Timeline canvas renderer - Metal/Vulkan abstraction via wgpu

use crate::model::*;
use crate::engine::MediaEngine;
use std::collections::HashMap;
use uuid::Uuid;

/// Render commands for a frame
#[derive(Debug, Clone)]
pub struct RenderCommand {
    pub command_type: RenderCommandType,
    pub clip_id: Option<Uuid>,
    pub lane_index: i32,
    pub rect: Rect,
    pub color: [f32; 4],
    pub texture_id: Option<u64>,
    pub waveform_data: Option<Vec<f32>>,
    pub filmstrip_frames: Option<Vec<FilmstripFrame>>,
    pub text: Option<String>,
    pub font_size: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderCommandType {
    ClipBackground,
    ClipWaveform,
    ClipFilmstrip,
    ClipLabel,
    GapClip,
    ConnectedClip,
    Playhead,
    SelectionRect,
    EditPoint,
    TimecodeRuler,
    LaneDivider,
    RoleLabel,
    AudioMeter,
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

    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && px < self.x + self.width && py >= self.y && py < self.y + self.height
    }
}

#[derive(Debug, Clone)]
pub struct FilmstripFrame {
    pub frame: FrameCount,
    pub texture_id: u64,
    pub rect: Rect,
}

#[derive(Debug, Clone)]
pub struct ClipRenderData {
    pub id: Uuid,
    pub rect: Rect,
    pub color: [f32; 4],
    pub texture_id: Option<u64>,
    pub waveform_data: Option<Vec<f32>>,
    pub filmstrip_frames: Option<Vec<FilmstripFrame>>,
    pub label: String,
    pub is_gap: bool,
    pub role: Role,
}

#[derive(Debug, Clone)]
pub struct LaneRenderData {
    pub role: Role,
    pub lane_index: i32,
    pub y_position: f32,
    pub height: f32,
    pub clips: Vec<ClipRenderData>,
    pub is_expanded: bool,
    pub is_solo: bool,
    pub is_mute: bool,
    pub color: [f32; 4],
}

#[derive(Debug, Clone)]
pub struct Viewport {
    pub zoom_level: f64,      // frames per pixel
    pub scroll_x: FrameCount, // leftmost visible frame
    pub visible_range: FrameRange,
    pub canvas_width: f32,
    pub canvas_height: f32,
}

impl Viewport {
    pub fn new(zoom_level: f64, scroll_x: FrameCount, canvas_width: f32, canvas_height: f32, timeline_duration: FrameCount) -> Self {
        let visible_frames = (canvas_width as f64 * zoom_level) as FrameCount;
        let visible_range = FrameRange::new(scroll_x, (scroll_x + visible_frames).min(timeline_duration));
        Self {
            zoom_level,
            scroll_x,
            visible_range,
            canvas_width,
            canvas_height,
        }
    }

    pub fn frame_to_x(&self, frame: FrameCount) -> f32 {
        ((frame as f64 - self.scroll_x as f64) / self.zoom_level) as f32
    }

    pub fn x_to_frame(&self, x: f32) -> FrameCount {
        (self.scroll_x as f64 + x as f64 * self.zoom_level) as FrameCount
    }

    pub fn duration_to_width(&self, duration: FrameCount) -> f32 {
        (duration as f64 / self.zoom_level) as f32
    }
}

/// Color palette for roles
fn role_color(role: &Role) -> [f32; 4] {
    let hex = match role.0.as_str() {
        "video" => "#007AFF",
        "dialogue" => "#34C759",
        "music" => "#FF9500",
        "effects" => "#FF3B30",
        "titles" => "#AF52DE",
        "caption" => "#5856D6",
        _ => "#8E8E93",
    };
    hex_to_rgba(hex)
}

fn hex_to_rgba(hex: &str) -> [f32; 4] {
    let hex = hex.trim_start_matches('#');
    let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(128) as f32 / 255.0;
    let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(128) as f32 / 255.0;
    let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(128) as f32 / 255.0;
    [r, g, b, 1.0]
}

fn lighten(color: [f32; 4], factor: f32) -> [f32; 4] [
    [
        (color[0] + (1.0 - color[0]) * factor).min(1.0),
        (color[1] + (1.0 - color[1]) * factor).min(1.0),
        (color[2] + (1.0 - color[2]) * factor).min(1.0),
        color[3],
    ]
]

fn darken(color: [f32; 4], factor: f32) -> [f32; 4] {
    [
        color[0] * (1.0 - factor),
        color[1] * (1.0 - factor),
        color[2] * (1.0 - factor),
        color[3],
    ]
}

/// Main timeline renderer
pub struct TimelineRenderer {
    // wgpu resources (simplified - actual implementation would use wgpu)
    clip_pipeline: Option<u64>,      // Pipeline handle
    waveform_pipeline: Option<u64>,
    filmstrip_pipeline: Option<u64>,
    text_pipeline: Option<u64>,
    line_pipeline: Option<u64>,
    uniform_buffer: Option<u64>,

    // Texture cache
    texture_cache: HashMap<Uuid, u64>,
    next_texture_id: u64,

    // Font atlas
    font_atlas: Option<u64>,

    // Dimensions
    primary_lane_height: f32,
    connected_lane_height: f32,
    audio_lane_height: f32,
    audio_lane_collapsed_height: f32,
    ruler_height: f32,
}

impl Default for TimelineRenderer {
    fn default() -> Self {
        Self {
            clip_pipeline: None,
            waveform_pipeline: None,
            filmstrip_pipeline: None,
            text_pipeline: None,
            line_pipeline: None,
            uniform_buffer: None,
            texture_cache: HashMap::new(),
            next_texture_id: 1,
            font_atlas: None,
            primary_lane_height: 80.0,
            connected_lane_height: 60.0,
            audio_lane_height: 60.0,
            audio_lane_collapsed_height: 24.0,
            ruler_height: 32.0,
        }
    }
}

impl TimelineRenderer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Initialize GPU resources (called once)
    pub fn initialize(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        // Create pipelines, uniform buffers, font atlas
        // This is a placeholder - actual implementation uses wgpu
    }

    /// Prepare render commands for a frame
    pub fn prepare_frame(
        &mut self,
        timeline: &Timeline,
        view_state: &TimelineViewState,
        media_engine: &MediaEngine,
    ) -> Vec<RenderCommand> {
        let mut commands = Vec::new();
        let viewport = self.create_viewport(view_state, timeline.duration());

        // 1. Timecode ruler at top
        commands.extend(self.render_timecode_ruler(&viewport, &timeline.settings));

        // 2. Primary storyline lane
        let primary_y = self.ruler_height;
        commands.extend(self.render_primary_storyline(
            &timeline.primary,
            primary_y,
            &viewport,
            &view_state,
            media_engine,
        ));

        // 3. Connected video lanes (above primary)
        let mut y = primary_y - self.connected_lane_height;
        let video_connected: Vec<_> = timeline.connected_clips.iter()
            .filter(|c| !c.role.0.starts_with("audio") && c.role != Role::dialogue() && c.role != Role::music() && c.role != Role::effects())
            .collect();

        if !video_connected.is_empty() {
            commands.extend(self.render_connected_lane(
                &video_connected,
                y,
                &viewport,
                false, // not audio
                media_engine,
            ));
            y -= self.connected_lane_height;
        }

        // 4. Audio lanes (below primary)
        y = primary_y + self.primary_lane_height + 4.0; // gap
        commands.extend(self.render_audio_lanes(
            timeline,
            &view_state,
            y,
            &viewport,
            media_engine,
        ));

        // 5. Playhead
        if view_state.playhead_position > 0 && view_state.playhead_position < timeline.duration() {
            commands.push(self.render_playhead(view_state.playhead_position, &viewport));
        }

        // 6. Selection rectangles
        commands.extend(self.render_selection(&timeline.primary, &view_state.selection, &viewport));

        // 7. Edit points
        commands.extend(self.render_edit_points(&timeline.primary, &viewport));

        // 8. Skim position
        if let Some(skim) = view_state.skim_position {
            if skim != view_state.playhead_position {
                commands.push(self.render_skim_position(skim, &viewport));
            }
        }

        commands
    }

    fn create_viewport(&self, view_state: &TimelineViewState, timeline_duration: FrameCount) -> Viewport {
        Viewport::new(
            view_state.zoom_level,
            view_state.scroll_x,
            1920.0, // canvas width - would come from actual canvas
            1080.0, // canvas height
            timeline_duration,
        )
    }

    fn render_timecode_ruler(&self, viewport: &Viewport, settings: &ProjectSettings) -> Vec<RenderCommand> {
        let mut commands = Vec::new();
        let fps = settings.frame_rate as f64;

        // Major ticks every second
        let major_interval = settings.frame_rate as FrameCount;
        // Minor ticks every 10 frames
        let minor_interval = 10;

        let start_frame = viewport.visible_range.start;
        let end_frame = viewport.visible_range.end;

        // Major ticks
        let first_major = ((start_frame as f64 / major_interval as f64).ceil() * major_interval as f64) as FrameCount;
        for frame in (first_major..end_frame).step_by(major_interval as usize) {
            let x = viewport.frame_to_x(frame);
            let tc = self.frame_to_timecode(frame, fps);

            commands.push(RenderCommand {
                command_type: RenderCommandType::TimecodeRuler,
                clip_id: None,
                lane_index: -1,
                rect: Rect::new(x, 0.0, 1.0, self.ruler_height),
                color: [0.8, 0.8, 0.8, 1.0],
                texture_id: None,
                waveform_data: None,
                filmstrip_frames: None,
                text: Some(tc),
                font_size: 10.0,
            });
        }

        // Minor ticks
        let first_minor = ((start_frame as f64 / minor_interval as f64).ceil() * minor_interval as f64) as FrameCount;
        for frame in (first_minor..end_frame).step_by(minor_interval as usize) {
            if frame % major_interval == 0 { continue; } // Skip major tick positions
            let x = viewport.frame_to_x(frame);

            commands.push(RenderCommand {
                command_type: RenderCommandType::TimecodeRuler,
                clip_id: None,
                lane_index: -1,
                rect: Rect::new(x, self.ruler_height * 0.5, 1.0, self.ruler_height * 0.5),
                color: [0.5, 0.5, 0.5, 1.0],
                texture_id: None,
                waveform_data: None,
                filmstrip_frames: None,
                text: None,
                font_size: 0.0,
            });
        }

        commands
    }

    fn render_primary_storyline(
        &mut self,
        primary: &PrimaryStoryline,
        y: f32,
        viewport: &Viewport,
        view_state: &TimelineViewState,
        media_engine: &MediaEngine,
    ) -> Vec<RenderCommand> {
        let mut commands = Vec::new();
        let lane_color = [0.15, 0.15, 0.18, 1.0];

        // Lane background
        commands.push(RenderCommand {
            command_type: RenderCommandType::ClipBackground,
            clip_id: None,
            lane_index: -1,
            rect: Rect::new(0.0, y, viewport.canvas_width, self.primary_lane_height),
            color: lane_color,
            texture_id: None,
            waveform_data: None,
            filmstrip_frames: None,
            text: None,
            font_size: 0.0,
        });

        // Lane divider
        commands.push(RenderCommand {
            command_type: RenderCommandType::LaneDivider,
            clip_id: None,
            lane_index: -1,
            rect: Rect::new(0.0, y + self.primary_lane_height, viewport.canvas_width, 2.0),
            color: [0.3, 0.3, 0.35, 1.0],
            texture_id: None,
            waveform_data: None,
            filmstrip_frames: None,
            text: None,
            font_size: 0.0,
        });

        // Clips
        for clip in &primary.clips {
            if clip.end() < viewport.visible_range.start || clip.start > viewport.visible_range.end {
                continue; // Frustum culling
            }

            let clip_x = viewport.frame_to_x(clip.start);
            let clip_width = viewport.duration_to_width(clip.duration);
            let clip_rect = Rect::new(clip_x, y + 4.0, clip_width.max(2.0), self.primary_lane_height - 8.0);

            let base_color = role_color(&clip.role);
            let clip_color = if clip.is_gap { [0.2, 0.2, 0.25, 1.0] } else { base_color };
            let is_selected = view_state.selection.clips.contains(&clip.id);

            // Clip background
            commands.push(RenderCommand {
                command_type: if clip.is_gap { RenderCommandType::GapClip } else { RenderCommandType::ClipBackground },
                clip_id: Some(clip.id),
                lane_index: -1,
                rect: clip_rect,
                color: if is_selected { lighten(clip_color, 0.3) } else { clip_color },
                texture_id: None,
                waveform_data: None,
                filmstrip_frames: None,
                text: None,
                font_size: 0.0,
            });

            // Waveform (if audio and enabled)
            if view_state.show_waveforms && (clip.role == Role::dialogue() || clip.role == Role::music() || clip.role == Role::effects()) {
                if let Some(waveform) = self.get_cached_waveform(clip.id, media_engine) {
                    commands.push(RenderCommand {
                        command_type: RenderCommandType::ClipWaveform,
                        clip_id: Some(clip.id),
                        lane_index: -1,
                        rect: Rect::new(clip_x, y + self.primary_lane_height * 0.6, clip_width.max(2.0), self.primary_lane_height * 0.35),
                        color: lighten(base_color, 0.5),
                        texture_id: None,
                        waveform_data: Some(waveform),
                        filmstrip_frames: None,
                        text: None,
                        font_size: 0.0,
                    });
                }
            }

            // Filmstrip (if video and enabled)
            if view_state.show_filmstrips && (clip.role == Role::video() || clip.role == Role::titles()) {
                if let Some(filmstrip) = self.get_cached_filmstrip(clip.id, media_engine, viewport.zoom_level) {
                    commands.push(RenderCommand {
                        command_type: RenderCommandType::ClipFilmstrip,
                        clip_id: Some(clip.id),
                        lane_index: -1,
                        rect: Rect::new(clip_x, y + 4.0, clip_width.max(2.0), self.primary_lane_height - 8.0),
                        color: [1.0, 1.0, 1.0, 1.0],
                        texture_id: None,
                        waveform_data: None,
                        filmstrip_frames: Some(filmstrip),
                        text: None,
                        font_size: 0.0,
                    });
                }
            }

            // Clip label
            if clip_width > 60.0 && matches!(view_state.clip_name_visibility, ClipNameVisibility::Always | ClipNameVisibility::Auto) {
                commands.push(RenderCommand {
                    command_type: RenderCommandType::ClipLabel,
                    clip_id: Some(clip.id),
                    lane_index: -1,
                    rect: Rect::new(clip_x + 4.0, y + 4.0, clip_width - 8.0, 20.0),
                    color: [1.0, 1.0, 1.0, 1.0],
                    texture_id: None,
                    waveform_data: None,
                    filmstrip_frames: None,
                    text: Some(clip.name.clone()),
                    font_size: 12.0,
                });
            }
        }

        commands
    }

    fn render_connected_lane(
        &mut self,
        clips: &[&ConnectedClip],
        y: f32,
        viewport: &Viewport,
        is_audio: bool,
        media_engine: &MediaEngine,
    ) -> Vec<RenderCommand> {
        let mut commands = Vec::new();
        let lane_height = if is_audio { self.audio_lane_height } else { self.connected_lane_height };
        let lane_color = [0.12, 0.12, 0.15, 1.0];

        // Lane background
        commands.push(RenderCommand {
            command_type: RenderCommandType::ClipBackground,
            clip_id: None,
            lane_index: 0,
            rect: Rect::new(0.0, y, viewport.canvas_width, lane_height),
            color: lane_color,
            texture_id: None,
            waveform_data: None,
            filmstrip_frames: None,
            text: None,
            font_size: 0.0,
        });

        // Lane divider
        commands.push(RenderCommand {
            command_type: RenderCommandType::LaneDivider,
            clip_id: None,
            lane_index: 0,
            rect: Rect::new(0.0, y + lane_height, viewport.canvas_width, 1.0),
            color: [0.25, 0.25, 0.3, 1.0],
            texture_id: None,
            waveform_data: None,
            filmstrip_frames: None,
            text: None,
            font_size: 0.0,
        });

        for clip in clips {
            let abs_start = clip.anchor; // Simplified - would add primary start
            let abs_end = abs_start + clip.duration;

            if abs_end < viewport.visible_range.start || abs_start > viewport.visible_range.end {
                continue;
            }

            let clip_x = viewport.frame_to_x(abs_start);
            let clip_width = viewport.duration_to_width(clip.duration);
            let clip_rect = Rect::new(clip_x, y + 2.0, clip_width.max(2.0), lane_height - 4.0);

            let base_color = role_color(&clip.role);
            let clip_color = base_color;

            commands.push(RenderCommand {
                command_type: RenderCommandType::ConnectedClip,
                clip_id: Some(clip.id),
                lane_index: clip.lane_index as i32,
                rect: clip_rect,
                color: clip_color,
                texture_id: None,
                waveform_data: if is_audio { self.get_cached_waveform(clip.id, media_engine) } else { None },
                filmstrip_frames: if !is_audio { self.get_cached_filmstrip(clip.id, media_engine, viewport.zoom_level) } else { None },
                text: Some(clip.name.clone()),
                font_size: 11.0,
            });
        }

        commands
    }

    fn render_audio_lanes(
        &mut self,
        timeline: &Timeline,
        view_state: &TimelineViewState,
        start_y: f32,
        viewport: &Viewport,
        media_engine: &MediaEngine,
    ) -> Vec<RenderCommand> {
        let mut commands = Vec::new();
        let mut y = start_y;

        // Group connected clips by role
        let mut role_clips: HashMap<Role, Vec<&ConnectedClip>> = HashMap::new();
        for clip in &timeline.connected_clips {
            if clip.role == Role::dialogue() || clip.role == Role::music() || clip.role == Role::effects() {
                role_clips.entry(clip.role.clone()).or_default().push(clip);
            }
        }

        // Default role order
        let role_order = [Role::dialogue(), Role::music(), Role::effects()];

        for role in role_order {
            let Some(clips) = role_clips.get(&role) else { continue };
            if clips.is_empty() { continue; }

            let is_expanded = view_state.expanded_roles.contains(&role);
            let lane_height = if is_expanded { self.audio_lane_height } else { self.audio_lane_collapsed_height };
            let role_def = timeline.roles.get(&role).cloned().unwrap_or_else(|| RoleDefinition {
                name: role.clone(),
                color: role_color(&role),
                is_audio: true,
                default_lane: 0,
                soloable: true,
                mutable: true,
            });

            let role_color = hex_to_rgba(&role_def.color);

            // Role label on left
            commands.push(RenderCommand {
                command_type: RenderCommandType::RoleLabel,
                clip_id: None,
                lane_index: role_def.default_lane,
                rect: Rect::new(0.0, y, 120.0, lane_height),
                color: role_color,
                texture_id: None,
                waveform_data: None,
                filmstrip_frames: None,
                text: Some(role.0.clone()),
                font_size: 11.0,
            });

            // Lane background
            let lane_bg_color = if is_expanded { [0.12, 0.12, 0.15, 1.0] } else { darken(role_color, 0.7) };
            commands.push(RenderCommand {
                command_type: RenderCommandType::ClipBackground,
                clip_id: None,
                lane_index: role_def.default_lane,
                rect: Rect::new(120.0, y, viewport.canvas_width - 120.0, lane_height),
                color: lane_bg_color,
                texture_id: None,
                waveform_data: None,
                filmstrip_frames: None,
                text: None,
                font_size: 0.0,
            });

            if is_expanded {
                // Render individual clips
                for clip in clips {
                    let abs_start = clip.anchor;
                    let abs_end = abs_start + clip.duration;

                    if abs_end < viewport.visible_range.start || abs_start > viewport.visible_range.end {
                        continue;
                    }

                    let clip_x = viewport.frame_to_x(abs_start);
                    let clip_width = viewport.duration_to_width(clip.duration);
                    let clip_rect = Rect::new(120.0 + clip_x, y + 2.0, clip_width.max(2.0), lane_height - 4.0);

                    let waveform = self.get_cached_waveform(clip.id, media_engine);

                    commands.push(RenderCommand {
                        command_type: RenderCommandType::ConnectedClip,
                        clip_id: Some(clip.id),
                        lane_index: clip.lane_index as i32,
                        rect: clip_rect,
                        color: role_color,
                        texture_id: None,
                        waveform_data: waveform,
                        filmstrip_frames: None,
                        text: Some(clip.name.clone()),
                        font_size: 10.0,
                    });
                }
            } else {
                // Collapsed: show summary waveform
                let first = clips.first().unwrap();
                let last = clips.last().unwrap();
                let total_start = first.anchor;
                let total_end = last.anchor + last.duration;

                if total_end >= viewport.visible_range.start && total_start <= viewport.visible_range.end {
                    let clip_x = viewport.frame_to_x(total_start);
                    let clip_width = viewport.duration_to_width(total_end - total_start);
                    let clip_rect = Rect::new(120.0 + clip_x, y + 2.0, clip_width.max(2.0), lane_height - 4.0);

                    // Generate summary waveform
                    let summary_waveform = self.generate_summary_waveform(clips, media_engine);

                    commands.push(RenderCommand {
                        command_type: RenderCommandType::AudioMeter,
                        clip_id: None,
                        lane_index: role_def.default_lane,
                        rect: clip_rect,
                        color: role_color,
                        texture_id: None,
                        waveform_data: Some(summary_waveform),
                        filmstrip_frames: None,
                        text: Some(format!("{} clips", clips.len())),
                        font_size: 10.0,
                    });
                }
            }

            // Lane divider
            commands.push(RenderCommand {
                command_type: RenderCommandType::LaneDivider,
                clip_id: None,
                lane_index: role_def.default_lane,
                rect: Rect::new(0.0, y + lane_height, viewport.canvas_width, 1.0),
                color: [0.2, 0.2, 0.25, 1.0],
                texture_id: None,
                waveform_data: None,
                filmstrip_frames: None,
                text: None,
                font_size: 0.0,
            });

            y += lane_height + 2.0;
        }

        commands
    }

    fn render_playhead(&self, frame: FrameCount, viewport: &Viewport) -> RenderCommand {
        let x = viewport.frame_to_x(frame);
        RenderCommand {
            command_type: RenderCommandType::Playhead,
            clip_id: None,
            lane_index: -100,
            rect: Rect::new(x, 0.0, 2.0, viewport.canvas_height),
            color: [1.0, 0.4, 0.0, 1.0], // Orange
            texture_id: None,
            waveform_data: None,
            filmstrip_frames: None,
            text: None,
            font_size: 0.0,
        }
    }

    fn render_skim_position(&self, frame: FrameCount, viewport: &Viewport) -> RenderCommand {
        let x = viewport.frame_to_x(frame);
        RenderCommand {
            command_type: RenderCommandType::Playhead,
            clip_id: None,
            lane_index: -101,
            rect: Rect::new(x, 0.0, 1.0, viewport.canvas_height),
            color: [1.0, 1.0, 1.0, 0.5], // White semi-transparent
            texture_id: None,
            waveform_data: None,
            filmstrip_frames: None,
            text: None,
            font_size: 0.0,
        }
    }

    fn render_selection(
        &self,
        primary: &PrimaryStoryline,
        selection: &SelectionState,
        viewport: &Viewport,
    ) -> Vec<RenderCommand> {
        let mut commands = Vec::new();

        for clip_id in &selection.clips {
            if let Some(clip) = primary.clip_by_id(*clip_id) {
                let x = viewport.frame_to_x(clip.start);
                let width = viewport.duration_to_width(clip.duration);
                commands.push(RenderCommand {
                    command_type: RenderCommandType::SelectionRect,
                    clip_id: Some(*clip_id),
                    lane_index: -1,
                    rect: Rect::new(x - 2.0, self.ruler_height - 2.0, width + 4.0, self.primary_lane_height + 4.0),
                    color: [1.0, 0.6, 0.0, 0.5], // Orange semi-transparent
                    texture_id: None,
                    waveform_data: None,
                    filmstrip_frames: None,
                    text: None,
                    font_size: 0.0,
                });
            }
        }

        if let Some(range) = selection.range {
            let x1 = viewport.frame_to_x(range.start);
            let x2 = viewport.frame_to_x(range.end);
            commands.push(RenderCommand {
                command_type: RenderCommandType::SelectionRect,
                clip_id: None,
                lane_index: -1,
                rect: Rect::new(x1, 0.0, (x2 - x1).abs(), viewport.canvas_height),
                color: [0.0, 0.6, 1.0, 0.2], // Blue semi-transparent
                texture_id: None,
                waveform_data: None,
                filmstrip_frames: None,
                text: None,
                font_size: 0.0,
            });
        }

        commands
    }

    fn render_edit_points(&self, primary: &PrimaryStoryline, viewport: &Viewport) -> Vec<RenderCommand> {
        let mut commands = Vec::new();

        for frame in primary.edit_points() {
            if frame < viewport.visible_range.start || frame > viewport.visible_range.end {
                continue;
            }
            let x = viewport.frame_to_x(frame);
            commands.push(RenderCommand {
                command_type: RenderCommandType::EditPoint,
                clip_id: None,
                lane_index: -1,
                rect: Rect::new(x - 1.0, self.ruler_height, 2.0, viewport.canvas_height - self.ruler_height),
                color: [0.6, 0.6, 0.7, 0.8],
                texture_id: None,
                waveform_data: None,
                filmstrip_frames: None,
                text: None,
                font_size: 0.0,
            });
        }
        commands
    }

    // Texture cache helpers
    fn get_cached_waveform(&mut self, clip_id: Uuid, media_engine: &MediaEngine) -> Option<Vec<f32>> {
        // In real implementation, this would use async or be pre-cached
        // For now, return placeholder
        Some(vec![0.5; 100])
    }

    fn get_cached_filmstrip(&mut self, clip_id: Uuid, media_engine: &MediaEngine, zoom: f64) -> Option<Vec<FilmstripFrame>> {
        // Generate filmstrip frames based on zoom level
        let interval = (150.0 / zoom.max(1.0)) as FrameCount;
        // Placeholder
        Some(vec![])
    }

    fn generate_summary_waveform(&self, clips: &[&ConnectedClip], media_engine: &MediaEngine) -> Vec<f32> {
        // Combine waveforms from multiple clips
        vec![0.3; 100]
    }

    fn frame_to_timecode(&self, frame: FrameCount, fps: f64) -> String {
        let total_seconds = frame as f64 / fps;
        let hours = (total_seconds / 3600.0).floor() as u32;
        let minutes = ((total_seconds % 3600.0) / 60.0).floor() as u32;
        let seconds = (total_seconds % 60.0).floor() as u32;
        let frames = ((total_seconds % 1.0) * fps).round() as u32;
        format!("{:02}:{:02}:{:02}:{:02}", hours, minutes, seconds, frames)
    }

    /// Get or create texture for media
    pub fn get_or_create_texture(&mut self, media_id: Uuid) -> u64 {
        if let Some(&id) = self.texture_cache.get(&media_id) {
            return id;
        }
        let id = self.next_texture_id;
        self.next_texture_id += 1;
        self.texture_cache.insert(media_id, id);
        id
    }
}

/// Simplified wgpu types for compilation (actual would use wgpu crate)
mod wgpu {
    pub struct Device;
    pub struct Queue;
    pub struct RenderPass;
    pub struct Pipeline;
    pub struct Buffer;
    pub struct Texture;
    pub struct Sampler;
    pub struct BindGroup;
}