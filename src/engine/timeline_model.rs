//! Read-only timeline model for queries

use crate::model::*;
use std::collections::HashMap;
use uuid::Uuid;

/// Read-only timeline model providing query access
pub struct TimelineModel<'a> {
    timeline: &'a Timeline,
    media_pool: &'a HashMap<Uuid, MediaRef>,
}

impl<'a> TimelineModel<'a> {
    pub fn new(timeline: &'a Timeline, media_pool: &'a HashMap<Uuid, MediaRef>) -> Self {
        Self { timeline, media_pool }
    }

    pub fn timeline(&self) -> &Timeline {
        self.timeline
    }

    pub fn settings(&self) -> &ProjectSettings {
        &self.timeline.settings
    }

    pub fn primary(&self) -> &PrimaryStoryline {
        &self.timeline.primary
    }

    pub fn connected_clips(&self) -> &[ConnectedClip] {
        &self.timeline.connected_clips
    }

    pub fn secondary_storylines(&self) -> &[SecondaryStoryline] {
        &self.timeline.secondary_storylines
    }

    pub fn compound_clips(&self) -> &[CompoundClip] {
        &self.timeline.compound_clips
    }

    pub fn roles(&self) -> &HashMap<Role, RoleDefinition> {
        &self.timeline.roles
    }

    pub fn selection(&self) -> &SelectionState {
        &self.timeline.selection
    }

    pub fn playhead(&self) -> FrameCount {
        self.timeline.playhead
    }

    pub fn markers(&self) -> &[Marker] {
        &self.timeline.markers
    }

    pub fn media_ref(&self, id: Uuid) -> Option<&MediaRef> {
        self.media_pool.get(&id)
    }

    pub fn clip_at(&self, frame: FrameCount) -> Option<&StoryClip> {
        self.timeline.primary.clip_at(frame)
    }

    pub fn clip_by_id(&self, id: Uuid) -> Option<&StoryClip> {
        self.timeline.primary.clip_by_id(id)
    }

    pub fn connected_clips_at(&self, anchor: FrameCount) -> Vec<&ConnectedClip> {
        self.timeline
            .connected_clips
            .iter()
            .filter(|c| c.anchor == anchor)
            .collect()
    }

    pub fn all_connected_clips(&self) -> &[ConnectedClip] {
        &self.timeline.connected_clips
    }

    pub fn connected_clip_by_id(&self, id: Uuid) -> Option<&ConnectedClip> {
        self.timeline.connected_clips.iter().find(|c| c.id == id)
    }

    pub fn secondary_storyline_by_id(&self, id: Uuid) -> Option<&SecondaryStoryline> {
        self.timeline.secondary_storylines.iter().find(|s| s.id == id)
    }

    pub fn compound_clip_by_id(&self, id: Uuid) -> Option<&CompoundClip> {
        self.timeline.compound_clips.iter().find(|c| c.id == id)
    }

    pub fn duration(&self) -> FrameCount {
        self.timeline.duration()
    }

    pub fn edit_points(&self) -> Vec<FrameCount> {
        self.timeline.primary.edit_points()
    }

    pub fn clip_at_edit_point(&self, edit_point_idx: usize) -> Option<(&StoryClip, &StoryClip)> {
        if edit_point_idx == 0 || edit_point_idx >= self.timeline.primary.clips.len() {
            return None;
        }
        Some((
            &self.timeline.primary.clips[edit_point_idx - 1],
            &self.timeline.primary.clips[edit_point_idx],
        ))
    }

    pub fn selected_clips(&self) -> Vec<&StoryClip> {
        self.timeline
            .selection
            .clips
            .iter()
            .filter_map(|id| self.timeline.primary.clip_by_id(*id))
            .collect()
    }

    pub fn selected_connected_clips(&self) -> Vec<&ConnectedClip> {
        self.timeline
            .selection
            .clips
            .iter()
            .filter_map(|id| self.timeline.connected_clips.iter().find(|c| c.id == *id))
            .collect()
    }

    pub fn is_clip_selected(&self, clip_id: Uuid) -> bool {
        self.timeline.selection.clips.contains(&clip_id)
    }

    pub fn frame_to_timecode(&self, frame: FrameCount) -> Timecode {
        let fps = self.timeline.settings.frame_rate as f64;
        let total_seconds = frame as f64 / fps;
        let hours = (total_seconds / 3600.0).floor() as u32;
        let minutes = ((total_seconds % 3600.0) / 60.0).floor() as u32;
        let seconds = (total_seconds % 60.0).floor() as u32;
        let frames = ((total_seconds % 1.0) * fps).round() as u32;
        format!("{:02}:{:02}:{:02}:{:02}", hours, minutes, seconds, frames)
    }

    pub fn timecode_to_frame(&self, tc: &Timecode) -> Option<FrameCount> {
        let parts: Vec<&str> = tc.split(':').collect();
        if parts.len() != 4 {
            return None;
        }
        let hours: u32 = parts[0].parse().ok()?;
        let minutes: u32 = parts[1].parse().ok()?;
        let seconds: u32 = parts[2].parse().ok()?;
        let frames: u32 = parts[3].parse().ok()?;
        let fps = self.timeline.settings.frame_rate as u64;
        Some(((hours as u64 * 3600 + minutes as u64 * 60 + seconds as u64) * fps) + frames as u64)
    }

    pub fn clip_under_playhead(&self) -> Option<&StoryClip> {
        self.clip_at(self.timeline.playhead)
    }

    pub fn connected_clips_under_playhead(&self) -> Vec<&ConnectedClip> {
        self.connected_clips_at(self.timeline.playhead)
    }

    pub fn next_edit_point(&self, from: FrameCount) -> Option<FrameCount> {
        self.edit_points().into_iter().find(|&p| p > from)
    }

    pub fn prev_edit_point(&self, from: FrameCount) -> Option<FrameCount> {
        self.edit_points().into_iter().rev().find(|&p| p < from)
    }

    pub fn clips_in_range(&self, range: FrameRange) -> Vec<&StoryClip> {
        self.timeline
            .primary
            .clips
            .iter()
            .filter(|c| c.start < range.end && c.end() > range.start)
            .collect()
    }

    pub fn role_definition(&self, role: &Role) -> Option<&RoleDefinition> {
        self.timeline.roles.get(role)
    }

    pub fn audio_roles(&self) -> Vec<&RoleDefinition> {
        self.timeline
            .roles
            .values()
            .filter(|r| r.is_audio)
            .collect()
    }

    pub fn video_roles(&self) -> Vec<&RoleDefinition> {
        self.timeline
            .roles
            .values()
            .filter(|r| !r.is_audio)
            .collect()
    }
}