//! Playback and navigation commands

use crate::commands::{Command, CommandError, CommandResult};
use crate::model::*;
use uuid::Uuid;

/// Set playhead position
pub struct SetPlayheadCommand {
    pub frame: FrameCount,
    pub timeline_id: Uuid,
    old_playhead: Option<FrameCount>,
}

impl SetPlayheadCommand {
    pub fn new(frame: FrameCount, timeline_id: Uuid) -> Self {
        Self {
            frame,
            timeline_id,
            old_playhead: None,
        }
    }
}

impl Command for SetPlayheadCommand {
    fn execute(&mut self, project: &mut Project) -> CommandResult {
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        self.old_playhead = Some(timeline.playhead);
        timeline.playhead = self.frame.min(timeline.duration());
        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn undo(&mut self, project: &mut Project) -> CommandResult {
        let Some(old) = self.old_playhead else {
            return Ok(());
        };
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;
        timeline.playhead = old;
        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn description(&self) -> String {
        format!("Set playhead to frame {}", self.frame)
    }
}

/// Step playhead by delta frames
pub struct StepPlayheadCommand {
    pub delta: i64,
    pub timeline_id: Uuid,
    old_playhead: Option<FrameCount>,
}

impl StepPlayheadCommand {
    pub fn new(delta: i64, timeline_id: Uuid) -> Self {
        Self { delta, timeline_id, old_playhead: None }
    }
}

impl Command for StepPlayheadCommand {
    fn execute(&mut self, project: &mut Project) -> CommandResult {
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        self.old_playhead = Some(timeline.playhead);
        let new_pos = (timeline.playhead as i64 + self.delta).clamp(0, timeline.duration() as i64) as FrameCount;
        timeline.playhead = new_pos;
        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn undo(&mut self, project: &mut Project) -> CommandResult {
        let Some(old) = self.old_playhead else { return Ok(()) };
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;
        timeline.playhead = old;
        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn description(&self) -> String {
        format!("Step playhead by {} frames", self.delta)
    }
}

/// Jump to next/previous edit point
pub struct JumpToEditPointCommand {
    pub direction: Direction,
    pub timeline_id: Uuid,
    old_playhead: Option<FrameCount>,
}

impl JumpToEditPointCommand {
    pub fn new(direction: Direction, timeline_id: Uuid) -> Self {
        Self { direction, timeline_id, old_playhead: None }
    }
}

impl Command for JumpToEditPointCommand {
    fn execute(&mut self, project: &mut Project) -> CommandResult {
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        self.old_playhead = Some(timeline.playhead);
        let edit_points = timeline.primary.edit_points();

        let new_pos = match self.direction {
            Direction::Forward => edit_points.iter().find(|&&p| p > timeline.playhead).copied(),
            Direction::Reverse => edit_points.iter().rev().find(|&&p| p < timeline.playhead).copied(),
        };

        if let Some(pos) = new_pos {
            timeline.playhead = pos;
        }
        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn undo(&mut self, project: &mut Project) -> CommandResult {
        let Some(old) = self.old_playhead else { return Ok(()) };
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;
        timeline.playhead = old;
        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn description(&self) -> String {
        format!("Jump to {:?} edit point", self.direction)
    }
}

/// Set selection
pub struct SetSelectionCommand {
    pub clip_ids: Vec<Uuid>,
    pub timeline_id: Uuid,
    old_selection: Option<SelectionState>,
}

impl SetSelectionCommand {
    pub fn new(clip_ids: Vec<Uuid>, timeline_id: Uuid) -> Self {
        Self { clip_ids, timeline_id, old_selection: None }
    }
}

impl Command for SetSelectionCommand {
    fn execute(&mut self, project: &mut Project) -> CommandResult {
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        self.old_selection = Some(timeline.selection.clone());
        timeline.selection.clips = self.clip_ids.clone();
        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn undo(&mut self, project: &mut Project) -> CommandResult {
        let Some(old) = self.old_selection.take() else { return Ok(()) };
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;
        timeline.selection = old;
        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn description(&self) -> String {
        format!("Set selection to {} clips", self.clip_ids.len())
    }
}

/// Add to selection (toggle)
pub struct ToggleSelectionCommand {
    pub clip_id: Uuid,
    pub timeline_id: Uuid,
    was_selected: bool,
}

impl ToggleSelectionCommand {
    pub fn new(clip_id: Uuid, timeline_id: Uuid) -> Self {
        Self { clip_id, timeline_id, was_selected: false }
    }
}

impl Command for ToggleSelectionCommand {
    fn execute(&mut self, project: &mut Project) -> CommandResult {
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        self.was_selected = timeline.selection.clips.contains(&self.clip_id);
        if self.was_selected {
            timeline.selection.clips.retain(|&id| id != self.clip_id);
        } else {
            timeline.selection.clips.push(self.clip_id);
        }
        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn undo(&mut self, project: &mut Project) -> CommandResult {
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        if self.was_selected {
            if !timeline.selection.clips.contains(&self.clip_id) {
                timeline.selection.clips.push(self.clip_id);
            }
        } else {
            timeline.selection.clips.retain(|&id| id != self.clip_id);
        }
        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn description(&self) -> String {
        format!("Toggle selection for clip {}", self.clip_id)
    }
}

/// Clear selection
pub struct ClearSelectionCommand {
    pub timeline_id: Uuid,
    old_selection: Option<SelectionState>,
}

impl ClearSelectionCommand {
    pub fn new(timeline_id: Uuid) -> Self {
        Self { timeline_id, old_selection: None }
    }
}

impl Command for ClearSelectionCommand {
    fn execute(&mut self, project: &mut Project) -> CommandResult {
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;

        self.old_selection = Some(timeline.selection.clone());
        timeline.selection.clips.clear();
        timeline.selection.range = None;
        timeline.selection.edit_points.clear();
        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn undo(&mut self, project: &mut Project) -> CommandResult {
        let Some(old) = self.old_selection.take() else { return Ok(()) };
        let timeline = project
            .timelines
            .get_mut(&self.timeline_id)
            .ok_or(CommandError::TimelineNotFound(self.timeline_id))?;
        timeline.selection = old;
        project.modified = chrono::Utc::now();
        Ok(())
    }

    fn description(&self) -> String {
        "Clear selection".to_string()
    }
}