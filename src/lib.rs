//! Video Editor - Clean-room magnetic timeline video editor
//!
//! This library provides the core data model, editing engine, and media handling
//! for a Final Cut Pro-inspired video editor.

pub mod model;
pub mod engine;
pub mod commands;
pub mod util;

// Re-export core types
pub use model::*;
pub use engine::{TimelineModel, EditingEngine, MediaEngine};
pub use commands::{Command, CommandManager, CommandError};
pub use util::serialization::{save_project, load_project, export_fcpxml, SerializationError};