//! Command pattern for undo/redo

use crate::model::*;
use uuid::Uuid;

/// Trait for all editable commands
pub trait Command: Send + Sync {
    fn execute(&mut self, project: &mut Project) -> Result<(), CommandError>;
    fn undo(&mut self, project: &mut Project) -> Result<(), CommandError>;
    fn description(&self) -> String;
}

/// Command execution errors
#[derive(Debug, thiserror::Error)]
pub enum CommandError {
    #[error("Clip not found: {0}")]
    ClipNotFound(Uuid),
    #[error("Timeline not found: {0}")]
    TimelineNotFound(Uuid),
    #[error("Media not found: {0}")]
    MediaNotFound(Uuid),
    #[error("Invalid operation: {0}")]
    InvalidOperation(String),
    #[error("Invalid frame position: {0}")]
    InvalidFrame(FrameCount),
}

/// Result type for commands
pub type CommandResult = Result<(), CommandError>;

pub mod editing;
pub mod connected;
pub mod playback;
pub mod manager;
pub mod three_point;

pub use editing::*;
pub use connected::*;
pub use playback::*;
pub use manager::*;
pub use three_point::*;