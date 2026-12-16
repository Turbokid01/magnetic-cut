//! UI module - High-level UI components and state management

pub mod media_browser_panel;
pub mod inspector_panel;
pub mod audio_lane_manager;
pub mod timeline_panel;
pub mod viewer_panel;
pub mod toolbar;

pub use media_browser_panel::{MediaBrowserPanel, BrowserPanelState};
pub use inspector_panel::{InspectorPanel, InspectorPanelState};
pub use audio_lane_manager::{AudioLaneManager, AudioLaneState, LaneLayout, LaneHit};
pub use timeline_panel::{TimelinePanel, TimelinePanelState};
pub use viewer_panel::{ViewerPanel, ViewerPanelState};
pub use toolbar::{Toolbar, ToolMode, ToolbarState};