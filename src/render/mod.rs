//! Render module - GPU-accelerated rendering for timeline and viewer

pub mod timeline_renderer;
pub mod viewer_renderer;
pub mod scope_renderer;

pub use timeline_renderer::{TimelineRenderer, RenderCommand, ClipRenderData, LaneRenderData, Viewport};
pub use viewer_renderer::{ViewerRenderer, ViewerFrame, OverlayData, ScopeData, AudioMeters};
pub use scope_renderer::{ScopeRenderer, WaveformScope, VectorscopeScope, HistogramScope};