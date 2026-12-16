//! Editing commands: ripple insert/delete, trim, blade, position overwrite

use crate::commands::{Command, CommandError, CommandResult};
use crate::model::*;
use uuid::Uuid;

/// Ripple insert clip on primary storyline
pub struct RippleInsertCommand {
    pub clip: StoryClip,
    pub at: FrameCount,
    pub timeline_id: Uuid,
    executed: bool,
}

impl RippleInsertCommand {
    pub fn new(clip: StoryClip, at: FrameCount, timeline_id: Uuid) -> Self {
        Self {
            clip,
            at,
            timeline_id,
            executed: false,
        }
    }
}

impl Command for RippleInsertCommand {
    fn execute(&mut self, project: &mut Project) -> CommandResult {
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        // Store original state for undo
        self.clip.start = self.at;
        timeline.primary.ripple_insert(self.clip.clone(), self.at);
        self.executed = true;
        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn undo(&mut self, project: &mut Project) -> CommandResult {
        if !self.executed {
            return Ok(());
        }
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        timeline.primary.ripple_delete(self.clip.id)?;
        self.executed = false;
        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn description(&self) -> String {
        format!("Ripple Insert: {} at frame {}", self.clip.name, self.at)
    }
}

/// Ripple delete clip from primary storyline
pub struct RippleDeleteCommand {
    pub clip_id: Uuid,
    pub timeline_id: Uuid,
    deleted_clip: Option<StoryClip>,
}

impl RippleDeleteCommand {
    pub fn new(clip_id: Uuid, timeline_id: Uuid) -> Self {
        Self {
            clip_id,
            timeline_id,
            deleted_clip: None,
        }
    }
}

impl Command for RippleDeleteCommand {
    fn execute(&mut self, project: &mut Project) -> CommandResult {
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        self.deleted_clip = timeline.primary.ripple_delete(self.clip_id);
        if self.deleted_clip.is_none() {
            return Err(CommandError::ClipNotFound(self.clip_id));
        }
        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn undo(&mut self, project: &mut Project) -> CommandResult {
        let Some(clip) = self.deleted_clip.take() else {
            return Ok(());
        };
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        timeline.primary.ripple_insert(clip, clip.start);
        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn description(&self) -> String {
        format!("Ripple Delete clip {}", self.clip_id)
    }
}

/// Ripple trim clip on primary storyline
pub struct RippleTrimCommand {
    pub clip_id: Uuid,
    pub new_duration: FrameCount,
    pub edge: Edge,
    pub timeline_id: Uuid,
    old_duration: Option<FrameCount>,
    old_media_in: Option<FrameCount>,
    old_media_out: Option<FrameCount>,
    old_start: Option<FrameCount>,
}

impl RippleTrimCommand {
    pub fn new(clip_id: Uuid, new_duration: FrameCount, edge: Edge, timeline_id: Uuid) -> Self {
        Self {
            clip_id,
            new_duration,
            edge,
            timeline_id,
            old_duration: None,
            old_media_in: None,
            old_media_out: None,
            old_start: None,
        }
    }
}

impl Command for RippleTrimCommand {
    fn execute(&mut self, project: &mut Project) -> CommandResult {
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        let clip = timeline
            .primary
            .clip_by_id_mut(self.clip_id)
            .ok_or(CommandError::ClipNotFound(self.clip_id))?;

        self.old_duration = Some(clip.duration);
        self.old_media_in = Some(clip.media_in);
        self.old_media_out = Some(clip.media_out);
        self.old_start = Some(clip.start);

        timeline.primary.ripple_trim(self.clip_id, self.new_duration, self.edge);
        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn undo(&mut self, project: &mut Project) -> CommandResult {
        let (Some(old_duration), Some(old_media_in), Some(old_media_out), Some(old_start)) = (
            self.old_duration,
            self.old_media_in,
            self.old_media_out,
            self.old_start,
        ) else {
            return Ok(());
        };

        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        let clip = timeline
            .primary
            .clip_by_id_mut(self.clip_id)
            .ok_or(CommandError::ClipNotFound(self.clip_id))?;

        clip.duration = old_duration;
        clip.media_in = old_media_in;
        clip.media_out = old_media_out;
        clip.start = old_start;

        // Re-ripple subsequent clips
        let idx = timeline.primary.clip_index_by_id(self.clip_id).unwrap_or(0);
        let delta = old_duration as i64 - clip.duration as i64;
        if delta != 0 {
            for c in &mut timeline.primary.clips[idx + 1..] {
                c.start = c.start.saturating_add_signed(delta);
            }
        }

        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn description(&self) -> String {
        format!(
            "Ripple Trim clip {} to {} frames ({:?})",
            self.clip_id, self.new_duration, self.edge
        )
    }
}

/// Position mode overwrite edit (leaves gaps)
pub struct OverwriteEditCommand {
    pub clip: StoryClip,
    pub at: FrameCount,
    pub timeline_id: Uuid,
    overwritten_clips: Vec<StoryClip>,
    created_gap: Option<StoryClip>,
}

impl OverwriteEditCommand {
    pub fn new(clip: StoryClip, at: FrameCount, timeline_id: Uuid) -> Self {
        Self {
            clip,
            at,
            timeline_id,
            overwritten_clips: Vec::new(),
            created_gap: None,
        }
    }
}

impl Command for OverwriteEditCommand {
    fn execute(&mut self, project: &mut Project) -> CommandResult {
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        self.clip.start = self.at;
        let clip_end = self.at + self.clip.duration;

        // Find overlapping clips
        let overlapping: Vec<_> = timeline
            .primary
            .clips
            .iter()
            .enumerate()
            .filter(|(_, c)| c.start < clip_end && c.end() > self.at)
            .map(|(i, _)| i)
            .collect();

        // Remove overlapping clips and store for undo
        for &idx in overlapping.iter().rev() {
            self.overwritten_clips.push(timeline.primary.clips.remove(idx));
        }

        // Check if we need to create gap before
        if let Some(prev) = timeline.primary.clips.last() {
            if prev.end() < self.at {
                let gap_duration = self.at - prev.end();
                self.created_gap = Some(StoryClip::gap(prev.end(), gap_duration, None));
                timeline.primary.clips.push(self.created_gap.clone().unwrap());
            }
        } else if self.at > 0 {
            self.created_gap = Some(StoryClip::gap(0, self.at, None));
            timeline.primary.clips.push(self.created_gap.clone().unwrap());
        }

        // Insert new clip in sorted order
        let insert_idx = timeline.primary.clips.partition_point(|c| c.start < self.at);
        timeline.primary.clips.insert(insert_idx, self.clip.clone());

        // Check if we need gap after
        if let Some(next) = timeline.primary.clips.get(insert_idx + 1) {
            if clip_end < next.start {
                let gap_duration = next.start - clip_end;
                let gap = StoryClip::gap(clip_end, gap_duration, None);
                timeline.primary.clips.insert(insert_idx + 1, gap);
            }
        }

        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn undo(&mut self, project: &mut Project) -> CommandResult {
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        // Remove inserted clip
        timeline.primary.clips.retain(|c| c.id != self.clip.id);

        // Remove created gaps
        if let Some(gap) = &self.created_gap {
            timeline.primary.clips.retain(|c| c.id != gap.id);
        }

        // Restore overwritten clips
        for clip in self.overwritten_clips.drain(..) {
            let insert_idx = timeline.primary.clips.partition_point(|c| c.start < clip.start);
            timeline.primary.clips.insert(insert_idx, clip);
        }

        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn description(&self) -> String {
        format!("Overwrite Edit: {} at frame {}", self.clip.name, self.at)
    }
}

/// Place clip at exact position (may create gaps)
pub struct PlaceAtCommand {
    pub clip: StoryClip,
    pub at: FrameCount,
    pub timeline_id: Uuid,
    created_gaps: Vec<StoryClip>,
}

impl PlaceAtCommand {
    pub fn new(clip: StoryClip, at: FrameCount, timeline_id: Uuid) -> Self {
        Self {
            clip,
            at,
            timeline_id,
            created_gaps: Vec::new(),
        }
    }
}

impl Command for PlaceAtCommand {
    fn execute(&mut self, project: &mut Project) -> CommandResult {
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        self.clip.start = self.at;
        let clip_end = self.at + self.clip.duration;

        // Create gap before if needed
        if let Some(prev) = timeline.primary.clips.last() {
            if prev.end() < self.at {
                let gap = StoryClip::gap(prev.end(), self.at - prev.end(), None);
                self.created_gaps.push(gap.clone());
                timeline.primary.clips.push(gap);
            }
        } else if self.at > 0 {
            let gap = StoryClip::gap(0, self.at, None);
            self.created_gaps.push(gap.clone());
            timeline.primary.clips.push(gap);
        }

        // Insert clip
        let insert_idx = timeline.primary.clips.partition_point(|c| c.start < self.at);
        timeline.primary.clips.insert(insert_idx, self.clip.clone());

        // Create gap after if needed
        if let Some(next) = timeline.primary.clips.get(insert_idx + 1) {
            if clip_end < next.start {
                let gap = StoryClip::gap(clip_end, next.start - clip_end, None);
                self.created_gaps.push(gap.clone());
                timeline.primary.clips.insert(insert_idx + 1, gap);
            }
        }

        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn undo(&mut self, project: &mut Project) -> CommandResult {
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        timeline.primary.clips.retain(|c| c.id != self.clip.id);
        for gap in self.created_gaps.drain(..) {
            timeline.primary.clips.retain(|c| c.id != gap.id);
        }

        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn description(&self) -> String {
        format!("Place At: {} at frame {}", self.clip.name, self.at)
    }
}

/// Roll edit between two adjacent clips
pub struct RollEditCommand {
    pub edit_point_idx: usize,
    pub delta: i64,
    pub timeline_id: Uuid,
    old_left_duration: Option<FrameCount>,
    old_right_duration: Option<FrameCount>,
    old_left_media_out: Option<FrameCount>,
    old_right_media_in: Option<FrameCount>,
    old_right_start: Option<FrameCount>,
}

impl RollEditCommand {
    pub fn new(edit_point_idx: usize, delta: i64, timeline_id: Uuid) -> Self {
        Self {
            edit_point_idx,
            delta,
            timeline_id,
            old_left_duration: None,
            old_right_duration: None,
            old_left_media_out: None,
            old_right_media_in: None,
            old_right_start: None,
        }
    }
}

impl Command for RollEditCommand {
    fn execute(&mut self, project: &mut Project) -> CommandResult {
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        if self.edit_point_idx == 0 || self.edit_point_idx >= timeline.primary.clips.len() {
            return Err(CommandError::InvalidOperation(
                "Invalid edit point index".to_string(),
            ));
        }

        let left = &timeline.primary.clips[self.edit_point_idx - 1];
        let right = &timeline.primary.clips[self.edit_point_idx];

        self.old_left_duration = Some(left.duration);
        self.old_right_duration = Some(right.duration);
        self.old_left_media_out = Some(left.media_out);
        self.old_right_media_in = Some(right.media_in);
        self.old_right_start = Some(right.start);

        timeline.primary.roll_edit(self.edit_point_idx, self.delta);
        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn undo(&mut self, project: &mut Project) -> CommandResult {
        let (Some(old_left_dur), Some(old_right_dur), Some(old_left_out), Some(old_right_in), Some(old_right_start)) = (
            self.old_left_duration,
            self.old_right_duration,
            self.old_left_media_out,
            self.old_right_media_in,
            self.old_right_start,
        ) else {
            return Ok(());
        };

        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        let left = &mut timeline.primary.clips[self.edit_point_idx - 1];
        let right = &mut timeline.primary.clips[self.edit_point_idx];

        left.duration = old_left_dur;
        left.media_out = old_left_out;
        right.duration = old_right_dur;
        right.media_in = old_right_in;
        right.start = old_right_start;

        // Re-ripple subsequent clips
        let delta = old_left_dur as i64 - left.duration as i64;
        if delta != 0 {
            for c in &mut timeline.primary.clips[self.edit_point_idx + 1..] {
                c.start = c.start.saturating_add_signed(delta);
            }
        }

        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn description(&self) -> String {
        format!("Roll Edit at point {} by {} frames", self.edit_point_idx, self.delta)
    }
}

/// Slip edit: move media in/out within clip, duration unchanged
pub struct SlipEditCommand {
    pub clip_id: Uuid,
    pub delta: i64,
    pub timeline_id: Uuid,
    old_media_in: Option<FrameCount>,
    old_media_out: Option<FrameCount>,
}

impl SlipEditCommand {
    pub fn new(clip_id: Uuid, delta: i64, timeline_id: Uuid) -> Self {
        Self {
            clip_id,
            delta,
            timeline_id,
            old_media_in: None,
            old_media_out: None,
        }
    }
}

impl Command for SlipEditCommand {
    fn execute(&mut self, project: &mut Project) -> CommandResult {
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        let clip = timeline
            .primary
            .clip_by_id_mut(self.clip_id)
            .ok_or(CommandError::ClipNotFound(self.clip_id))?;

        self.old_media_in = Some(clip.media_in);
        self.old_media_out = Some(clip.media_out);

        let media_duration = clip.media_duration() as i64;
        let new_media_in = (clip.media_in as i64 + self.delta).clamp(0, media_duration - clip.duration as i64) as FrameCount;
        let new_media_out = new_media_in + clip.duration;

        clip.media_in = new_media_in;
        clip.media_out = new_media_out;

        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn undo(&mut self, project: &mut Project) -> CommandResult {
        let (Some(old_in), Some(old_out)) = (self.old_media_in, self.old_media_out) else {
            return Ok(());
        };

        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        let clip = timeline
            .primary
            .clip_by_id_mut(self.clip_id)
            .ok_or(CommandError::ClipNotFound(self.clip_id))?;

        clip.media_in = old_in;
        clip.media_out = old_out;

        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn description(&self) -> String {
        format!("Slip Edit clip {} by {} frames", self.clip_id, self.delta)
    }
}

/// Slide edit: move clip position, adjust neighbors
pub struct SlideEditCommand {
    pub clip_id: Uuid,
    pub delta: i64,
    pub timeline_id: Uuid,
    old_start: Option<FrameCount>,
    old_prev_duration: Option<FrameCount>,
    old_next_duration: Option<FrameCount>,
    old_prev_media_out: Option<FrameCount>,
    old_next_media_in: Option<FrameCount>,
}

impl SlideEditCommand {
    pub fn new(clip_id: Uuid, delta: i64, timeline_id: Uuid) -> Self {
        Self {
            clip_id,
            delta,
            timeline_id,
            old_start: None,
            old_prev_duration: None,
            old_next_duration: None,
            old_prev_media_out: None,
            old_next_media_in: None,
        }
    }
}

impl Command for SlideEditCommand {
    fn execute(&mut self, project: &mut Project) -> CommandResult {
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        let idx = timeline
            .primary
            .clip_index_by_id(self.clip_id)
            .ok_or(CommandError::ClipNotFound(self.clip_id))?;

        let clip = &timeline.primary.clips[idx];
        self.old_start = Some(clip.start);

        let new_start = (clip.start as i64 + self.delta).max(0) as FrameCount;
        let actual_delta = new_start as i64 - clip.start as i64;

        if actual_delta == 0 {
            return Ok(());
        }

        // Adjust previous clip (if moving right, prev gets longer; if moving left, prev gets shorter)
        if idx > 0 {
            let prev = &mut timeline.primary.clips[idx - 1];
            self.old_prev_duration = Some(prev.duration);
            self.old_prev_media_out = Some(prev.media_out);
            prev.duration = (prev.duration as i64 + actual_delta) as FrameCount;
            prev.media_out = prev.media_out.saturating_add_signed(actual_delta);
        }

        // Adjust next clip (if moving right, next gets shorter; if moving left, next gets longer)
        if idx + 1 < timeline.primary.clips.len() {
            let next = &mut timeline.primary.clips[idx + 1];
            self.old_next_duration = Some(next.duration);
            self.old_next_media_in = Some(next.media_in);
            next.start = next.start.saturating_add_signed(actual_delta);
            next.duration = (next.duration as i64 - actual_delta) as FrameCount;
            next.media_in = next.media_in.saturating_add_signed(-actual_delta);
        }

        // Move clip
        let clip = &mut timeline.primary.clips[idx];
        clip.start = new_start;

        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn undo(&mut self, project: &mut Project) -> CommandResult {
        let (Some(old_start), Some(old_prev_dur), Some(old_next_dur), Some(old_prev_out), Some(old_next_in)) = (
            self.old_start,
            self.old_prev_duration,
            self.old_next_duration,
            self.old_prev_media_out,
            self.old_next_media_in,
        ) else {
            return Ok(());
        };

        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        let idx = timeline
            .primary
            .clip_index_by_id(self.clip_id)
            .ok_or(CommandError::ClipNotFound(self.clip_id))?;

        let clip = &mut timeline.primary.clips[idx];
        clip.start = old_start;

        if idx > 0 {
            let prev = &mut timeline.primary.clips[idx - 1];
            prev.duration = old_prev_dur;
            prev.media_out = old_prev_out;
        }

        if idx + 1 < timeline.primary.clips.len() {
            let next = &mut timeline.primary.clips[idx + 1];
            next.duration = old_next_dur;
            next.media_in = old_next_in;
            next.start = old_start + clip.duration;
        }

        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn description(&self) -> String {
        format!("Slide Edit clip {} by {} frames", self.clip_id, self.delta)
    }
}

/// Extend edit: change clip duration from one edge
pub struct ExtendEditCommand {
    pub clip_id: Uuid,
    pub edge: Edge,
    pub new_duration: FrameCount,
    pub timeline_id: Uuid,
    old_duration: Option<FrameCount>,
    old_media_in: Option<FrameCount>,
    old_media_out: Option<FrameCount>,
    old_start: Option<FrameCount>,
}

impl ExtendEditCommand {
    pub fn new(clip_id: Uuid, edge: Edge, new_duration: FrameCount, timeline_id: Uuid) -> Self {
        Self {
            clip_id,
            edge,
            new_duration,
            timeline_id,
            old_duration: None,
            old_media_in: None,
            old_media_out: None,
            old_start: None,
        }
    }
}

impl Command for ExtendEditCommand {
    fn execute(&mut self, project: &mut Project) -> CommandResult {
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        let clip = timeline
            .primary
            .clip_by_id_mut(self.clip_id)
            .ok_or(CommandError::ClipNotFound(self.clip_id))?;

        self.old_duration = Some(clip.duration);
        self.old_media_in = Some(clip.media_in);
        self.old_media_out = Some(clip.media_out);
        self.old_start = Some(clip.start);

        match self.edge {
            Edge::Start => {
                let delta = self.new_duration as i64 - clip.duration as i64;
                clip.start = clip.start.saturating_add_signed(delta);
                clip.duration = self.new_duration;
                clip.media_in = clip.media_in.saturating_add_signed(delta);

                // Ripple subsequent
                let idx = timeline.primary.clip_index_by_id(self.clip_id).unwrap_or(0);
                for c in &mut timeline.primary.clips[idx + 1..] {
                    c.start = c.start.saturating_add_signed(delta);
                }
            }
            Edge::End => {
                clip.duration = self.new_duration;
                clip.media_out = clip.media_out.saturating_add_signed(self.new_duration as i64 - clip.duration as i64);
            }
        }

        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn undo(&mut self, project: &mut Project) -> CommandResult {
        let (Some(old_dur), Some(old_in), Some(old_out), Some(old_start)) = (
            self.old_duration,
            self.old_media_in,
            self.old_media_out,
            self.old_start,
        ) else {
            return Ok(());
        };

        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        let clip = timeline
            .primary
            .clip_by_id_mut(self.clip_id)
            .ok_or(CommandError::ClipNotFound(self.clip_id))?;

        clip.duration = old_dur;
        clip.media_in = old_in;
        clip.media_out = old_out;
        clip.start = old_start;

        // Re-ripple
        let idx = timeline.primary.clip_index_by_id(self.clip_id).unwrap_or(0);
        let delta = old_dur as i64 - clip.duration as i64;
        if delta != 0 {
            for c in &mut timeline.primary.clips[idx + 1..] {
                c.start = c.start.saturating_add_signed(delta);
            }
        }

        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn description(&self) -> String {
        format!("Extend Edit clip {} to {} frames ({:?})", self.clip_id, self.new_duration, self.edge)
    }
}

/// Blade (split) clip at frame
pub struct BladeEditCommand {
    pub clip_id: Uuid,
    pub at_frame: FrameCount,
    pub timeline_id: Uuid,
    new_clip_id: Option<Uuid>,
}

impl BladeEditCommand {
    pub fn new(clip_id: Uuid, at_frame: FrameCount, timeline_id: Uuid) -> Self {
        Self {
            clip_id,
            at_frame,
            timeline_id,
            new_clip_id: None,
        }
    }
}

impl Command for BladeEditCommand {
    fn execute(&mut self, project: &mut Project) -> CommandResult {
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        let idx = timeline
            .primary
            .clip_index_by_id(self.clip_id)
            .ok_or(CommandError::ClipNotFound(self.clip_id))?;

        let clip = &timeline.primary.clips[idx];

        // Validate split position
        if self.at_frame <= clip.start || self.at_frame >= clip.end() {
            return Err(CommandError::InvalidFrame(self.at_frame));
        }

        let left_duration = self.at_frame - clip.start;
        let right_duration = clip.end() - self.at_frame;
        let left_media_out = clip.media_in + left_duration;
        let right_media_in = left_media_out;

        // Modify left clip
        let left_clip = &mut timeline.primary.clips[idx];
        left_clip.duration = left_duration;
        left_clip.media_out = left_media_out;

        // Create right clip
        let mut right_clip = left_clip.clone();
        right_clip.id = Uuid::new_v4();
        right_clip.start = self.at_frame;
        right_clip.duration = right_duration;
        right_clip.media_in = right_media_in;
        right_clip.media_out = clip.media_out;
        right_clip.name = format!("{} (continued)", clip.name);

        self.new_clip_id = Some(right_clip.id);

        timeline.primary.clips.insert(idx + 1, right_clip);

        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn undo(&mut self, project: &mut Project) -> CommandResult {
        let Some(new_id) = self.new_clip_id.take() else {
            return Ok(());
        };

        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        // Find and remove right clip
        let idx = timeline.primary.clips.iter().position(|c| c.id == new_id);
        if let Some(idx) = idx {
            let right_clip = timeline.primary.clips.remove(idx);

            // Merge back into left clip
            if idx > 0 {
                let left_clip = &mut timeline.primary.clips[idx - 1];
                left_clip.duration += right_clip.duration;
                left_clip.media_out = right_clip.media_out;
            }
        }

        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn description(&self) -> String {
        format!("Blade clip {} at frame {}", self.clip_id, self.at_frame)
    }
}