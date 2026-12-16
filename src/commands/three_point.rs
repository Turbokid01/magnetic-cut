//! Three-point edit commands (Q/W/E/D from browser to timeline)

use crate::commands::{Command, CommandError, CommandResult};
use crate::model::*;
use uuid::Uuid;

/// Edit Connect (Q key) - Connect clip to primary at playhead
pub struct EditConnectCommand {
    pub media_ref: Uuid,
    pub browser_in: FrameCount,
    pub browser_out: FrameCount,
    pub timeline_id: Uuid,
    pub name: String,
    pub role: Role,
    pub lane_index: u32,
    pub connection_type: ConnectionType,
    created_clip_id: Option<Uuid>,
}

impl EditConnectCommand {
    pub fn new(
        media_ref: Uuid,
        browser_in: FrameCount,
        browser_out: FrameCount,
        timeline_id: Uuid,
        name: String,
        role: Role,
        lane_index: u32,
        connection_type: ConnectionType,
    ) -> Self {
        Self {
            media_ref,
            browser_in,
            browser_out,
            timeline_id,
            name,
            role,
            lane_index,
            connection_type,
            created_clip_id: None,
        }
    }
}

impl Command for EditConnectCommand {
    fn execute(&mut self, project: &mut Project) -> CommandResult {
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        let duration = self.browser_out.saturating_sub(self.browser_in);
        let anchor = timeline.playhead;

        let clip = ConnectedClip::new(
            self.media_ref,
            self.name.clone(),
            anchor,
            0,
            false,
            duration,
            self.browser_in,
            self.browser_out,
            self.role.clone(),
            self.lane_index,
            self.connection_type,
        );

        self.created_clip_id = Some(clip.id);
        timeline.connected_clips.push(clip);
        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn undo(&mut self, project: &mut Project) -> CommandResult {
        if let Some(clip_id) = self.created_clip_id.take() {
            let timeline = project
                .timelines
                .get_mut(&self.timeline_id)
                .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

            timeline.connected_clips.retain(|c| c.id != clip_id);
            project.modified = chrono::Utc::now();
        }
        Ok(())
    }

    fn description(&self) -> String {
        format!(
            "Connect (Q) '{}' at playhead {}",
            self.name, self.timeline_id
        )
    }
}

/// Edit Insert (W key) - Ripple insert at playhead
pub struct EditInsertCommand {
    pub media_ref: Uuid,
    pub browser_in: FrameCount,
    pub browser_out: FrameCount,
    pub timeline_id: Uuid,
    pub name: String,
    pub role: Role,
    created_clip_id: Option<Uuid>,
}

impl EditInsertCommand {
    pub fn new(
        media_ref: Uuid,
        browser_in: FrameCount,
        browser_out: FrameCount,
        timeline_id: Uuid,
        name: String,
        role: Role,
    ) -> Self {
        Self {
            media_ref,
            browser_in,
            browser_out,
            timeline_id,
            name,
            role,
            created_clip_id: None,
        }
    }
}

impl Command for EditInsertCommand {
    fn execute(&mut self, project: &mut Project) -> CommandResult {
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        let duration = self.browser_out.saturating_sub(self.browser_in);
        let at = timeline.playhead;

        let clip = StoryClip::new(
            self.media_ref,
            self.name.clone(),
            at,
            duration,
            self.browser_in,
            self.browser_out,
            self.role.clone(),
        );

        self.created_clip_id = Some(clip.id);
        timeline.primary.ripple_insert(clip, at);
        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn undo(&mut self, project: &mut Project) -> CommandResult {
        if let Some(clip_id) = self.created_clip_id.take() {
            let timeline = project
                .timelines
                .get_mut(&self.timeline_id)
                .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

            timeline.primary.ripple_delete(clip_id)?;
            project.modified = chrono::Utc::now();
        }
        Ok(())
    }

    fn description(&self) -> String {
        format!("Insert (W) '{}' at playhead {}", self.name, self.timeline_id)
    }
}

/// Edit Overwrite (E key) - Overwrite at playhead (position mode)
pub struct EditOverwriteCommand {
    pub media_ref: Uuid,
    pub browser_in: FrameCount,
    pub browser_out: FrameCount,
    pub timeline_id: Uuid,
    pub name: String,
    pub role: Role,
    overwritten_clips: Vec<StoryClip>,
    created_gaps: Vec<StoryClip>,
    created_clip_id: Option<Uuid>,
}

impl EditOverwriteCommand {
    pub fn new(
        media_ref: Uuid,
        browser_in: FrameCount,
        browser_out: FrameCount,
        timeline_id: Uuid,
        name: String,
        role: Role,
    ) -> Self {
        Self {
            media_ref,
            browser_in,
            browser_out,
            timeline_id,
            name,
            role,
            overwritten_clips: Vec::new(),
            created_gaps: Vec::new(),
            created_clip_id: None,
        }
    }
}

impl Command for EditOverwriteCommand {
    fn execute(&mut self, project: &mut Project) -> CommandResult {
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        let duration = self.browser_out.saturating_sub(self.browser_in);
        let at = timeline.playhead;
        let clip_end = at + duration;

        // Find overlapping clips
        let overlapping_indices: Vec<usize> = timeline
            .primary
            .clips
            .iter()
            .enumerate()
            .filter(|(_, c)| c.start < clip_end && c.end() > at)
            .map(|(i, _)| i)
            .collect();

        // Remove and store overlapping clips
        for &idx in overlapping_indices.iter().rev() {
            self.overwritten_clips.push(timeline.primary.clips.remove(idx));
        }

        // Check for gap before
        if let Some(prev) = timeline.primary.clips.last() {
            if prev.end() < at {
                let gap = StoryClip::gap(prev.end(), at - prev.end(), None);
                self.created_gaps.push(gap.clone());
                timeline.primary.clips.push(gap);
            }
        } else if at > 0 {
            let gap = StoryClip::gap(0, at, None);
            self.created_gaps.push(gap.clone());
            timeline.primary.clips.push(gap);
        }

        // Insert new clip
        let clip = StoryClip::new(
            self.media_ref,
            self.name.clone(),
            at,
            duration,
            self.browser_in,
            self.browser_out,
            self.role.clone(),
        );
        self.created_clip_id = Some(clip.id);

        let insert_idx = timeline.primary.clips.partition_point(|c| c.start < at);
        timeline.primary.clips.insert(insert_idx, clip);

        // Check for gap after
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

        // Remove created clip
        if let Some(clip_id) = self.created_clip_id {
            timeline.primary.clips.retain(|c| c.id != clip_id);
        }

        // Remove created gaps
        for gap in self.created_gaps.drain(..) {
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
        format!("Overwrite (E) '{}' at playhead {}", self.name, self.timeline_id)
    }
}

/// Edit Replace (D key) - Replace selected clip's media
pub struct EditReplaceCommand {
    pub target_clip_id: Uuid,
    pub new_media_ref: Uuid,
    pub browser_in: FrameCount,
    pub browser_out: FrameCount,
    pub timeline_id: Uuid,
    old_media_ref: Option<Uuid>,
    old_media_in: Option<FrameCount>,
    old_media_out: Option<FrameCount>,
}

impl EditReplaceCommand {
    pub fn new(
        target_clip_id: Uuid,
        new_media_ref: Uuid,
        browser_in: FrameCount,
        browser_out: FrameCount,
        timeline_id: Uuid,
    ) -> Self {
        Self {
            target_clip_id,
            new_media_ref,
            browser_in,
            browser_out,
            timeline_id,
            old_media_ref: None,
            old_media_in: None,
            old_media_out: None,
        }
    }
}

impl Command for EditReplaceCommand {
    fn execute(&mut self, project: &mut Project) -> CommandResult {
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        let clip = timeline
            .primary
            .clip_by_id_mut(self.target_clip_id)
            .ok_or(CommandError::ClipNotFound(self.target_clip_id))?;

        self.old_media_ref = Some(clip.media_ref);
        self.old_media_in = Some(clip.media_in);
        self.old_media_out = Some(clip.media_out);

        clip.media_ref = self.new_media_ref;
        clip.media_in = self.browser_in;
        clip.media_out = self.browser_out;

        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn undo(&mut self, project: &mut Project) -> CommandResult {
        let (Some(old_ref), Some(old_in), Some(old_out)) = (
            self.old_media_ref,
            self.old_media_in,
            self.old_media_out,
        ) else {
            return Ok(());
        };

        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        let clip = timeline
            .primary
            .clip_by_id_mut(self.target_clip_id)
            .ok_or(CommandError::ClipNotFound(self.target_clip_id))?;

        clip.media_ref = old_ref;
        clip.media_in = old_in;
        clip.media_out = old_out;

        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn description(&self) -> String {
        format!("Replace (D) clip {} with new media", self.target_clip_id)
    }
}

/// Append to end (Shift+Q) - Connect clip at end of primary
pub struct EditAppendCommand {
    pub media_ref: Uuid,
    pub browser_in: FrameCount,
    pub browser_out: FrameCount,
    pub timeline_id: Uuid,
    pub name: String,
    pub role: Role,
    pub lane_index: u32,
    pub connection_type: ConnectionType,
    created_clip_id: Option<Uuid>,
}

impl EditAppendCommand {
    pub fn new(
        media_ref: Uuid,
        browser_in: FrameCount,
        browser_out: FrameCount,
        timeline_id: Uuid,
        name: String,
        role: Role,
        lane_index: u32,
        connection_type: ConnectionType,
    ) -> Self {
        Self {
            media_ref,
            browser_in,
            browser_out,
            timeline_id,
            name,
            role,
            lane_index,
            connection_type,
            created_clip_id: None,
        }
    }
}

impl Command for EditAppendCommand {
    fn execute(&mut self, project: &mut Project) -> CommandResult {
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        let duration = self.browser_out.saturating_sub(self.browser_in);
        let anchor = timeline.primary.total_duration();

        let clip = ConnectedClip::new(
            self.media_ref,
            self.name.clone(),
            anchor,
            0,
            false,
            duration,
            self.browser_in,
            self.browser_out,
            self.role.clone(),
            self.lane_index,
            self.connection_type,
        );

        self.created_clip_id = Some(clip.id);
        timeline.connected_clips.push(clip);
        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn undo(&mut self, project: &mut Project) -> CommandResult {
        if let Some(clip_id) = self.created_clip_id.take() {
            let timeline = project
                .timelines
                .get_mut(&self.timeline_id)
                .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

            timeline.connected_clips.retain(|c| c.id != clip_id);
            project.modified = chrono::Utc::now();
        }
        Ok(())
    }

    fn description(&self) -> String {
        format!("Append (Shift+Q) '{}' at end", self.name)
    }
}

/// Backtime edit - Place clip so its out point aligns with playhead
pub struct EditBacktimeCommand {
    pub media_ref: Uuid,
    pub browser_in: FrameCount,
    pub browser_out: FrameCount,
    pub timeline_id: Uuid,
    pub name: String,
    pub role: Role,
    created_clip_id: Option<Uuid>,
}

impl EditBacktimeCommand {
    pub fn new(
        media_ref: Uuid,
        browser_in: FrameCount,
        browser_out: FrameCount,
        timeline_id: Uuid,
        name: String,
        role: Role,
    ) -> Self {
        Self {
            media_ref,
            browser_in,
            browser_out,
            timeline_id,
            name,
            role,
            created_clip_id: None,
        }
    }
}

impl Command for EditBacktimeCommand {
    fn execute(&mut self, project: &mut Project) -> CommandResult {
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        let duration = self.browser_out.saturating_sub(self.browser_in);
        let playhead = timeline.playhead;

        // Calculate start so that out point aligns with playhead
        let at = playhead.saturating_sub(duration);

        let clip = StoryClip::new(
            self.media_ref,
            self.name.clone(),
            at,
            duration,
            self.browser_in,
            self.browser_out,
            self.role.clone(),
        );

        self.created_clip_id = Some(clip.id);

        // Use overwrite to handle potential gaps
        let overwrite_cmd = crate::commands::editing::OverwriteEditCommand::new(
            clip.clone(),
            at,
            self.timeline_id,
        );
        overwrite_cmd.execute(project)?;

        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn undo(&mut self, project: &mut Project) -> CommandResult {
        if let Some(clip_id) = self.created_clip_id.take() {
            let timeline = project
                .timelines
                .get_mut(&self.timeline_id)
                .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

            timeline.primary.clips.retain(|c| c.id != clip_id);
            project.modified = chrono::Utc::now();
        }
        Ok(())
    }

    fn description(&self) -> String {
        format!("Backtime '{}' to playhead", self.name)
    }
}