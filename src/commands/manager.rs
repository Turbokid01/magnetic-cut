//! Command manager with undo/redo stacks

use crate::commands::{Command, CommandError, CommandResult};
use crate::model::Project;
use std::collections::VecDeque;

const MAX_HISTORY: usize = 100;

/// Manages command execution with undo/redo
pub struct CommandManager {
    undo_stack: VecDeque<Box<dyn Command>>,
    redo_stack: VecDeque<Box<dyn Command>>,
    max_history: usize,
}

impl CommandManager {
    pub fn new() -> Self {
        Self {
            undo_stack: VecDeque::with_capacity(MAX_HISTORY),
            redo_stack: VecDeque::with_capacity(MAX_HISTORY),
            max_history: MAX_HISTORY,
        }
    }

    pub fn execute(&mut self, mut command: Box<dyn Command>, project: &mut Project) -> CommandResult {
        command.execute(project)?;

        // Push to undo stack
        if self.undo_stack.len() >= self.max_history {
            self.undo_stack.pop_front();
        }
        self.undo_stack.push_back(command);

        // Clear redo stack on new command
        self.redo_stack.clear();

        Ok(())
    }

    pub fn undo(&mut self, project: &mut Project) -> CommandResult {
        let Some(mut command) = self.undo_stack.pop_back() else {
            return Ok(());
        };

        command.undo(project)?;

        if self.redo_stack.len() >= self.max_history {
            self.redo_stack.pop_front();
        }
        self.redo_stack.push_back(command);

        Ok(())
    }

    pub fn redo(&mut self, project: &mut Project) -> CommandResult {
        let Some(mut command) = self.redo_stack.pop_back() else {
            return Ok(());
        };

        command.execute(project)?;

        if self.undo_stack.len() >= self.max_history {
            self.undo_stack.pop_front();
        }
        self.undo_stack.push_back(command);

        Ok(())
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn undo_description(&self) -> Option<String> {
        self.undo_stack.back().map(|c| c.description())
    }

    pub fn redo_description(&self) -> Option<String> {
        self.redo_stack.back().map(|c| c.description())
    }

    pub fn clear(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
    }

    pub fn history_count(&self) -> (usize, usize) {
        (self.undo_stack.len(), self.redo_stack.len())
    }
}

impl Default for CommandManager {
    fn default() -> Self {
        Self::new()
    }
}