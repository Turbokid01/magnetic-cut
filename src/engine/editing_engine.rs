//! High-level editing engine that orchestrates commands

use crate::commands::{
    editing::*,
    connected::*,
    playback::*,
    manager::CommandManager,
    Command, CommandError, CommandResult,
};
use crate::model::*;
use uuid::Uuid;

/// Editing engine providing high-level operations
pub struct EditingEngine {
    command_manager: CommandManager,
}

impl EditingEngine {
    pub fn new() -> Self {
        Self {
            command_manager: CommandManager::new(),
        }
    }

    pub fn command_manager(&self) -> &CommandManager {
        &self.command_manager
    }

    pub fn command_manager_mut(&mut self) -> &mut CommandManager {
        &mut self.command_manager
    }

    /// Execute a command
    pub fn execute(&mut self, command: Box<dyn Command>, project: &mut Project) -> CommandResult {
        self.command_manager.execute(command, project)
    }

    /// Undo last command
    pub fn undo(&mut self, project: &mut Project) -> CommandResult {
        self.command_manager.undo(project)
    }

    /// Redo last undone command
    pub fn redo(&mut self, project: &mut Project) -> CommandResult {
        self.command_manager.redo(project)
    }

    // ===== Primary Storyline Operations =====

    /// Ripple insert clip at frame position
    pub fn ripple_insert(
        &mut self,
        project: &mut Project,
        timeline_id: Uuid,
        media_ref: Uuid,
        name: String,
        at: FrameCount,
        duration: FrameCount,
        media_in: FrameCount,
        media_out: FrameCount,
        role: Role,
    ) -> CommandResult {
        let clip = StoryClip::new(media_ref, name, at, duration, media_in, media_out, role);
        let cmd = RippleInsertCommand::new(clip, at, timeline_id);
        self.execute(Box::new(cmd), project)
    }

    /// Ripple delete clip
    pub fn ripple_delete(&mut self, project: &mut Project, timeline_id: Uuid, clip_id: Uuid) -> CommandResult {
        let cmd = RippleDeleteCommand::new(clip_id, timeline_id);
        self.execute(Box::new(cmd), project)
    }

    /// Ripple trim clip
    pub fn ripple_trim(
        &mut self,
        project: &mut Project,
        timeline_id: Uuid,
        clip_id: Uuid,
        new_duration: FrameCount,
        edge: Edge,
    ) -> CommandResult {
        let cmd = RippleTrimCommand::new(clip_id, new_duration, edge, timeline_id);
        self.execute(Box::new(cmd), project)
    }

    /// Overwrite edit (position mode)
    pub fn overwrite_edit(
        &mut self,
        project: &mut Project,
        timeline_id: Uuid,
        media_ref: Uuid,
        name: String,
        at: FrameCount,
        duration: FrameCount,
        media_in: FrameCount,
        media_out: FrameCount,
        role: Role,
    ) -> CommandResult {
        let clip = StoryClip::new(media_ref, name, at, duration, media_in, media_out, role);
        let cmd = OverwriteEditCommand::new(clip, at, timeline_id);
        self.execute(Box::new(cmd), project)
    }

    /// Place clip at exact position
    pub fn place_at(
        &mut self,
        project: &mut Project,
        timeline_id: Uuid,
        media_ref: Uuid,
        name: String,
        at: FrameCount,
        duration: FrameCount,
        media_in: FrameCount,
        media_out: FrameCount,
        role: Role,
    ) -> CommandResult {
        let clip = StoryClip::new(media_ref, name, at, duration, media_in, media_out, role);
        let cmd = PlaceAtCommand::new(clip, at, timeline_id);
        self.execute(Box::new(cmd), project)
    }

    /// Roll edit between adjacent clips
    pub fn roll_edit(
        &mut self,
        project: &mut Project,
        timeline_id: Uuid,
        edit_point_idx: usize,
        delta: i64,
    ) -> CommandResult {
        let cmd = RollEditCommand::new(edit_point_idx, delta, timeline_id);
        self.execute(Box::new(cmd), project)
    }

    /// Slip edit (move media within clip)
    pub fn slip_edit(
        &mut self,
        project: &mut Project,
        timeline_id: Uuid,
        clip_id: Uuid,
        delta: i64,
    ) -> CommandResult {
        let cmd = SlipEditCommand::new(clip_id, delta, timeline_id);
        self.execute(Box::new(cmd), project)
    }

    /// Slide edit (move clip, adjust neighbors)
    pub fn slide_edit(
        &mut self,
        project: &mut Project,
        timeline_id: Uuid,
        clip_id: Uuid,
        delta: i64,
    ) -> CommandResult {
        let cmd = SlideEditCommand::new(clip_id, delta, timeline_id);
        self.execute(Box::new(cmd), project)
    }

    /// Extend edit from one edge
    pub fn extend_edit(
        &mut self,
        project: &mut Project,
        timeline_id: Uuid,
        clip_id: Uuid,
        edge: Edge,
        new_duration: FrameCount,
    ) -> CommandResult {
        let cmd = ExtendEditCommand::new(clip_id, edge, new_duration, timeline_id);
        self.execute(Box::new(cmd), project)
    }

    /// Blade (split) clip at frame
    pub fn blade_edit(
        &mut self,
        project: &mut Project,
        timeline_id: Uuid,
        clip_id: Uuid,
        at_frame: FrameCount,
    ) -> CommandResult {
        let cmd = BladeEditCommand::new(clip_id, at_frame, timeline_id);
        self.execute(Box::new(cmd), project)
    }

    // ===== Connected Clip Operations =====

    /// Connect clip to primary at anchor
    pub fn connect_clip(
        &mut self,
        project: &mut Project,
        timeline_id: Uuid,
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
    ) -> CommandResult {
        let clip = ConnectedClip::new(
            media_ref, name, anchor, offset, offset_negative,
            duration, media_in, media_out, role, lane_index, connection_type
        );
        let cmd = ConnectClipCommand::new(clip, anchor, timeline_id);
        self.execute(Box::new(cmd), project)
    }

    /// Disconnect clip
    pub fn disconnect_clip(
        &mut self,
        project: &mut Project,
        timeline_id: Uuid,
        clip_id: Uuid,
        move_to_primary: bool,
    ) -> CommandResult {
        let cmd = DisconnectClipCommand::new(clip_id, timeline_id, move_to_primary);
        self.execute(Box::new(cmd), project)
    }

    /// Overwrite connected clip to primary
    pub fn overwrite_to_primary(
        &mut self,
        project: &mut Project,
        timeline_id: Uuid,
        connected_clip_id: Uuid,
    ) -> CommandResult {
        let cmd = OverwriteToPrimaryCommand::new(connected_clip_id, timeline_id);
        self.execute(Box::new(cmd), project)
    }

    /// Move connected clip to new anchor
    pub fn move_connected_clip(
        &mut self,
        project: &mut Project,
        timeline_id: Uuid,
        clip_id: Uuid,
        new_anchor: FrameCount,
    ) -> CommandResult {
        let cmd = MoveConnectedClipCommand::new(clip_id, new_anchor, timeline_id);
        self.execute(Box::new(cmd), project)
    }

    /// Change connected clip lane
    pub fn change_connected_clip_lane(
        &mut self,
        project: &mut Project,
        timeline_id: Uuid,
        clip_id: Uuid,
        new_lane: u32,
    ) -> CommandResult {
        let cmd = ChangeConnectedClipLaneCommand::new(clip_id, new_lane, timeline_id);
        self.execute(Box::new(cmd), project)
    }

    // ===== Playback/Navigation =====

    /// Set playhead position
    pub fn set_playhead(&mut self, project: &mut Project, timeline_id: Uuid, frame: FrameCount) -> CommandResult {
        let cmd = SetPlayheadCommand::new(frame, timeline_id);
        self.execute(Box::new(cmd), project)
    }

    /// Step playhead by delta
    pub fn step_playhead(&mut self, project: &mut Project, timeline_id: Uuid, delta: i64) -> CommandResult {
        let cmd = StepPlayheadCommand::new(delta, timeline_id);
        self.execute(Box::new(cmd), project)
    }

    /// Jump to next/prev edit point
    pub fn jump_to_edit_point(&mut self, project: &mut Project, timeline_id: Uuid, direction: Direction) -> CommandResult {
        let cmd = JumpToEditPointCommand::new(direction, timeline_id);
        self.execute(Box::new(cmd), project)
    }

    /// Set selection
    pub fn set_selection(&mut self, project: &mut Project, timeline_id: Uuid, clip_ids: Vec<Uuid>) -> CommandResult {
        let cmd = SetSelectionCommand::new(clip_ids, timeline_id);
        self.execute(Box::new(cmd), project)
    }

    /// Toggle clip in selection
    pub fn toggle_selection(&mut self, project: &mut Project, timeline_id: Uuid, clip_id: Uuid) -> CommandResult {
        let cmd = ToggleSelectionCommand::new(clip_id, timeline_id);
        self.execute(Box::new(cmd), project)
    }

    /// Clear selection
    pub fn clear_selection(&mut self, project: &mut Project, timeline_id: Uuid) -> CommandResult {
        let cmd = ClearSelectionCommand::new(timeline_id);
        self.execute(Box::new(cmd), project)
    }

    // ===== Query helpers =====

    pub fn can_undo(&self) -> bool {
        self.command_manager.can_undo()
    }

    pub fn can_redo(&self) -> bool {
        self.command_manager.can_redo()
    }

    pub fn undo_description(&self) -> Option<String> {
        self.command_manager.undo_description()
    }

    pub fn redo_description(&self) -> Option<String> {
        self.command_manager.redo_description()
    }
}

impl Default for EditingEngine {
    fn default() -> Self {
        Self::new()
    }
}