//! Project serialization (.fcpedit format)

use crate::model::*;
use serde::{Deserialize, Serialize};
use std::path::Path;
use uuid::Uuid;

/// Serializable project format
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SerializableProject {
    pub version: u32,
    pub project: ProjectData,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectData {
    pub id: Uuid,
    pub name: String,
    pub created: String, // ISO 8601
    pub modified: String,
    pub settings: ProjectSettings,
    pub media: Vec<MediaRef>,
    pub timelines: HashMap<Uuid, Timeline>,
    pub active_timeline: Uuid,
    pub window_state: WindowState,
}

impl From<Project> for SerializableProject {
    fn from(project: Project) -> Self {
        Self {
            version: project.version,
            project: ProjectData {
                id: project.id,
                name: project.name,
                created: project.created.to_rfc3339(),
                modified: project.modified.to_rfc3339(),
                settings: project.settings,
                media: project.media,
                timelines: project.timelines,
                active_timeline: project.active_timeline,
                window_state: project.window_state,
            },
        }
    }
}

impl TryFrom<SerializableProject> for Project {
    type Error = serde_json::Error;

    fn try_from(serializable: SerializableProject) -> Result<Self, Self::Error> {
        let created = chrono::DateTime::parse_from_rfc3339(&serializable.project.created)
            .map(|dt| dt.with_timezone(&chrono::Utc))
            .map_err(|e| serde_json::Error::custom(e))?;

        let modified = chrono::DateTime::parse_from_rfc3339(&serializable.project.modified)
            .map(|dt| dt.with_timezone(&chrono::Utc))
            .map_err(|e| serde_json::Error::custom(e))?;

        Ok(Project {
            version: serializable.version,
            id: serializable.project.id,
            name: serializable.project.name,
            created,
            modified,
            settings: serializable.project.settings,
            media: serializable.project.media,
            timelines: serializable.project.timelines,
            active_timeline: serializable.project.active_timeline,
            window_state: serializable.project.window_state,
        })
    }
}

/// Save project to .fcpedit file
pub fn save_project(project: &Project, path: impl AsRef<Path>) -> Result<(), SerializationError> {
    let serializable = SerializableProject::from(project.clone());
    let json = serde_json::to_string_pretty(&serializable)?;
    std::fs::write(path, json)?;
    Ok(())
}

/// Load project from .fcpedit file
pub fn load_project(path: impl AsRef<Path>) -> Result<Project, SerializationError> {
    let json = std::fs::read_to_string(path)?;
    let serializable: SerializableProject = serde_json::from_str(&json)?;
    Project::try_from(serializable)
}

/// Export timeline as FCPXML (for interchange)
pub fn export_fcpxml(timeline: &Timeline) -> Result<String, SerializationError> {
    // Basic FCPXML structure
    let mut xml = String::new();
    xml.push_str(r#"<?xml version="1.0" encoding="UTF-8"?>"#);
    xml.push_str("\n");
    xml.push_str(r#"<fcpxml version="1.10">"#);
    xml.push_str("\n");
    xml.push_str("  <resources>\n");
    xml.push_str("    <format id=\"r1\" name=\"FFVideoFormat1080p30\" frameDuration=\"1001/30000s\" width=\"1920\" height=\"1080\" colorSpace=\"1-1-1 (Rec. 709)\"/>\n");
    xml.push_str("  </resources>\n");
    xml.push_str("  <library location=\"file:///\">\n");
    xml.push_str(&format!("    <event name=\"{}\">\n", timeline.name));
    xml.push_str(&format!("      <project name=\"{}\">\n", timeline.name));
    xml.push_str("        <sequence format=\"r1\" tcFormat=\"NDF\" tcStart=\"0s\">\n");

    // Primary storyline
    xml.push_str("          <spine>\n");
    for clip in &timeline.primary.clips {
        if clip.is_gap {
            xml.push_str(&format!(
                "            <gap name=\"{}\" offset=\"{}s\" duration=\"{}s\" start=\"{}s\"/>\n",
                clip.name,
                clip.start as f64 / timeline.settings.frame_rate as f64,
                clip.duration as f64 / timeline.settings.frame_rate as f64,
                clip.media_in as f64 / timeline.settings.frame_rate as f64
            ));
        } else {
            xml.push_str(&format!(
                "            <clip name=\"{}\" offset=\"{}s\" duration=\"{}s\" start=\"{}s\" ref=\"r{}\"/>\n",
                clip.name,
                clip.start as f64 / timeline.settings.frame_rate as f64,
                clip.duration as f64 / timeline.settings.frame_rate as f64,
                clip.media_in as f64 / timeline.settings.frame_rate as f64,
                clip.media_ref.as_u128() & 0xFFFF
            ));
        }
    }
    xml.push_str("          </spine>\n");

    xml.push_str("        </sequence>\n");
    xml.push_str("      </project>\n");
    xml.push_str("    </event>\n");
    xml.push_str("  </library>\n");
    xml.push_str("</fcpxml>\n");

    Ok(xml)
}

/// Serialization errors
#[derive(Debug, thiserror::Error)]
pub enum SerializationError {
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Date parse error: {0}")]
    DateParse(#[from] chrono::ParseError),
}