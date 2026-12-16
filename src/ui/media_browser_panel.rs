//! Media browser panel - Filmstrip/List/Grid views with thumbnails

use crate::engine::{MediaBrowser, MediaBrowserState, Thumbnail};
use crate::model::*;
use std::collections::HashMap;
use uuid::Uuid;

/// Media browser panel state
#[derive(Debug, Clone)]
pub struct BrowserPanelState {
    pub browser_state: MediaBrowserState,
    pub categories: Vec<MediaCategory>,
    pub selected_category: Option<usize>,
    pub search_query: String,
    pub drag_state: Option<DragState>,
    pub hover_thumbnail: Option<HoverThumbnail>,
    pub context_menu: Option<ContextMenuState>,
    pub sidebar_width: f32,
    pub thumbnail_size: ThumbnailSize,
}

impl Default for BrowserPanelState {
    fn default() -> Self {
        Self {
            browser_state: MediaBrowserState::default(),
            categories: MediaCategory::default_categories(),
            selected_category: Some(0), // "All"
            search_query: String::new(),
            drag_state: None,
            hover_thumbnail: None,
            context_menu: None,
            sidebar_width: 200.0,
            thumbnail_size: ThumbnailSize::Medium,
        }
    }
}

/// Media category for sidebar
#[derive(Debug, Clone)]
pub struct MediaCategory {
    pub name: String,
    pub icon: String,
    pub filter: Option<MediaFilter>,
    pub count: usize,
}

impl MediaCategory {
    pub fn default_categories() -> Vec<Self> {
        vec![
            Self { name: "All".to_string(), icon: "grid".to_string(), filter: None, count: 0 },
            Self { name: "Video".to_string(), icon: "video".to_string(), filter: Some(MediaFilter { media_type: Some(MediaType::Video), keyword: None, rating: None }), count: 0 },
            Self { name: "Audio".to_string(), icon: "music".to_string(), filter: Some(MediaFilter { media_type: Some(MediaType::Audio), keyword: None, rating: None }), count: 0 },
            Self { name: "Images".to_string(), icon: "image".to_string(), filter: Some(MediaFilter { media_type: Some(MediaType::Image), keyword: None, rating: None }), count: 0 },
            Self { name: "Favorites".to_string(), icon: "star".to_string(), filter: Some(MediaFilter { media_type: None, keyword: None, rating: Some(Rating::Favorite) }), count: 0 },
            Self { name: "Used in Project".to_string(), icon: "check".to_string(), filter: None, count: 0 }, // Special
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThumbnailSize {
    Small,   // 120px
    Medium,  // 160px
    Large,   // 240px
    XLarge,  // 320px
}

impl ThumbnailSize {
    pub fn px(&self) -> f32 {
        match self {
            Self::Small => 120.0,
            Self::Medium => 160.0,
            Self::Large => 240.0,
            Self::XLarge => 320.0,
        }
    }
}

/// Drag and drop state
#[derive(Debug, Clone)]
pub struct DragState {
    pub source: DragSource,
    pub media_ids: Vec<Uuid>,
    pub start_position: (f32, f32),
    pub current_position: (f32, f32),
    pub valid_drop_target: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragSource {
    MediaBrowser,
    Timeline,
    Viewer,
    FileSystem,
}

/// Hover thumbnail for scrubbing
#[derive(Debug, Clone)]
pub struct HoverThumbnail {
    pub media_id: Uuid,
    pub frame: FrameCount,
    pub position: (f32, f32),
    pub thumbnail: Thumbnail,
}

/// Context menu state
#[derive(Debug, Clone)]
pub struct ContextMenuState {
    pub position: (f32, f32),
    pub media_id: Option<Uuid>,
    pub items: Vec<ContextMenuItem>,
}

#[derive(Debug, Clone)]
pub struct ContextMenuItem {
    pub label: String,
    pub action: ContextMenuAction,
    pub enabled: bool,
    pub shortcut: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextMenuAction {
    Insert,
    Overwrite,
    Connect,
    Replace,
    Append,
    RevealInFinder,
    Rename,
    Delete,
    Properties,
    GenerateProxy,
    AnalyzeAudio,
    SetPosterFrame,
}

/// Main media browser panel
pub struct MediaBrowserPanel {
    state: BrowserPanelState,
    thumbnail_cache: HashMap<Uuid, Vec<Thumbnail>>,
    virtual_list: VirtualList,
    filmstrip_scrubber: FilmstripScrubber,
}

impl MediaBrowserPanel {
    pub fn new() -> Self {
        Self {
            state: BrowserPanelState::default(),
            thumbnail_cache: HashMap::new(),
            virtual_list: VirtualList::new(),
            filmstrip_scrubber: FilmstripScrubber::new(),
        }
    }

    pub fn state(&self) -> &BrowserPanelState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut BrowserPanelState {
        &mut self.state
    }

    /// Update filtered media and virtual list
    pub async fn update_media(&mut self, browser: &MediaBrowser) {
        let media = browser.filtered_media().await;
        self.update_categories(&media);
        self.virtual_list.set_items(media);

        // Update counts
        for cat in &mut self.state.categories {
            if let Some(filter) = &cat.filter {
                cat.count = media.iter().filter(|m| self.matches_filter(m, filter)).count();
            } else if cat.name == "All" {
                cat.count = media.len();
            }
        }
    }

    fn update_categories(&mut self, media: &[MediaRef]) {
        for cat in &mut self.state.categories {
            if let Some(filter) = &cat.filter {
                cat.count = media.iter().filter(|m| self.matches_filter(m, filter)).count();
            } else if cat.name == "All" {
                cat.count = media.len();
            } else if cat.name == "Used in Project" {
                // Would check timeline for usage
                cat.count = 0;
            }
        }
    }

    fn matches_filter(&self, media: &MediaRef, filter: &MediaFilter) -> bool {
        if let Some(t) = filter.media_type {
            if media.media_type != t { return false; }
        }
        if let Some(kw) = &filter.keyword {
            if !media.path.to_lowercase().contains(&kw.to_lowercase()) { return false; }
        }
        if let Some(rating) = filter.rating {
            // Check rating
            let _ = rating;
        }
        true
    }

    /// Handle keyboard input
    pub fn handle_key(&mut self, key: KeyEvent, browser: &mut MediaBrowser) -> bool {
        match key {
            KeyEvent::Enter => {
                if let Some(id) = self.state.browser_state.selected_clips.first() {
                    browser.set_preview_clip(Some(*id));
                    return true;
                }
            }
            KeyEvent::KeyI => {
                if let Some(id) = self.state.browser_state.selected_clips.first() {
                    if let Some(media) = browser.get_media(*id).await {
                        browser.set_in_point(0); // Would use playhead
                        return true;
                    }
                }
            }
            KeyEvent::KeyO => {
                if let Some(id) = self.state.browser_state.selected_clips.first() {
                    if let Some(media) = browser.get_media(*id).await {
                        browser.set_out_point(media.duration);
                        return true;
                    }
                }
            }
            KeyEvent::KeyX => {
                browser.clear_range();
                return true;
            }
            KeyEvent::ArrowUp => {
                browser.select_prev().await;
                self.virtual_list.ensure_visible(browser.state().selected_clips.first().copied());
                return true;
            }
            KeyEvent::ArrowDown => {
                browser.select_next().await;
                self.virtual_list.ensure_visible(browser.state().selected_clips.first().copied());
                return true;
            }
            KeyEvent::ArrowLeft => {
                // Scrub backward in filmstrip
                self.filmstrip_scrubber.scrub(-1);
                return true;
            }
            KeyEvent::ArrowRight => {
                // Scrub forward in filmstrip
                self.filmstrip_scrubber.scrub(1);
                return true;
            }
            KeyEvent::Delete => {
                // Delete selected media from project (not file)
                return true;
            }
            _ => {}
        }
        false
    }

    /// Handle mouse events
    pub fn handle_mouse(&mut self, event: MouseEvent, browser: &mut MediaBrowser) {
        match event {
            MouseEvent::Click { x, y, button, modifiers } => {
                if let Some(item) = self.virtual_list.item_at(y) {
                    let media_id = item.media_id;
                    if modifiers.shift {
                        browser.select_clip(media_id, true);
                    } else if modifiers.ctrl || modifiers.cmd {
                        browser.select_clip(media_id, true);
                    } else {
                        browser.select_clip(media_id, false);
                    }
                }
            }
            MouseEvent::DoubleClick { x, y, .. } => {
                if let Some(item) = self.virtual_list.item_at(y) {
                    browser.set_preview_clip(Some(item.media_id));
                }
            }
            MouseEvent::DragStart { x, y, button } => {
                if !self.state.browser_state.selected_clips.is_empty() {
                    self.state.drag_state = Some(DragState {
                        source: DragSource::MediaBrowser,
                        media_ids: self.state.browser_state.selected_clips.clone(),
                        start_position: (x, y),
                        current_position: (x, y),
                        valid_drop_target: false,
                    });
                }
            }
            MouseEvent::DragMove { x, y } => {
                if let Some(drag) = &mut self.state.drag_state {
                    drag.current_position = (x, y);
                    // Check if over valid drop target (timeline)
                }
            }
            MouseEvent::DragEnd { x, y } => {
                if let Some(drag) = self.state.drag_state.take() {
                    // Emit drop event to timeline
                }
            }
            MouseEvent::Hover { x, y } => {
                if let Some(item) = self.virtual_list.item_at(y) {
                    // Update hover thumbnail for filmstrip scrubbing
                    if self.state.browser_state.view_mode == ViewMode::Filmstrip {
                        self.filmstrip_scrubber.set_hover(item.media_id, x);
                    }
                }
            }
            MouseEvent::HoverEnd => {
                self.filmstrip_scrubber.clear_hover();
            }
            MouseEvent::RightClick { x, y } => {
                if let Some(item) = self.virtual_list.item_at(y) {
                    self.show_context_menu(x, y, Some(item.media_id));
                } else {
                    self.show_context_menu(x, y, None);
                }
            }
            MouseEvent::Wheel { delta_y } => {
                self.virtual_list.scroll(delta_y);
            }
            _ => {}
        }
    }

    fn show_context_menu(&mut self, x: f32, y: f32, media_id: Option<Uuid>) {
        let mut items = vec![
            ContextMenuItem { label: "Insert (W)".to_string(), action: ContextMenuAction::Insert, enabled: media_id.is_some(), shortcut: Some("W".to_string()) },
            ContextMenuItem { label: "Overwrite (E)".to_string(), action: ContextMenuAction::Overwrite, enabled: media_id.is_some(), shortcut: Some("E".to_string()) },
            ContextMenuItem { label: "Connect (Q)".to_string(), action: ContextMenuAction::Connect, enabled: media_id.is_some(), shortcut: Some("Q".to_string()) },
            ContextMenuItem { label: "Replace (D)".to_string(), action: ContextMenuAction::Replace, enabled: media_id.is_some(), shortcut: Some("D".to_string()) },
            ContextMenuItem { label: "Append (Shift+Q)".to_string(), action: ContextMenuAction::Append, enabled: media_id.is_some(), shortcut: Some("Shift+Q".to_string()) },
            ContextMenuItem { label: "---".to_string(), action: ContextMenuAction::Properties, enabled: false, shortcut: None },
            ContextMenuItem { label: "Reveal in Finder".to_string(), action: ContextMenuAction::RevealInFinder, enabled: media_id.is_some(), shortcut: None },
            ContextMenuItem { label: "Rename".to_string(), action: ContextMenuAction::Rename, enabled: media_id.is_some(), shortcut: None },
            ContextMenuItem { label: "Generate Proxy".to_string(), action: ContextMenuAction::GenerateProxy, enabled: media_id.is_some(), shortcut: None },
            ContextMenuItem { label: "Analyze Audio".to_string(), action: ContextMenuAction::AnalyzeAudio, enabled: media_id.is_some(), shortcut: None },
        ];

        if media_id.is_some() {
            items.push(ContextMenuItem { label: "Delete from Project".to_string(), action: ContextMenuAction::Delete, enabled: true, shortcut: Some("Delete".to_string()) });
        }

        self.state.context_menu = Some(ContextMenuState { position: (x, y), media_id, items });
    }

    /// Render commands for the panel
    pub fn render(&self, viewport: Rect) -> Vec<PanelRenderCommand> {
        let mut commands = Vec::new();

        // Sidebar
        commands.push(PanelRenderCommand::Rect {
            rect: Rect::new(viewport.x, viewport.y, self.state.sidebar_width, viewport.height),
            color: [0.15, 0.15, 0.18, 1.0],
        });

        // Categories
        let mut cat_y = viewport.y;
        for (i, cat) in self.state.categories.iter().enumerate() {
            let is_selected = self.state.selected_category == Some(i);
            commands.push(PanelRenderCommand::CategoryItem {
                rect: Rect::new(viewport.x, cat_y, self.state.sidebar_width, 32.0),
                name: cat.name.clone(),
                icon: cat.icon.clone(),
                count: cat.count,
                selected: is_selected,
                hover: false,
            });
            cat_y += 32.0;
        }

        // Divider
        commands.push(PanelRenderCommand::Rect {
            rect: Rect::new(viewport.x + self.state.sidebar_width, viewport.y, 1.0, viewport.height),
            color: [0.25, 0.25, 0.3, 1.0],
        });

        // Toolbar
        let toolbar_y = viewport.y;
        let content_y = toolbar_y + 40.0;
        let content_height = viewport.height - 40.0;

        commands.push(PanelRenderCommand::Toolbar {
            rect: Rect::new(viewport.x + self.state.sidebar_width, toolbar_y, viewport.width - self.state.sidebar_width, 40.0),
            view_mode: self.state.browser_state.view_mode,
            sort_by: self.state.browser_state.sort_by,
            search_query: self.state.search_query.clone(),
            thumbnail_size: self.state.thumbnail_size,
        });

        // Content area
        let content_rect = Rect::new(
            viewport.x + self.state.sidebar_width,
            content_y,
            viewport.width - self.state.sidebar_width,
            content_height,
        );

        match self.state.browser_state.view_mode {
            ViewMode::Filmstrip => {
                commands.extend(self.render_filmstrip(content_rect));
            }
            ViewMode::List => {
                commands.extend(self.render_list(content_rect));
            }
            ViewMode::Grid => {
                commands.extend(self.render_grid(content_rect));
            }
        }

        // Context menu
        if let Some(menu) = &self.state.context_menu {
            commands.push(PanelRenderCommand::ContextMenu {
                rect: Rect::new(menu.position.0, menu.position.1, 200.0, menu.items.len() as f32 * 28.0),
                items: menu.items.clone(),
            });
        }

        // Drag preview
        if let Some(drag) = &self.state.drag_state {
            commands.push(PanelRenderCommand::DragPreview {
                rect: Rect::new(drag.current_position.0 - 80.0, drag.current_position.1 - 30.0, 160.0, 60.0),
                media_count: drag.media_ids.len(),
                valid: drag.valid_drop_target,
            });
        }

        commands
    }

    fn render_filmstrip(&self, rect: Rect) -> Vec<PanelRenderCommand> {
        let mut commands = Vec::new();
        let thumbnail_w = self.state.thumbnail_size.px();
        let thumbnail_h = thumbnail_w * 9.0 / 16.0;
        let spacing = 8.0;
        let row_height = thumbnail_h + 32.0; // + label

        let selected = &self.state.browser_state.selected_clips;
        let hover = &self.filmstrip_scrubber.hover_thumbnail;

        for (i, media_id) in self.virtual_list.visible_items().iter().enumerate() {
            // Would get media and thumbnails from cache
            let x = rect.x + (i as f32 % 4.0) * (thumbnail_w + spacing);
            let y = rect.y + (i as f32 / 4.0) as f32 * row_height;

            commands.push(PanelRenderCommand::FilmstripItem {
                rect: Rect::new(x, y, thumbnail_w, thumbnail_h),
                label_rect: Rect::new(x, y + thumbnail_h, thumbnail_w, 28.0),
                media_id: *media_id,
                name: "Clip Name".to_string(), // Would get from media
                duration: "00:00:10:00".to_string(),
                selected: selected.contains(media_id),
                hover: hover.as_ref().map(|h| h.media_id) == Some(*media_id),
                in_point: None, // Would get from browser state
                out_point: None,
                filmstrip_frames: vec![], // Would get from thumbnail cache
            });
        }

        commands
    }

    fn render_list(&self, rect: Rect) -> Vec<PanelRenderCommand> {
        let mut commands = Vec::new();
        let row_height = 32.0;

        for (i, media_id) in self.virtual_list.visible_items().iter().enumerate() {
            let y = rect.y + i as f32 * row_height;
            commands.push(PanelRenderCommand::ListItem {
                rect: Rect::new(rect.x, y, rect.width, row_height),
                media_id: *media_id,
                name: "Clip Name".to_string(),
                duration: "00:00:10:00".to_string(),
                media_type: MediaType::Video,
                selected: self.state.browser_state.selected_clips.contains(media_id),
            });
        }

        commands
    }

    fn render_grid(&self, rect: Rect) -> Vec<PanelRenderCommand> {
        let mut commands = Vec::new();
        let thumb_size = self.state.thumbnail_size.px();
        let spacing = 8.0;
        let cols = ((rect.width + spacing) / (thumb_size + spacing)).floor() as usize;

        for (i, media_id) in self.virtual_list.visible_items().iter().enumerate() {
            let col = i % cols;
            let row = i / cols;
            let x = rect.x + col as f32 * (thumb_size + spacing);
            let y = rect.y + row as f32 * (thumb_size + spacing);

            commands.push(PanelRenderCommand::GridItem {
                rect: Rect::new(x, y, thumb_size, thumb_size),
                label_rect: Rect::new(x, y + thumb_size, thumb_size, 24.0),
                media_id: *media_id,
                name: "Clip Name".to_string(),
                selected: self.state.browser_state.selected_clips.contains(media_id),
            });
        }

        commands
    }
}

/// Virtual list for efficient rendering of large media lists
pub struct VirtualList {
    items: Vec<Uuid>,
    visible_range: (usize, usize),
    item_height: f32,
    scroll_offset: f32,
}

impl VirtualList {
    pub fn new() -> Self {
        Self { items: Vec::new(), visible_range: (0, 0), item_height: 32.0, scroll_offset: 0.0 }
    }

    pub fn set_items(&mut self, items: Vec<MediaRef>) {
        self.items = items.into_iter().map(|m| m.id).collect();
    }

    pub fn visible_items(&self) -> &[Uuid] {
        &self.items[self.visible_range.0..self.visible_range.1.min(self.items.len())]
    }

    pub fn item_at(&self, y: f32) -> Option<VirtualListItem> {
        let idx = ((y - self.scroll_offset) / self.item_height).floor() as usize;
        if idx < self.items.len() {
            Some(VirtualListItem { media_id: self.items[idx], index: idx })
        } else {
            None
        }
    }

    pub fn ensure_visible(&mut self, media_id: Option<Uuid>) {
        if let Some(id) = media_id {
            if let Some(idx) = self.items.iter().position(|&x| x == id) {
                // Adjust scroll to make visible
            }
        }
    }

    pub fn scroll(&mut self, delta: f32) {
        self.scroll_offset = (self.scroll_offset + delta).max(0.0);
    }
}

#[derive(Debug, Clone)]
pub struct VirtualListItem {
    pub media_id: Uuid,
    pub index: usize,
}

/// Filmstrip scrubber for hover preview
pub struct FilmstripScrubber {
    hover_thumbnail: Option<HoverThumbnail>,
    scrub_position: f32,
}

impl FilmstripScrubber {
    pub fn new() -> Self {
        Self { hover_thumbnail: None, scrub_position: 0.0 }
    }

    pub fn set_hover(&mut self, media_id: Uuid, x: f32) {
        // Calculate frame based on x position within thumbnail
        self.scrub_position = (x / 160.0).clamp(0.0, 1.0);
        // Would load thumbnail at scrubbed frame
    }

    pub fn clear_hover(&mut self) {
        self.hover_thumbnail = None;
    }

    pub fn scrub(&mut self, delta: i32) {
        // Move to next/prev frame in filmstrip
    }
}

/// Panel render commands
#[derive(Debug, Clone)]
pub enum PanelRenderCommand {
    Rect { rect: Rect, color: [f32; 4] },
    Text { rect: Rect, text: String, color: [f32; 4], font_size: f32, align: TextAlign },
    Image { rect: Rect, texture_id: u64, color: [f32; 4] },
    CategoryItem { rect: Rect, name: String, icon: String, count: usize, selected: bool, hover: bool },
    Toolbar { rect: Rect, view_mode: ViewMode, sort_by: SortBy, search_query: String, thumbnail_size: ThumbnailSize },
    FilmstripItem { rect: Rect, label_rect: Rect, media_id: Uuid, name: String, duration: String, selected: bool, hover: bool, in_point: Option<FrameCount>, out_point: Option<FrameCount>, filmstrip_frames: Vec<FilmstripFrame> },
    ListItem { rect: Rect, media_id: Uuid, name: String, duration: String, media_type: MediaType, selected: bool },
    GridItem { rect: Rect, label_rect: Rect, media_id: Uuid, name: String, selected: bool },
    ContextMenu { rect: Rect, items: Vec<ContextMenuItem> },
    DragPreview { rect: Rect, media_count: usize, valid: bool },
    Line { from: (f32, f32), to: (f32, f32), color: [f32; 4], width: f32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

/// Keyboard event
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyEvent {
    Enter,
    Escape,
    Tab,
    Backspace,
    Delete,
    KeyI,
    KeyO,
    KeyX,
    KeyA,
    KeyQ,
    KeyW,
    KeyE,
    KeyD,
    KeyZ,
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    Space,
    // Modifiers
    Shift,
    Ctrl,
    Cmd,
    Option,
}

/// Mouse event
#[derive(Debug, Clone)]
pub enum MouseEvent {
    Click { x: f32, y: f32, button: MouseButton, modifiers: Modifiers },
    DoubleClick { x: f32, y: f32, button: MouseButton, modifiers: Modifiers },
    DragStart { x: f32, y: f32, button: MouseButton },
    DragMove { x: f32, y: f32 },
    DragEnd { x: f32, y: f32 },
    Hover { x: f32, y: f32 },
    HoverEnd,
    RightClick { x: f32, y: f32 },
    Wheel { delta_x: f32, delta_y: f32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Modifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub cmd: bool,
    pub option: bool,
}