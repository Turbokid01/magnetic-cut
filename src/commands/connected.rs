//! Connected clip commands

use crate::commands::{Command, CommandError, CommandResult};
use crate::model::*;
use uuid::Uuid;

/// Connect clip to primary storyline at anchor
pub struct ConnectClipCommand {
    pub clip: ConnectedClip,
    pub anchor: FrameCount,
    pub timeline_id: Uuid,
}

impl ConnectClipCommand {
    pub fn new(clip: ConnectedClip, anchor: FrameCount, timeline_id: Uuid) -> Self {
        Self { clip, anchor, timeline_id }
    }
}

impl Command for ConnectClipCommand {
    fn execute(&mut self, project: &mut Project) -> CommandResult {
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        let mut clip = self.clip.clone();
        clip.anchor = self.anchor;
        timeline.connected_clips.push(clip);
        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn undo(&mut self, project: &mut Project) -> CommandResult {
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        timeline.connected_clips.retain(|c| c.id != self.clip.id);
        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn description(&self) -> String {
        format!("Connect clip {} at anchor {}", self.clip.name, self.anchor)
    }
}

/// Disconnect clip from primary (move to primary or delete)
pub struct DisconnectClipCommand {
    pub clip_id: Uuid,
    pub timeline_id: Uuid,
    pub move_to_primary: bool,
    disconnected_clip: Option<ConnectedClip>,
}

impl DisconnectClipCommand {
    pub fn new(clip_id: Uuid, timeline_id: Uuid, move_to_primary: bool) -> Self {
        Self {
            clip_id,
            timeline_id,
            move_to_primary,
            disconnected_clip: None,
        }
    }
}

impl Command for DisconnectClipCommand {
    fn execute(&mut self, project: &mut Project) -> CommandResult {
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        let idx = timeline
            .connected_clips
            .iter()
            .position(|c| c.id == self.clip_id)
            .ok_or(CommandError::ClipNotFound(self.clip_id))?;

        self.disconnected_clip = Some(timeline.connected_clips.remove(idx));

        if self.move_to_primary {
            if let Some(clip) = &self.disconnected_clip {
                let primary_clip = StoryClip::new(
                    clip.media_ref,
                    clip.name.clone(),
                    clip.absolute_position(0), // Use timeline start
                    clip.duration,
                    clip.media_in,
                    clip.media_out,
                    clip.role.clone(),
                );
                timeline.primary.ripple_insert(primary_clip, clip.absolute_position(0));
            }
        }

        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn undo(&mut self, project: &mut Project) -> CommandResult {
        let Some(clip) = self.disconnected_clip.take() else {
            return Ok(());
        };

        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        timeline.connected_clips.push(clip.clone());

        if self.move_to_primary {
            // Remove from primary (would need to track the inserted clip ID)
            timeline.primary.clips.retain(|c| c.media_ref != clip.media_ref || c.start != clip.absolute_position(0));
        }

        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn description(&self) -> String {
        format!("Disconnect clip {}", self.clip_id)
    }
}

/// Overwrite connected clip to primary (breaks connection)
pub struct OverwriteToPrimaryCommand {
    pub connected_clip_id: Uuid,
    pub timeline_id: Uuid,
    created_primary_clip: Option<StoryClip>,
}

impl OverwriteToPrimaryCommand {
    pub fn new(connected_clip_id: Uuid, timeline_id: Uuid) -> Self {
        Self {
            connected_clip_id,
            timeline_id,
            created_primary_clip: None,
        }
    }
}

impl Command for OverwriteToPrimaryCommand {
    fn execute(&mut self, project: &mut Project) -> CommandResult {
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        let idx = timeline
            .connected_clips
            .iter()
            .position(|c| c.id == self.connected_clip_id)
            .ok_or(CommandError::ClipNotFound(self.connected_clip_id))?;

        let clip = timeline.connected_clips.remove(idx);
        let abs_pos = clip.absolute_position(0);

        let primary_clip = StoryClip::new(
            clip.media_ref,
            clip.name,
            abs_pos,
            clip.duration,
            clip.media_in,
            clip.media_out,
            clip.role,
        );

        // Use overwrite to handle gaps
        let overwrite_cmd = crate::commands::editing::OverwriteEditCommand::new(
            primary_clip.clone(),
            abs_pos,
            self.timeline_id,
        );
        overwrite_cmd.execute(project)?;

        self.created_primary_clip = Some(primary_clip);
        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn undo(&mut self, project: &mut Project) -> CommandResult {
        let Some(primary_clip) = self.created_primary_clip.take() else {
            return Ok(());
        };

        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        // Remove from primary
        timeline.primary.clips.retain(|c| c.id != primary_clip.id);

        // Restore as connected clip (we'd need to store the original connected clip for full undo)
        // For now, just remove from primary
        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn description(&self) -> String {
        format!("Overwrite connected clip {} to primary", self.connected_clip_id)
    }
}

/// Move connected clip to new anchor
pub struct MoveConnectedClipCommand {
    pub clip_id: Uuid,
    pub new_anchor: FrameCount,
    pub timeline_id: Uuid,
    old_anchor: Option<FrameCount>,
}

impl MoveConnectedClipCommand {
    pub fn new(clip_id: Uuid, new_anchor: FrameCount, timeline_id: Uuid) -> Self {
        Self {
            clip_id,
            new_anchor,
            timeline_id,
            old_anchor: None,
        }
    }
}

impl Command for MoveConnectedClipCommand {
    fn execute(&mut self, project: &mut Project) -> CommandResult {
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        let clip = timeline
            .connected_clips
            .iter_mut()
            .find(|c| c.id == self.clip_id)
            .ok_or(CommandError::ClipNotFound(self.clip_id))?;

        self.old_anchor = Some(clip.anchor);
        clip.anchor = self.new_anchor;

        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn undo(&mut self, project: &mut Project) -> CommandResult {
        let Some(old_anchor) = self.old_anchor else {
            return Ok(());
        };

        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        let clip = timeline
            .connected_clips
            .iter_mut()
            .find(|c| c.id == self.clip_id)
            .ok_or(CommandError::ClipNotFound(self.clip_id))?;

        clip.anchor = old_anchor;
        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn description(&self) -> String {
        format!("Move connected clip {} to anchor {}", self.clip_id, self.new_anchor)
    }
}

/// Change connected clip lane
pub struct ChangeConnectedClipLaneCommand {
    pub clip_id: Uuid,
    pub new_lane: u32,
    pub timeline_id: Uuid,
    old_lane: Option<u32>,
}

impl ChangeConnectedClipLaneCommand {
    pub fn new(clip_id: Uuid, new_lane: u32, timeline_id: Uuid) -> Self {
        Self {
            clip_id,
            new_lane,
            timeline_id,
            old_lane: None,
        }
    }
}

impl Command for ChangeConnectedClipLaneCommand {
    fn execute(&mut self, project: &mut Project) -> CommandResult {
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        let clip = timeline
            .connected_clips
            .iter_mut()
            .find(|c| c.id == self.clip_id)
            .ok_or(CommandError::ClipNotFound(self.clip_id))?;

        self.old_lane = Some(clip.lane_index);
        clip.lane_index = self.new_lane;

        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn undo(&mut self, project: &mut Project) -> CommandResult {
        let Some(old_lane) = self.old_lane else {
            return Ok(());
        };

        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        let clip = timeline
            .connected_clips
            .iter_mut()
            .find(|c| c.id == self.clip_id)
            .ok_or(CommandError::ClipNotFound(self.clip_id))?;

        clip.lane_index = old_lane;
        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn description(&self) -> String {
        format!("Change lane of connected clip {} to {}", self.clip_id, self.new_lane)
    }
}