//! Media browser with filmstrip thumbnails, in/out points, and clip selection

use crate::engine::MediaEngine;
use crate::model::*;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

/// Thumbnail for filmstrip display
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Thumbnail {
    pub frame: FrameCount,
    pub image_data: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub media_id: Uuid,
}

/// Filmstrip generator for media clips
pub struct FilmstripGenerator {
    media_engine: Arc<RwLock<MediaEngine>>,
    default_interval: FrameCount,
    default_count: usize,
    thumbnail_width: u32,
}

impl FilmstripGenerator {
    pub fn new(media_engine: Arc<RwLock<MediaEngine>>) -> Self {
        Self {
            media_engine,
            default_interval: 150, // 5 seconds at 30fps
            default_count: 20,
            thumbnail_width: 160,
        }
    }

    pub fn with_interval(mut self, interval: FrameCount) -> Self {
        self.default_interval = interval;
        self
    }

    pub fn with_count(mut self, count: usize) -> Self {
        self.default_count = count;
        self
    }

    pub fn with_thumbnail_width(mut self, width: u32) -> Self {
        self.thumbnail_width = width;
        self
    }

    /// Generate filmstrip thumbnails for a media clip
    pub async fn generate_filmstrip(
        &self,
        media_id: Uuid,
        interval: Option<FrameCount>,
        count: Option<usize>,
    ) -> Result<Vec<Thumbnail>, MediaBrowserError> {
        let interval = interval.unwrap_or(self.default_interval);
        let count = count.unwrap_or(self.default_count);

        let media_engine = self.media_engine.read().await;
        let media = media_engine
            .get_media(media_id)
            .await
            .ok_or(MediaBrowserError::MediaNotFound)?;

        let mut thumbnails = Vec::with_capacity(count);
        let duration = media.duration;

        for i in 0..count {
            let frame = (i as FrameCount * interval).min(duration.saturating_sub(1));
            match media_engine.generate_thumbnail(media_id, frame, self.thumbnail_width).await {
                Ok(image_data) => {
                    // We need to decode to get dimensions - for now use placeholder
                    thumbnails.push(Thumbnail {
                        frame,
                        image_data,
                        width: self.thumbnail_width,
                        height: (self.thumbnail_width as f32 * 9.0 / 16.0) as u32,
                        media_id,
                    });
                }
                Err(_) => {
                    // Skip frames that can't be decoded
                    continue;
                }
            }

            if frame >= duration {
                break;
            }
        }

        Ok(thumbnails)
    }

    /// Generate thumbnails at specific frames
    pub async fn generate_at_frames(
        &self,
        media_id: Uuid,
        frames: &[FrameCount],
    ) -> Result<Vec<Thumbnail>, MediaBrowserError> {
        let media_engine = self.media_engine.read().await;
        let mut thumbnails = Vec::with_capacity(frames.len());

        for &frame in frames {
            match media_engine.generate_thumbnail(media_id, frame, self.thumbnail_width).await {
                Ok(image_data) => {
                    thumbnails.push(Thumbnail {
                        frame,
                        image_data,
                        width: self.thumbnail_width,
                        height: (self.thumbnail_width as f32 * 9.0 / 16.0) as u32,
                        media_id,
                    });
                }
                Err(_) => continue,
            }
        }

        Ok(thumbnails)
    }
}

/// Media browser state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaBrowserState {
    pub view_mode: ViewMode,
    pub sort_by: SortBy,
    pub filter: MediaFilter,
    pub filmstrip_interval: FrameCount,
    pub selected_clips: Vec<Uuid>,
    pub browser_in_point: Option<FrameCount>,
    pub browser_out_point: Option<FrameCount>,
    pub hovered_clip: Option<Uuid>,
    pub scroll_position: f32,
    pub preview_clip: Option<Uuid>, // Currently previewed clip in viewer
}

impl Default for MediaBrowserState {
    fn default() -> Self {
        Self {
            view_mode: ViewMode::Filmstrip,
            sort_by: SortBy::Date,
            filter: MediaFilter::default(),
            filmstrip_interval: 150,
            selected_clips: Vec::new(),
            browser_in_point: None,
            browser_out_point: None,
            hovered_clip: None,
            scroll_position: 0.0,
            preview_clip: None,
        }
    }
}

/// Media browser engine
pub struct MediaBrowser {
    state: MediaBrowserState,
    filmstrip_generator: FilmstripGenerator,
    media_pool: Arc<RwLock<HashMap<Uuid, MediaRef>>>,
}

impl MediaBrowser {
    pub fn new(
        media_engine: Arc<RwLock<MediaEngine>>,
        media_pool: Arc<RwLock<HashMap<Uuid, MediaRef>>>,
    ) -> Self {
        Self {
            state: MediaBrowserState::default(),
            filmstrip_generator: FilmstripGenerator::new(media_engine),
            media_pool,
        }
    }

    pub fn state(&self) -> &MediaBrowserState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut MediaBrowserState {
        &mut self.state
    }

    /// Set view mode
    pub fn set_view_mode(&mut self, mode: ViewMode) {
        self.state.view_mode = mode;
    }

    /// Set sort order
    pub fn set_sort_by(&mut self, sort: SortBy) {
        self.state.sort_by = sort;
    }

    /// Set filter
    pub fn set_filter(&mut self, filter: MediaFilter) {
        self.state.filter = filter;
    }

    /// Set filmstrip interval
    pub fn set_filmstrip_interval(&mut self, interval: FrameCount) {
        self.state.filmstrip_interval = interval.max(1);
        self.filmstrip_generator = self.filmstrip_generator.with_interval(interval);
    }

    /// Set in point on selected clip
    pub fn set_in_point(&mut self, frame: FrameCount) {
        self.state.browser_in_point = Some(frame);
        // Ensure in <= out
        if let Some(out) = self.state.browser_out_point {
            if frame > out {
                self.state.browser_out_point = Some(frame);
            }
        }
    }

    /// Set out point on selected clip
    pub fn set_out_point(&mut self, frame: FrameCount) {
        self.state.browser_out_point = Some(frame);
        // Ensure in <= out
        if let Some(in_point) = self.state.browser_in_point {
            if frame < in_point {
                self.state.browser_in_point = Some(frame);
            }
        }
    }

    /// Clear in/out points
    pub fn clear_range(&mut self) {
        self.state.browser_in_point = None;
        self.state.browser_out_point = None;
    }

    /// Get selection range (browser in/out points)
    pub fn selection_range(&self) -> Option<FrameRange> {
        match (self.state.browser_in_point, self.state.browser_out_point) {
            (Some(start), Some(end)) if start < end => Some(FrameRange::new(start, end)),
            _ => None,
        }
    }

    /// Select/deselect a clip
    pub fn select_clip(&mut self, media_id: Uuid, toggle: bool) {
        if toggle {
            if let Some(pos) = self.state.selected_clips.iter().position(|&id| id == media_id) {
                self.state.selected_clips.remove(pos);
            } else {
                self.state.selected_clips.push(media_id);
            }
        } else {
            self.state.selected_clips = vec![media_id];
        }
    }

    /// Clear all selections
    pub fn clear_selection(&mut self) {
        self.state.selected_clips.clear();
    }

    /// Select next clip in filtered list
    pub async fn select_next(&mut self) {
        let filtered = self.filtered_media().await;
        if filtered.is_empty() {
            return;
        }

        let current = self.state.selected_clips.first().copied();
        let next = if let Some(current) = current {
            filtered
                .iter()
                .find(|m| m.id > current)
                .or_else(|| filtered.first())
        } else {
            filtered.first()
        };

        if let Some(media) = next {
            self.state.selected_clips = vec![media.id];
        }
    }

    /// Select previous clip in filtered list
    pub async fn select_prev(&mut self) {
        let filtered = self.filtered_media().await;
        if filtered.is_empty() {
            return;
        }

        let current = self.state.selected_clips.first().copied();
        let prev = if let Some(current) = current {
            filtered
                .iter()
                .rev()
                .find(|m| m.id < current)
                .or_else(|| filtered.last())
        } else {
            filtered.last()
        };

        if let Some(media) = prev {
            self.state.selected_clips = vec![media.id];
        }
    }

    /// Set hovered clip
    pub fn set_hovered(&mut self, media_id: Option<Uuid>) {
        self.state.hovered_clip = media_id;
    }

    /// Set preview clip (for viewer)
    pub fn set_preview_clip(&mut self, media_id: Option<Uuid>) {
        self.state.preview_clip = media_id;
    }

    /// Get filtered and sorted media list
    pub async fn filtered_media(&self) -> Vec<MediaRef> {
        let pool = self.media_pool.read().await;
        let mut media: Vec<MediaRef> = pool.values().cloned().collect();

        // Apply filter
        media.retain(|m| self.matches_filter(m));

        // Apply sort
        self.sort_media(&mut media);

        media
    }

    fn matches_filter(&self, media: &MediaRef) -> bool {
        // Type filter
        if let Some(filter_type) = self.state.filter.media_type {
            if media.media_type != filter_type {
                return false;
            }
        }

        // Keyword filter (search in name/path)
        if let Some(keyword) = &self.state.filter.keyword {
            let keyword = keyword.to_lowercase();
            if !media.path.to_lowercase().contains(&keyword) {
                return false;
            }
        }

        // Rating filter
        if let Some(rating) = self.state.filter.rating {
            // For now, we don't store ratings in MediaRef
            // This would need to be extended
            let _ = rating;
        }

        true
    }

    fn sort_media(&self, media: &mut [MediaRef]) {
        match self.state.sort_by {
            SortBy::Name => media.sort_by(|a, b| a.path.cmp(&b.path)),
            SortBy::Date => media.sort_by(|a, b| b.metadata.duration_seconds.unwrap_or(0.0).partial_cmp(&a.metadata.duration_seconds.unwrap_or(0.0)).unwrap()),
            SortBy::Duration => media.sort_by(|a, b| b.duration.cmp(&a.duration)),
            SortBy::Type => media.sort_by(|a, b| format!("{:?}", a.media_type).cmp(&format!("{:?}", b.media_type))),
        }
    }

    /// Generate filmstrip for selected clip
    pub async fn generate_filmstrip(&self, media_id: Uuid) -> Result<Vec<Thumbnail>, MediaBrowserError> {
        self.filmstrip_generator
            .generate_filmstrip(media_id, Some(self.state.filmstrip_interval), None)
            .await
    }

    /// Generate filmstrip for selected clip with custom count
    pub async fn generate_filmstrip_count(
        &self,
        media_id: Uuid,
        count: usize,
    ) -> Result<Vec<Thumbnail>, MediaBrowserError> {
        self.filmstrip_generator
            .generate_filmstrip(media_id, Some(self.state.filmstrip_interval), Some(count))
            .await
    }

    /// Get selected media refs
    pub async fn selected_media(&self) -> Vec<MediaRef> {
        let pool = self.media_pool.read().await;
        self.state
            .selected_clips
            .iter()
            .filter_map(|id| pool.get(id).cloned())
            .collect()
    }

    /// Get preview media ref
    pub async fn preview_media(&self) -> Option<MediaRef> {
        let pool = self.media_pool.read().await;
        self.state.preview_clip.and_then(|id| pool.get(&id).cloned())
    }

    /// Get media by ID
    pub async fn get_media(&self, id: Uuid) -> Option<MediaRef> {
        let pool = self.media_pool.read().await;
        pool.get(&id).cloned()
    }
}

/// Media browser errors
#[derive(Debug, thiserror::Error)]
pub enum MediaBrowserError {
    #[error("Media not found")]
    MediaNotFound,
    #[error("Media engine error: {0}")]
    MediaEngine(#[from] crate::engine::media_engine::MediaError),
    #[error("Invalid range: in point >= out point")]
    InvalidRange,
}