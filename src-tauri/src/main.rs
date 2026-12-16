//! Tauri application entry point

use std::sync::{Arc, Mutex};
use tauri::{Manager, State};
use video_editor::{
    Project, ProjectSettings, EditingEngine, MediaEngine, save_project, load_project,
    PlaybackEngine, MediaBrowser,
    Uuid, FrameCount, Edge, Direction, Role, ConnectionType,
    ViewMode, SortBy, MediaFilter,
};

struct AppState {
    project: Mutex<Option<Project>>,
    editing_engine: Mutex<EditingEngine>,
    playback_engine: Mutex<PlaybackEngine>,
    media_browser: Mutex<MediaBrowser>,
    media_engine: MediaEngine,
}

#[tauri::command]
async fn new_project(name: String, state: State<'_, AppState>) -> Result<String, String> {
    let settings = ProjectSettings::default();
    let project = Project::new(name, settings);
    let project_json = serde_json::to_string(&project).map_err(|e| e.to_string())?;

    *state.project.lock().unwrap() = Some(project);
    *state.editing_engine.lock().unwrap() = EditingEngine::new();
    *state.playback_engine.lock().unwrap() = PlaybackEngine::new(&ProjectSettings::default());
    // MediaBrowser will be initialized when project is loaded

    Ok(project_json)
}

#[tauri::command]
async fn open_project(path: String, state: State<'_, AppState>) -> Result<String, String> {
    let project = load_project(&path).map_err(|e| e.to_string())?;
    let project_json = serde_json::to_string(&project).map_err(|e| e.to_string())?;

    let media_pool = Arc::new(tokio::sync::RwLock::new(
        project.media.iter().map(|m| (m.id, m.clone())).collect()
    ));
    let media_engine = Arc::new(tokio::sync::RwLock::new(MediaEngine::new()));

    *state.project.lock().unwrap() = Some(project.clone());
    *state.editing_engine.lock().unwrap() = EditingEngine::new();
    *state.playback_engine.lock().unwrap() = PlaybackEngine::new(&project.settings);
    *state.media_browser.lock().unwrap() = MediaBrowser::new(media_engine, media_pool);

    Ok(project_json)
}

#[tauri::command]
async fn save_project_cmd(path: String, state: State<'_, AppState>) -> Result<(), String> {
    let project = state.project.lock().unwrap().as_ref().ok_or("No project open")?.clone();
    save_project(&project, &path).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn get_project(state: State<'_, AppState>) -> Result<String, String> {
    let project = state.project.lock().unwrap().as_ref().ok_or("No project open")?.clone();
    serde_json::to_string(&project).map_err(|e| e.to_string())
}

// ===== Editing Commands =====

#[tauri::command]
async fn ripple_insert(
    timeline_id: String,
    media_ref: String,
    name: String,
    at: u64,
    duration: u64,
    media_in: u64,
    media_out: u64,
    role: String,
    state: State<'_, AppState>
) -> Result<(), String> {
    let mut project = state.project.lock().unwrap().as_mut().ok_or("No project open")?.clone();
    let mut engine = state.editing_engine.lock().unwrap();

    let timeline_id = Uuid::parse_str(&timeline_id).map_err(|e| e.to_string())?;
    let media_ref = Uuid::parse_str(&media_ref).map_err(|e| e.to_string())?;
    let role = Role(role);

    engine.ripple_insert(&mut project, timeline_id, media_ref, name, at, duration, media_in, media_out, role)
        .map_err(|e| e.to_string())?;

    *state.project.lock().unwrap() = Some(project);
    Ok(())
}

#[tauri::command]
async fn ripple_delete(timeline_id: String, clip_id: String, state: State<'_, AppState>) -> Result<(), String> {
    let mut project = state.project.lock().unwrap().as_mut().ok_or("No project open")?.clone();
    let mut engine = state.editing_engine.lock().unwrap();

    let timeline_id = Uuid::parse_str(&timeline_id).map_err(|e| e.to_string())?;
    let clip_id = Uuid::parse_str(&clip_id).map_err(|e| e.to_string())?;

    engine.ripple_delete(&mut project, timeline_id, clip_id)
        .map_err(|e| e.to_string())?;

    *state.project.lock().unwrap() = Some(project);
    Ok(())
}

#[tauri::command]
async fn ripple_trim(
    timeline_id: String,
    clip_id: String,
    new_duration: u64,
    edge: String,
    state: State<'_, AppState>
) -> Result<(), String> {
    let mut project = state.project.lock().unwrap().as_mut().ok_or("No project open")?.clone();
    let mut engine = state.editing_engine.lock().unwrap();

    let timeline_id = Uuid::parse_str(&timeline_id).map_err(|e| e.to_string())?;
    let clip_id = Uuid::parse_str(&clip_id).map_err(|e| e.to_string())?;
    let edge = match edge.as_str() {
        "start" => Edge::Start,
        "end" => Edge::End,
        _ => return Err("Invalid edge".to_string()),
    };

    engine.ripple_trim(&mut project, timeline_id, clip_id, new_duration, edge)
        .map_err(|e| e.to_string())?;

    *state.project.lock().unwrap() = Some(project);
    Ok(())
}

#[tauri::command]
async fn overwrite_edit(
    timeline_id: String,
    media_ref: String,
    name: String,
    at: u64,
    duration: u64,
    media_in: u64,
    media_out: u64,
    role: String,
    state: State<'_, AppState>
) -> Result<(), String> {
    let mut project = state.project.lock().unwrap().as_mut().ok_or("No project open")?.clone();
    let mut engine = state.editing_engine.lock().unwrap();

    let timeline_id = Uuid::parse_str(&timeline_id).map_err(|e| e.to_string())?;
    let media_ref = Uuid::parse_str(&media_ref).map_err(|e| e.to_string())?;
    let role = Role(role);

    engine.overwrite_edit(&mut project, timeline_id, media_ref, name, at, duration, media_in, media_out, role)
        .map_err(|e| e.to_string())?;

    *state.project.lock().unwrap() = Some(project);
    Ok(())
}

#[tauri::command]
async fn roll_edit(timeline_id: String, edit_point_idx: usize, delta: i64, state: State<'_, AppState>) -> Result<(), String> {
    let mut project = state.project.lock().unwrap().as_mut().ok_or("No project open")?.clone();
    let mut engine = state.editing_engine.lock().unwrap();

    let timeline_id = Uuid::parse_str(&timeline_id).map_err(|e| e.to_string())?;

    engine.roll_edit(&mut project, timeline_id, edit_point_idx, delta)
        .map_err(|e| e.to_string())?;

    *state.project.lock().unwrap() = Some(project);
    Ok(())
}

#[tauri::command]
async fn slip_edit(timeline_id: String, clip_id: String, delta: i64, state: State<'_, AppState>) -> Result<(), String> {
    let mut project = state.project.lock().unwrap().as_mut().ok_or("No project open")?.clone();
    let mut engine = state.editing_engine.lock().unwrap();

    let timeline_id = Uuid::parse_str(&timeline_id).map_err(|e| e.to_string())?;
    let clip_id = Uuid::parse_str(&clip_id).map_err(|e| e.to_string())?;

    engine.slip_edit(&mut project, timeline_id, clip_id, delta)
        .map_err(|e| e.to_string())?;

    *state.project.lock().unwrap() = Some(project);
    Ok(())
}

#[tauri::command]
async fn slide_edit(timeline_id: String, clip_id: String, delta: i64, state: State<'_, AppState>) -> Result<(), String> {
    let mut project = state.project.lock().unwrap().as_mut().ok_or("No project open")?.clone();
    let mut engine = state.editing_engine.lock().unwrap();

    let timeline_id = Uuid::parse_str(&timeline_id).map_err(|e| e.to_string())?;
    let clip_id = Uuid::parse_str(&clip_id).map_err(|e| e.to_string())?;

    engine.slide_edit(&mut project, timeline_id, clip_id, delta)
        .map_err(|e| e.to_string())?;

    *state.project.lock().unwrap() = Some(project);
    Ok(())
}

#[tauri::command]
async fn blade_edit(timeline_id: String, clip_id: String, at_frame: u64, state: State<'_, AppState>) -> Result<(), String> {
    let mut project = state.project.lock().unwrap().as_mut().ok_or("No project open")?.clone();
    let mut engine = state.editing_engine.lock().unwrap();

    let timeline_id = Uuid::parse_str(&timeline_id).map_err(|e| e.to_string())?;
    let clip_id = Uuid::parse_str(&clip_id).map_err(|e| e.to_string())?;

    engine.blade_edit(&mut project, timeline_id, clip_id, at_frame)
        .map_err(|e| e.to_string())?;

    *state.project.lock().unwrap() = Some(project);
    Ok(())
}

#[tauri::command]
async fn connect_clip(
    timeline_id: String,
    media_ref: String,
    name: String,
    anchor: u64,
    offset: u64,
    offset_negative: bool,
    duration: u64,
    media_in: u64,
    media_out: u64,
    role: String,
    lane_index: u32,
    connection_type: String,
    state: State<'_, AppState>
) -> Result<(), String> {
    let mut project = state.project.lock().unwrap().as_mut().ok_or("No project open")?.clone();
    let mut engine = state.editing_engine.lock().unwrap();

    let timeline_id = Uuid::parse_str(&timeline_id).map_err(|e| e.to_string())?;
    let media_ref = Uuid::parse_str(&media_ref).map_err(|e| e.to_string())?;
    let role = Role(role);
    let connection_type = match connection_type.as_str() {
        "video" => ConnectionType::Video,
        "audio" => ConnectionType::Audio,
        "title" => ConnectionType::Title,
        "effect" => ConnectionType::Effect,
        _ => return Err("Invalid connection type".to_string()),
    };

    engine.connect_clip(
        &mut project, timeline_id, media_ref, name, anchor, offset, offset_negative,
        duration, media_in, media_out, role, lane_index, connection_type
    ).map_err(|e| e.to_string())?;

    *state.project.lock().unwrap() = Some(project);
    Ok(())
}

// ===== Playback Commands =====

#[tauri::command]
async fn play_pause(state: State<'_, AppState>) -> Result<(), String> {
    let mut engine = state.playback_engine.lock().unwrap();
    engine.toggle_play_pause();
    Ok(())
}

#[tauri::command]
async fn shuttle_j(state: State<'_, AppState>) -> Result<(), String> {
    let mut engine = state.playback_engine.lock().unwrap();
    engine.handle_j();
    Ok(())
}

#[tauri::command]
async fn shuttle_k_tap(state: State<'_, AppState>) -> Result<(), String> {
    let mut engine = state.playback_engine.lock().unwrap();
    engine.handle_k_tap();
    Ok(())
}

#[tauri::command]
async fn shuttle_k_hold_start(state: State<'_, AppState>) -> Result<(), String> {
    let mut engine = state.playback_engine.lock().unwrap();
    engine.handle_k_hold_start();
    Ok(())
}

#[tauri::command]
async fn shuttle_k_hold_end(state: State<'_, AppState>) -> Result<(), String> {
    let mut engine = state.playback_engine.lock().unwrap();
    engine.handle_k_hold_end();
    Ok(())
}

#[tauri::command]
async fn shuttle_l(state: State<'_, AppState>) -> Result<(), String> {
    let mut engine = state.playback_engine.lock().unwrap();
    engine.handle_l();
    Ok(())
}

#[tauri::command]
async fn step_frame(timeline_id: String, delta: i64, state: State<'_, AppState>) -> Result<(), String> {
    let mut project = state.project.lock().unwrap().as_mut().ok_or("No project open")?.clone();
    let mut engine = state.playback_engine.lock().unwrap();

    let _timeline_id = Uuid::parse_str(&timeline_id).map_err(|e| e.to_string())?;

    // Update engine with current timeline
    if let Some(timeline) = project.timelines.get(&_timeline_id) {
        engine.set_timeline(timeline.duration(), timeline.primary.edit_points());
    }

    engine.step_frame(delta);

    // Update project playhead
    if let Some(timeline) = project.timelines.get_mut(&_timeline_id) {
        timeline.playhead = engine.state().current_frame;
    }

    *state.project.lock().unwrap() = Some(project);
    Ok(())
}

#[tauri::command]
async fn step_frame_large(timeline_id: String, delta: i64, state: State<'_, AppState>) -> Result<(), String> {
    let mut project = state.project.lock().unwrap().as_mut().ok_or("No project open")?.clone();
    let mut engine = state.playback_engine.lock().unwrap();

    let _timeline_id = Uuid::parse_str(&timeline_id).map_err(|e| e.to_string())?;

    if let Some(timeline) = project.timelines.get(&_timeline_id) {
        engine.set_timeline(timeline.duration(), timeline.primary.edit_points());
    }

    engine.step_frame_large(delta);

    if let Some(timeline) = project.timelines.get_mut(&_timeline_id) {
        timeline.playhead = engine.state().current_frame;
    }

    *state.project.lock().unwrap() = Some(project);
    Ok(())
}

#[tauri::command]
async fn step_second(timeline_id: String, delta: i64, state: State<'_, AppState>) -> Result<(), String> {
    let mut project = state.project.lock().unwrap().as_mut().ok_or("No project open")?.clone();
    let mut engine = state.playback_engine.lock().unwrap();

    let _timeline_id = Uuid::parse_str(&timeline_id).map_err(|e| e.to_string())?;

    if let Some(timeline) = project.timelines.get(&_timeline_id) {
        engine.set_timeline(timeline.duration(), timeline.primary.edit_points());
    }

    engine.step_second(delta);

    if let Some(timeline) = project.timelines.get_mut(&_timeline_id) {
        timeline.playhead = engine.state().current_frame;
    }

    *state.project.lock().unwrap() = Some(project);
    Ok(())
}

#[tauri::command]
async fn jump_to_edit_point(timeline_id: String, direction: String, state: State<'_, AppState>) -> Result<(), String> {
    let mut project = state.project.lock().unwrap().as_mut().ok_or("No project open")?.clone();
    let mut engine = state.playback_engine.lock().unwrap();

    let _timeline_id = Uuid::parse_str(&timeline_id).map_err(|e| e.to_string())?;
    let direction = match direction.as_str() {
        "forward" => Direction::Forward,
        "reverse" => Direction::Reverse,
        _ => return Err("Invalid direction".to_string()),
    };

    if let Some(timeline) = project.timelines.get(&_timeline_id) {
        engine.set_timeline(timeline.duration(), timeline.primary.edit_points());
    }

    engine.jump_to_edit_point(direction);

    if let Some(timeline) = project.timelines.get_mut(&_timeline_id) {
        timeline.playhead = engine.state().current_frame;
    }

    *state.project.lock().unwrap() = Some(project);
    Ok(())
}

#[tauri::command]
async fn play_around(timeline_id: String, pre_roll: u64, post_roll: u64, state: State<'_, AppState>) -> Result<(), String> {
    let mut engine = state.playback_engine.lock().unwrap();
    engine.play_around(pre_roll, post_roll);
    Ok(())
}

#[tauri::command]
async fn set_loop(enabled: bool, state: State<'_, AppState>) -> Result<(), String> {
    let mut engine = state.playback_engine.lock().unwrap();
    engine.set_loop(enabled);
    Ok(())
}

#[tauri::command]
async fn get_playback_state(state: State<'_, AppState>) -> Result<String, String> {
    let engine = state.playback_engine.lock().unwrap();
    let state = engine.state();
    serde_json::to_string(state).map_err(|e| e.to_string())
}

#[tauri::command]
async fn update_playback(delta_time: f32, state: State<'_, AppState>) -> Result<u64, String> {
    let mut project = state.project.lock().unwrap().as_mut().ok_or("No project open")?.clone();
    let mut engine = state.playback_engine.lock().unwrap();

    // Find active timeline
    let active_timeline_id = project.active_timeline;
    if let Some(timeline) = project.timelines.get(&active_timeline_id) {
        engine.set_timeline(timeline.duration(), timeline.primary.edit_points());
    }

    let new_frame = engine.update(delta_time);

    // Update project playhead
    if let Some(timeline) = project.timelines.get_mut(&active_timeline_id) {
        timeline.playhead = new_frame;
    }

    *state.project.lock().unwrap() = Some(project);
    Ok(new_frame)
}

// ===== Media Browser Commands =====

#[tauri::command]
async fn set_browser_view_mode(mode: String, state: State<'_, AppState>) -> Result<(), String> {
    let mut browser = state.media_browser.lock().unwrap();
    let view_mode = match mode.as_str() {
        "list" => ViewMode::List,
        "filmstrip" => ViewMode::Filmstrip,
        "grid" => ViewMode::Grid,
        _ => return Err("Invalid view mode".to_string()),
    };
    browser.set_view_mode(view_mode);
    Ok(())
}

#[tauri::command]
async fn set_browser_sort(sort: String, state: State<'_, AppState>) -> Result<(), String> {
    let mut browser = state.media_browser.lock().unwrap();
    let sort_by = match sort.as_str() {
        "name" => SortBy::Name,
        "date" => SortBy::Date,
        "duration" => SortBy::Duration,
        "type" => SortBy::Type,
        _ => return Err("Invalid sort".to_string()),
    };
    browser.set_sort_by(sort_by);
    Ok(())
}

#[tauri::command]
async fn set_browser_filter(filter_json: String, state: State<'_, AppState>) -> Result<(), String> {
    let mut browser = state.media_browser.lock().unwrap();
    let filter: MediaFilter = serde_json::from_str(&filter_json).map_err(|e| e.to_string())?;
    browser.set_filter(filter);
    Ok(())
}

#[tauri::command]
async fn set_browser_filmstrip_interval(interval: u64, state: State<'_, AppState>) -> Result<(), String> {
    let mut browser = state.media_browser.lock().unwrap();
    browser.set_filmstrip_interval(interval);
    Ok(())
}

#[tauri::command]
async fn set_browser_in_point(frame: u64, state: State<'_, AppState>) -> Result<(), String> {
    let mut browser = state.media_browser.lock().unwrap();
    browser.set_in_point(frame);
    Ok(())
}

#[tauri::command]
async fn set_browser_out_point(frame: u64, state: State<'_, AppState>) -> Result<(), String> {
    let mut browser = state.media_browser.lock().unwrap();
    browser.set_out_point(frame);
    Ok(())
}

#[tauri::command]
async fn clear_browser_range(state: State<'_, AppState>) -> Result<(), String> {
    let mut browser = state.media_browser.lock().unwrap();
    browser.clear_range();
    Ok(())
}

#[tauri::command]
async fn select_browser_clip(media_id: String, toggle: bool, state: State<'_, AppState>) -> Result<(), String> {
    let mut browser = state.media_browser.lock().unwrap();
    let media_id = Uuid::parse_str(&media_id).map_err(|e| e.to_string())?;
    browser.select_clip(media_id, toggle);
    Ok(())
}

#[tauri::command]
async fn clear_browser_selection(state: State<'_, AppState>) -> Result<(), String> {
    let mut browser = state.media_browser.lock().unwrap();
    browser.clear_selection();
    Ok(())
}

#[tauri::command]
async fn get_browser_selection_range(state: State<'_, AppState>) -> Result<String, String> {
    let browser = state.media_browser.lock().unwrap();
    let range = browser.selection_range();
    serde_json::to_string(&range).map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_filmstrip_thumbnails(media_id: String, count: Option<usize>, state: State<'_, AppState>) -> Result<String, String> {
    let browser = state.media_browser.lock().unwrap();
    let media_id = Uuid::parse_str(&media_id).map_err(|e| e.to_string())?;
    let thumbnails = browser.generate_filmstrip_count(media_id, count.unwrap_or(20)).await.map_err(|e| e.to_string())?;
    serde_json::to_string(&thumbnails).map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_filtered_media(state: State<'_, AppState>) -> Result<String, String> {
    let browser = state.media_browser.lock().unwrap();
    let media = browser.filtered_media().await;
    serde_json::to_string(&media).map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_selected_media(state: State<'_, AppState>) -> Result<String, String> {
    let browser = state.media_browser.lock().unwrap();
    let media = browser.selected_media().await;
    serde_json::to_string(&media).map_err(|e| e.to_string())
}

#[tauri::command]
async fn select_next_browser_clip(state: State<'_, AppState>) -> Result<(), String> {
    let mut browser = state.media_browser.lock().unwrap();
    browser.select_next().await;
    Ok(())
}

#[tauri::command]
async fn select_prev_browser_clip(state: State<'_, AppState>) -> Result<(), String> {
    let mut browser = state.media_browser.lock().unwrap();
    browser.select_prev().await;
    Ok(())
}

// ===== Three-Point Edit Commands =====

#[tauri::command]
async fn edit_connect(
    timeline_id: String,
    media_ref: String,
    browser_in: u64,
    browser_out: u64,
    name: String,
    role: String,
    lane_index: u32,
    connection_type: String,
    state: State<'_, AppState>
) -> Result<(), String> {
    let mut project = state.project.lock().unwrap().as_mut().ok_or("No project open")?.clone();
    let mut engine = state.editing_engine.lock().unwrap();

    let timeline_id = Uuid::parse_str(&timeline_id).map_err(|e| e.to_string())?;
    let media_ref = Uuid::parse_str(&media_ref).map_err(|e| e.to_string())?;
    let role = Role(role);
    let connection_type = match connection_type.as_str() {
        "video" => ConnectionType::Video,
        "audio" => ConnectionType::Audio,
        "title" => ConnectionType::Title,
        "effect" => ConnectionType::Effect,
        _ => return Err("Invalid connection type".to_string()),
    };

    let cmd = video_editor::commands::three_point::EditConnectCommand::new(
        media_ref, browser_in, browser_out, timeline_id, name, role, lane_index, connection_type
    );
    engine.execute(Box::new(cmd), &mut project).map_err(|e| e.to_string())?;

    *state.project.lock().unwrap() = Some(project);
    Ok(())
}

#[tauri::command]
async fn edit_insert(
    timeline_id: String,
    media_ref: String,
    browser_in: u64,
    browser_out: u64,
    name: String,
    role: String,
    state: State<'_, AppState>
) -> Result<(), String> {
    let mut project = state.project.lock().unwrap().as_mut().ok_or("No project open")?.clone();
    let mut engine = state.editing_engine.lock().unwrap();

    let timeline_id = Uuid::parse_str(&timeline_id).map_err(|e| e.to_string())?;
    let media_ref = Uuid::parse_str(&media_ref).map_err(|e| e.to_string())?;
    let role = Role(role);

    let cmd = video_editor::commands::three_point::EditInsertCommand::new(
        media_ref, browser_in, browser_out, timeline_id, name, role
    );
    engine.execute(Box::new(cmd), &mut project).map_err(|e| e.to_string())?;

    *state.project.lock().unwrap() = Some(project);
    Ok(())
}

#[tauri::command]
async fn edit_overwrite(
    timeline_id: String,
    media_ref: String,
    browser_in: u64,
    browser_out: u64,
    name: String,
    role: String,
    state: State<'_, AppState>
) -> Result<(), String> {
    let mut project = state.project.lock().unwrap().as_mut().ok_or("No project open")?.clone();
    let mut engine = state.editing_engine.lock().unwrap();

    let timeline_id = Uuid::parse_str(&timeline_id).map_err(|e| e.to_string())?;
    let media_ref = Uuid::parse_str(&media_ref).map_err(|e| e.to_string())?;
    let role = Role(role);

    let cmd = video_editor::commands::three_point::EditOverwriteCommand::new(
        media_ref, browser_in, browser_out, timeline_id, name, role
    );
    engine.execute(Box::new(cmd), &mut project).map_err(|e| e.to_string())?;

    *state.project.lock().unwrap() = Some(project);
    Ok(())
}

#[tauri::command]
async fn edit_replace(
    timeline_id: String,
    target_clip_id: String,
    media_ref: String,
    browser_in: u64,
    browser_out: u64,
    state: State<'_, AppState>
) -> Result<(), String> {
    let mut project = state.project.lock().unwrap().as_mut().ok_or("No project open")?.clone();
    let mut engine = state.editing_engine.lock().unwrap();

    let timeline_id = Uuid::parse_str(&timeline_id).map_err(|e| e.to_string())?;
    let target_clip_id = Uuid::parse_str(&target_clip_id).map_err(|e| e.to_string())?;
    let media_ref = Uuid::parse_str(&media_ref).map_err(|e| e.to_string())?;

    let cmd = video_editor::commands::three_point::EditReplaceCommand::new(
        target_clip_id, media_ref, browser_in, browser_out, timeline_id
    );
    engine.execute(Box::new(cmd), &mut project).map_err(|e| e.to_string())?;

    *state.project.lock().unwrap() = Some(project);
    Ok(())
}

#[tauri::command]
async fn edit_append(
    timeline_id: String,
    media_ref: String,
    browser_in: u64,
    browser_out: u64,
    name: String,
    role: String,
    lane_index: u32,
    connection_type: String,
    state: State<'_, AppState>
) -> Result<(), String> {
    let mut project = state.project.lock().unwrap().as_mut().ok_or("No project open")?.clone();
    let mut engine = state.editing_engine.lock().unwrap();

    let timeline_id = Uuid::parse_str(&timeline_id).map_err(|e| e.to_string())?;
    let media_ref = Uuid::parse_str(&media_ref).map_err(|e| e.to_string())?;
    let role = Role(role);
    let connection_type = match connection_type.as_str() {
        "video" => ConnectionType::Video,
        "audio" => ConnectionType::Audio,
        "title" => ConnectionType::Title,
        "effect" => ConnectionType::Effect,
        _ => return Err("Invalid connection type".to_string()),
    };

    let cmd = video_editor::commands::three_point::EditAppendCommand::new(
        media_ref, browser_in, browser_out, timeline_id, name, role, lane_index, connection_type
    );
    engine.execute(Box::new(cmd), &mut project).map_err(|e| e.to_string())?;

    *state.project.lock().unwrap() = Some(project);
    Ok(())
}

#[tauri::command]
async fn edit_backtime(
    timeline_id: String,
    media_ref: String,
    browser_in: u64,
    browser_out: u64,
    name: String,
    role: String,
    state: State<'_, AppState>
) -> Result<(), String> {
    let mut project = state.project.lock().unwrap().as_mut().ok_or("No project open")?.clone();
    let mut engine = state.editing_engine.lock().unwrap();

    let timeline_id = Uuid::parse_str(&timeline_id).map_err(|e| e.to_string())?;
    let media_ref = Uuid::parse_str(&media_ref).map_err(|e| e.to_string())?;
    let role = Role(role);

    let cmd = video_editor::commands::three_point::EditBacktimeCommand::new(
        media_ref, browser_in, browser_out, timeline_id, name, role
    );
    engine.execute(Box::new(cmd), &mut project).map_err(|e| e.to_string())?;

    *state.project.lock().unwrap() = Some(project);
    Ok(())
}

// ===== Selection Commands =====

#[tauri::command]
async fn set_selection(timeline_id: String, clip_ids: Vec<String>, state: State<'_, AppState>) -> Result<(), String> {
    let mut project = state.project.lock().unwrap().as_mut().ok_or("No project open")?.clone();
    let mut engine = state.editing_engine.lock().unwrap();

    let timeline_id = Uuid::parse_str(&timeline_id).map_err(|e| e.to_string())?;
    let clip_ids: Result<Vec<Uuid>, _> = clip_ids.iter().map(|s| Uuid::parse_str(s)).collect();
    let clip_ids = clip_ids.map_err(|e| e.to_string())?;

    engine.set_selection(&mut project, timeline_id, clip_ids)
        .map_err(|e| e.to_string())?;

    *state.project.lock().unwrap() = Some(project);
    Ok(())
}

#[tauri::command]
async fn toggle_selection(timeline_id: String, clip_id: String, state: State<'_, AppState>) -> Result<(), String> {
    let mut project = state.project.lock().unwrap().as_mut().ok_or("No project open")?.clone();
    let mut engine = state.editing_engine.lock().unwrap();

    let timeline_id = Uuid::parse_str(&timeline_id).map_err(|e| e.to_string())?;
    let clip_id = Uuid::parse_str(&clip_id).map_err(|e| e.to_string())?;

    engine.toggle_selection(&mut project, timeline_id, clip_id)
        .map_err(|e| e.to_string())?;

    *state.project.lock().unwrap() = Some(project);
    Ok(())
}

#[tauri::command]
async fn clear_selection(timeline_id: String, state: State<'_, AppState>) -> Result<(), String> {
    let mut project = state.project.lock().unwrap().as_mut().ok_or("No project open")?.clone();
    let mut engine = state.editing_engine.lock().unwrap();

    let timeline_id = Uuid::parse_str(&timeline_id).map_err(|e| e.to_string())?;

    engine.clear_selection(&mut project, timeline_id)
        .map_err(|e| e.to_string())?;

    *state.project.lock().unwrap() = Some(project);
    Ok(())
}

// ===== Undo/Redo =====

#[tauri::command]
async fn undo(state: State<'_, AppState>) -> Result<(), String> {
    let mut project = state.project.lock().unwrap().as_mut().ok_or("No project open")?.clone();
    let mut engine = state.editing_engine.lock().unwrap();

    engine.undo(&mut project).map_err(|e| e.to_string())?;

    *state.project.lock().unwrap() = Some(project);
    Ok(())
}

#[tauri::command]
async fn redo(state: State<'_, AppState>) -> Result<(), String> {
    let mut project = state.project.lock().unwrap().as_mut().ok_or("No project open")?.clone();
    let mut engine = state.editing_engine.lock().unwrap();

    engine.redo(&mut project).map_err(|e| e.to_string())?;

    *state.project.lock().unwrap() = Some(project);
    Ok(())
}

#[tauri::command]
async fn can_undo(state: State<'_, AppState>) -> Result<bool, String> {
    let engine = state.editing_engine.lock().unwrap();
    Ok(engine.can_undo())
}

#[tauri::command]
async fn can_redo(state: State<'_, AppState>) -> Result<bool, String> {
    let engine = state.editing_engine.lock().unwrap();
    Ok(engine.can_redo())
}

// ===== Media Import =====

#[tauri::command]
async fn import_media(path: String, state: State<'_, AppState>) -> Result<String, String> {
    let media_engine = &state.media_engine;
    let media_ref = media_engine.probe_media(&path).await.map_err(|e| e.to_string())?;
    let media_id = media_engine.add_media(media_ref.clone()).await;

    let mut project = state.project.lock().unwrap().as_mut().ok_or("No project open")?.clone();
    project.media.push(media_ref.clone());
    project.modified = chrono::Utc::now();

    *state.project.lock().unwrap() = Some(project);

    serde_json::to_string(&media_ref).map_err(|e| e.to_string())
}

#[tauri::command]
async fn generate_thumbnail(media_id: String, frame: u64, width: u32, state: State<'_, AppState>) -> Result<String, String> {
    let media_engine = &state.media_engine;
    let media_id = Uuid::parse_str(&media_id).map_err(|e| e.to_string())?;

    let thumbnail = media_engine.generate_thumbnail(media_id, frame, width).await.map_err(|e| e.to_string())?;
    let base64 = base64::encode(&thumbnail);
    Ok(format!("data:image/png;base64,{}", base64))
}

#[tauri::command]
async fn generate_waveform(media_id: String, samples: usize, state: State<'_, AppState>) -> Result<Vec<f32>, String> {
    let media_engine = &state.media_engine;
    let media_id = Uuid::parse_str(&media_id).map_err(|e| e.to_string())?;

    media_engine.generate_waveform(media_id, samples).await.map_err(|e| e.to_string())
}

fn main() {
    tracing_subscriber::fmt::init();

    let app_state = AppState {
        project: Mutex::new(None),
        editing_engine: Mutex::new(EditingEngine::new()),
        playback_engine: Mutex::new(PlaybackEngine::new(&ProjectSettings::default())),
        media_browser: Mutex::new(MediaBrowser::new(
            Arc::new(tokio::sync::RwLock::new(MediaEngine::new())),
            Arc::new(tokio::sync::RwLock::new(std::collections::HashMap::new())),
        )),
        media_engine: MediaEngine::new(),
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(app_state)
        .invoke_handler(tauri::generate_handler![
            // Project
            new_project,
            open_project,
            save_project_cmd,
            get_project,
            // Editing
            ripple_insert,
            ripple_delete,
            ripple_trim,
            overwrite_edit,
            roll_edit,
            slip_edit,
            slide_edit,
            blade_edit,
            connect_clip,
            // Playback
            play_pause,
            shuttle_j,
            shuttle_k_tap,
            shuttle_k_hold_start,
            shuttle_k_hold_end,
            shuttle_l,
            step_frame,
            step_frame_large,
            step_second,
            jump_to_edit_point,
            play_around,
            set_loop,
            get_playback_state,
            update_playback,
            // Media Browser
            set_browser_view_mode,
            set_browser_sort,
            set_browser_filter,
            set_browser_filmstrip_interval,
            set_browser_in_point,
            set_browser_out_point,
            clear_browser_range,
            select_browser_clip,
            clear_browser_selection,
            get_browser_selection_range,
            get_filmstrip_thumbnails,
            get_filtered_media,
            get_selected_media,
            select_next_browser_clip,
            select_prev_browser_clip,
            // Three-Point Edits
            edit_connect,
            edit_insert,
            edit_overwrite,
            edit_replace,
            edit_append,
            edit_backtime,
            // Selection
            set_selection,
            toggle_selection,
            clear_selection,
            // Undo/Redo
            undo,
            redo,
            can_undo,
            can_redo,
            // Media
            import_media,
            generate_thumbnail,
            generate_waveform,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}