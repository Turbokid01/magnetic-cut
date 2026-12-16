//! Phase 3 unit tests: Playback engine, Media browser, Three-point edits

use video_editor::{
    Project, ProjectSettings, EditingEngine, MediaEngine, PlaybackEngine, MediaBrowser,
    StoryClip, PrimaryStoryline, Timeline, MediaRef, ConnectedClip,
    Role, ConnectionType, Edge, Direction, FrameCount, ViewMode, SortBy, MediaFilter,
    Uuid, FrameRange,
};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tempfile::tempdir;

fn create_test_project() -> Project {
    Project::new("Test Project".to_string(), ProjectSettings::default())
}

fn create_test_media_ref() -> MediaRef {
    MediaRef {
        id: Uuid::new_v4(),
        path: "/test/video.mp4".to_string(),
        media_type: video_editor::MediaType::Video,
        duration: 9000, // 300 frames at 30fps = 10 seconds
        metadata: video_editor::MediaMetadata {
            frame_rate: Some(30),
            resolution: Some(video_editor::Resolution::hd()),
            audio_channels: Some(2),
            duration_seconds: Some(10.0),
            codec: Some("h264".to_string()),
            bit_rate: Some(5000000),
        },
    }
}

// ===== PlaybackEngine Tests =====

#[test]
fn test_playback_engine_creation() {
    let settings = ProjectSettings::default();
    let engine = PlaybackEngine::new(&settings);
    assert!(!engine.state().is_playing);
    assert_eq!(engine.state().speed, 1.0);
    assert_eq!(engine.state().current_frame, 0);
}

#[test]
fn test_play_pause_toggle() {
    let settings = ProjectSettings::default();
    let mut engine = PlaybackEngine::new(&settings);

    engine.toggle_play_pause();
    assert!(engine.state().is_playing);

    engine.toggle_play_pause();
    assert!(!engine.state().is_playing);
}

#[test]
fn test_shuttle_j_cycles_reverse_speeds() {
    let settings = ProjectSettings::default();
    let mut engine = PlaybackEngine::new(&settings);

    // First J tap = 1x reverse
    engine.handle_j();
    assert!(engine.state().is_playing);
    assert_eq!(engine.state().direction, Direction::Reverse);
    assert_eq!(engine.state().speed, 1.0);

    // Second J tap = 2x reverse
    engine.handle_j();
    assert_eq!(engine.state().speed, 2.0);

    // Third J tap = 4x reverse
    engine.handle_j();
    assert_eq!(engine.state().speed, 4.0);

    // Fourth J tap = 8x reverse
    engine.handle_j();
    assert_eq!(engine.state().speed, 8.0);

    // Fifth J tap = 16x reverse
    engine.handle_j();
    assert_eq!(engine.state().speed, 16.0);

    // Sixth J tap = cycles back to 1x
    engine.handle_j();
    assert_eq!(engine.state().speed, 1.0);
}

#[test]
fn test_shuttle_l_cycles_forward_speeds() {
    let settings = ProjectSettings::default();
    let mut engine = PlaybackEngine::new(&settings);

    engine.handle_l();
    assert_eq!(engine.state().direction, Direction::Forward);
    assert_eq!(engine.state().speed, 1.0);

    engine.handle_l();
    assert_eq!(engine.state().speed, 2.0);

    engine.handle_l();
    assert_eq!(engine.state().speed, 4.0);

    engine.handle_l();
    assert_eq!(engine.state().speed, 8.0);

    engine.handle_l();
    assert_eq!(engine.state().speed, 16.0);

    engine.handle_l();
    assert_eq!(engine.state().speed, 1.0);
}

#[test]
fn test_shuttle_k_pauses() {
    let settings = ProjectSettings::default();
    let mut engine = PlaybackEngine::new(&settings);

    engine.handle_l(); // Start playing forward
    assert!(engine.state().is_playing);

    engine.handle_k_tap(); // Pause
    assert!(!engine.state().is_playing);
}

#[test]
fn test_shuttle_k_hold_slow_motion() {
    let settings = ProjectSettings::default();
    let mut engine = PlaybackEngine::new(&settings);

    engine.handle_k_hold_start();
    engine.handle_j(); // K+J = slow motion reverse
    assert!(engine.state().is_playing);
    assert_eq!(engine.state().direction, Direction::Reverse);
    assert_eq!(engine.state().speed, 0.5);

    engine.handle_j(); // Second K+J = 0.25x
    assert_eq!(engine.state().speed, 0.25);

    engine.handle_k_hold_end();
    engine.handle_l(); // K+L = slow motion forward
    assert_eq!(engine.state().direction, Direction::Forward);
    assert_eq!(engine.state().speed, 0.5);
}

#[test]
fn test_step_frame() {
    let settings = ProjectSettings::default();
    let mut engine = PlaybackEngine::new(&settings);
    engine.set_timeline(1000, vec![0, 500, 1000]);

    engine.step_frame(1);
    assert_eq!(engine.state().current_frame, 1);

    engine.step_frame(5);
    assert_eq!(engine.state().current_frame, 6);

    engine.step_frame(-3);
    assert_eq!(engine.state().current_frame, 3);
}

#[test]
fn test_step_frame_large() {
    let settings = ProjectSettings::default();
    let mut engine = PlaybackEngine::new(&settings);
    engine.set_timeline(1000, vec![0, 500, 1000]);

    engine.step_frame_large(1); // +10 frames
    assert_eq!(engine.state().current_frame, 10);

    engine.step_frame_large(-1); // -10 frames
    assert_eq!(engine.state().current_frame, 0); // Clamped at 0
}

#[test]
fn test_step_second() {
    let settings = ProjectSettings { frame_rate: 30, ..ProjectSettings::default() };
    let mut engine = PlaybackEngine::new(&settings);
    engine.set_timeline(1000, vec![0, 500, 1000]);

    engine.step_second(1); // +30 frames at 30fps
    assert_eq!(engine.state().current_frame, 30);

    engine.step_second(-1); // -30 frames
    assert_eq!(engine.state().current_frame, 0);
}

#[test]
fn test_jump_to_edit_point() {
    let settings = ProjectSettings::default();
    let mut engine = PlaybackEngine::new(&settings);
    engine.set_timeline(1000, vec![0, 100, 200, 300, 500, 1000]);

    engine.state_mut().current_frame = 150;
    engine.jump_to_edit_point(Direction::Forward);
    assert_eq!(engine.state().current_frame, 200);

    engine.jump_to_edit_point(Direction::Reverse);
    assert_eq!(engine.state().current_frame, 100);
}

#[test]
fn test_play_around() {
    let settings = ProjectSettings::default();
    let mut engine = PlaybackEngine::new(&settings);
    engine.set_timeline(1000, vec![0, 1000]);

    engine.state_mut().current_frame = 500;
    engine.play_around(100, 100);

    assert!(engine.state().play_range.is_some());
    let range = engine.state().play_range.unwrap();
    assert_eq!(range.start, 400);
    assert_eq!(range.end, 600);
    assert!(engine.state().loop_enabled);
}

#[test]
fn test_playback_update() {
    let settings = ProjectSettings { frame_rate: 30, ..ProjectSettings::default() };
    let mut engine = PlaybackEngine::new(&settings);
    engine.set_timeline(1000, vec![0, 1000]);

    engine.handle_l(); // Start playing at 1x
    assert!(engine.state().is_playing);

    // Update with 1 second of delta time
    engine.update(1.0);
    // At 30fps, 1 second = 30 frames
    assert_eq!(engine.state().current_frame, 30);
}

#[test]
fn test_timecode_conversion() {
    let settings = ProjectSettings { frame_rate: 30, ..ProjectSettings::default() };
    let mut engine = PlaybackEngine::new(&settings);

    engine.state_mut().current_frame = 0;
    assert_eq!(engine.current_timecode(&settings), "00:00:00:00");

    engine.state_mut().current_frame = 30;
    assert_eq!(engine.current_timecode(&settings), "00:00:01:00");

    engine.state_mut().current_frame = 90;
    assert_eq!(engine.current_timecode(&settings), "00:00:03:00");

    engine.state_mut().current_frame = 108000; // 1 hour at 30fps
    assert_eq!(engine.current_timecode(&settings), "01:00:00:00");
}

#[test]
fn test_speed_display() {
    let settings = ProjectSettings::default();
    let mut engine = PlaybackEngine::new(&settings);

    assert_eq!(engine.speed_display(), "⏸");

    engine.handle_l();
    assert_eq!(engine.speed_display(), "▶ 1x");

    engine.handle_l();
    assert_eq!(engine.speed_display(), "▶ 2x");

    engine.handle_k_hold_start();
    engine.handle_j();
    assert_eq!(engine.speed_display(), "▶ 1/2x");
}

// ===== MediaBrowser Tests =====

#[tokio::test]
async fn test_media_browser_creation() {
    let media_engine = Arc::new(RwLock::new(MediaEngine::new()));
    let media_pool = Arc::new(RwLock::new(HashMap::new()));
    let browser = MediaBrowser::new(media_engine, media_pool);

    assert_eq!(browser.state().view_mode, ViewMode::Filmstrip);
    assert_eq!(browser.state().sort_by, SortBy::Date);
    assert_eq!(browser.state().filmstrip_interval, 150);
}

#[tokio::test]
async fn test_browser_view_mode() {
    let media_engine = Arc::new(RwLock::new(MediaEngine::new()));
    let media_pool = Arc::new(RwLock::new(HashMap::new()));
    let mut browser = MediaBrowser::new(media_engine, media_pool);

    browser.set_view_mode(ViewMode::List);
    assert_eq!(browser.state().view_mode, ViewMode::List);

    browser.set_view_mode(ViewMode::Grid);
    assert_eq!(browser.state().view_mode, ViewMode::Grid);
}

#[tokio::test]
async fn test_browser_sort() {
    let media_engine = Arc::new(RwLock::new(MediaEngine::new()));
    let media_pool = Arc::new(RwLock::new(HashMap::new()));
    let mut browser = MediaBrowser::new(media_engine, media_pool);

    browser.set_sort_by(SortBy::Name);
    assert_eq!(browser.state().sort_by, SortBy::Name);

    browser.set_sort_by(SortBy::Duration);
    assert_eq!(browser.state().sort_by, SortBy::Duration);
}

#[tokio::test]
async fn test_browser_in_out_points() {
    let media_engine = Arc::new(RwLock::new(MediaEngine::new()));
    let media_pool = Arc::new(RwLock::new(HashMap::new()));
    let mut browser = MediaBrowser::new(media_engine, media_pool);

    browser.set_in_point(100);
    assert_eq!(browser.state().browser_in_point, Some(100));

    browser.set_out_point(200);
    assert_eq!(browser.state().browser_out_point, Some(200));

    let range = browser.selection_range();
    assert!(range.is_some());
    assert_eq!(range.unwrap().start, 100);
    assert_eq!(range.unwrap().end, 200);

    browser.clear_range();
    assert!(browser.selection_range().is_none());
}

#[tokio::test]
async fn test_browser_in_out_ordering() {
    let media_engine = Arc::new(RwLock::new(MediaEngine::new()));
    let media_pool = Arc::new(RwLock::new(HashMap::new()));
    let mut browser = MediaBrowser::new(media_engine, media_pool);

    // Set out first, then in - should swap
    browser.set_out_point(200);
    browser.set_in_point(100);
    let range = browser.selection_range().unwrap();
    assert_eq!(range.start, 100);
    assert_eq!(range.end, 200);

    // Set in after out - should swap
    browser.set_out_point(150);
    browser.set_in_point(200);
    let range = browser.selection_range().unwrap();
    assert_eq!(range.start, 150);
    assert_eq!(range.end, 200);
}

#[tokio::test]
async fn test_browser_selection() {
    let media_engine = Arc::new(RwLock::new(MediaEngine::new()));
    let media_pool = Arc::new(RwLock::new(HashMap::new()));
    let mut browser = MediaBrowser::new(media_engine, media_pool);

    let id1 = Uuid::new_v4();
    let id2 = Uuid::new_v4();

    browser.select_clip(id1, false);
    assert_eq!(browser.state().selected_clips, vec![id1]);

    browser.select_clip(id2, true); // Toggle add
    assert_eq!(browser.state().selected_clips.len(), 2);
    assert!(browser.state().selected_clips.contains(&id2));

    browser.select_clip(id1, true); // Toggle remove
    assert_eq!(browser.state().selected_clips.len(), 1);
    assert!(!browser.state().selected_clips.contains(&id1));

    browser.clear_selection();
    assert!(browser.state().selected_clips.is_empty());
}

#[tokio::test]
async fn test_browser_filter() {
    let media_engine = Arc::new(RwLock::new(MediaEngine::new()));
    let media_pool = Arc::new(RwLock::new(HashMap::new()));
    let mut browser = MediaBrowser::new(media_engine.clone(), media_pool.clone());

    // Add test media
    let media1 = MediaRef {
        id: Uuid::new_v4(),
        path: "/test/video1.mp4".to_string(),
        media_type: video_editor::MediaType::Video,
        duration: 1000,
        metadata: video_editor::MediaMetadata::default(),
    };
    let media2 = MediaRef {
        id: Uuid::new_v4(),
        path: "/test/audio1.wav".to_string(),
        media_type: video_editor::MediaType::Audio,
        duration: 1000,
        metadata: video_editor::MediaMetadata::default(),
    };

    {
        let mut pool = media_pool.write().await;
        pool.insert(media1.id, media1.clone());
        pool.insert(media2.id, media2.clone());
    }

    // Filter by video type
    browser.set_filter(MediaFilter {
        media_type: Some(video_editor::MediaType::Video),
        keyword: None,
        rating: None,
    });

    let filtered = browser.filtered_media().await;
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].media_type, video_editor::MediaType::Video);
}

#[tokio::test]
async fn test_browser_sorting() {
    let media_engine = Arc::new(RwLock::new(MediaEngine::new()));
    let media_pool = Arc::new(RwLock::new(HashMap::new()));
    let mut browser = MediaBrowser::new(media_engine.clone(), media_pool.clone());

    let media1 = MediaRef {
        id: Uuid::new_v4(),
        path: "/test/z_video.mp4".to_string(),
        media_type: video_editor::MediaType::Video,
        duration: 1000,
        metadata: video_editor::MediaMetadata::default(),
    };
    let media2 = MediaRef {
        id: Uuid::new_v4(),
        path: "/test/a_video.mp4".to_string(),
        media_type: video_editor::MediaType::Video,
        duration: 500,
        metadata: video_editor::MediaMetadata::default(),
    };

    {
        let mut pool = media_pool.write().await;
        pool.insert(media1.id, media1.clone());
        pool.insert(media2.id, media2.clone());
    }

    // Sort by name
    browser.set_sort_by(SortBy::Name);
    let sorted = browser.filtered_media().await;
    assert_eq!(sorted[0].path, "/test/a_video.mp4");
    assert_eq!(sorted[1].path, "/test/z_video.mp4");

    // Sort by duration
    browser.set_sort_by(SortBy::Duration);
    let sorted = browser.filtered_media().await;
    assert_eq!(sorted[0].duration, 1000);
    assert_eq!(sorted[1].duration, 500);
}

// ===== Three-Point Edit Tests =====

#[test]
fn test_edit_connect_creates_connected_clip() {
    let mut project = create_test_project();
    let media_ref = create_test_media_ref();
    let media_id = media_ref.id;
    project.media.push(media_ref);

    let mut engine = EditingEngine::new();
    let timeline_id = project.active_timeline;

    let cmd = video_editor::commands::three_point::EditConnectCommand::new(
        media_id, 100, 200, timeline_id, "Test Clip".to_string(),
        Role::dialogue(), 0, ConnectionType::Audio,
    );
    engine.execute(Box::new(cmd), &mut project).unwrap();

    let timeline = project.timelines.get(&timeline_id).unwrap();
    assert_eq!(timeline.connected_clips.len(), 1);
    let clip = &timeline.connected_clips[0];
    assert_eq!(clip.media_ref, media_id);
    assert_eq!(clip.media_in, 100);
    assert_eq!(clip.media_out, 200);
    assert_eq!(clip.duration, 100);
    assert_eq!(clip.anchor, 0); // Playhead starts at 0
}

#[test]
fn test_edit_insert_ripple_inserts() {
    let mut project = create_test_project();
    let media_ref = create_test_media_ref();
    let media_id = media_ref.id;
    project.media.push(media_ref);

    let mut engine = EditingEngine::new();
    let timeline_id = project.active_timeline;

    let cmd = video_editor::commands::three_point::EditInsertCommand::new(
        media_id, 100, 200, timeline_id, "Test Clip".to_string(), Role::video(),
    );
    engine.execute(Box::new(cmd), &mut project).unwrap();

    let timeline = project.timelines.get(&timeline_id).unwrap();
    assert_eq!(timeline.primary.clips.len(), 1);
    let clip = &timeline.primary.clips[0];
    assert_eq!(clip.media_ref, media_id);
    assert_eq!(clip.start, 0); // Playhead at 0
    assert_eq!(clip.duration, 100);
    assert_eq!(clip.media_in, 100);
    assert_eq!(clip.media_out, 200);
}

#[test]
fn test_edit_overwrite_creates_gaps() {
    let mut project = create_test_project();
    let media_ref = create_test_media_ref();
    let media_id = media_ref.id;
    project.media.push(media_ref);

    let mut engine = EditingEngine::new();
    let timeline_id = project.active_timeline;

    // Set playhead to frame 100
    {
        let timeline = project.timelines.get_mut(&timeline_id).unwrap();
        timeline.playhead = 100;
    }

    let cmd = video_editor::commands::three_point::EditOverwriteCommand::new(
        media_id, 0, 50, timeline_id, "Test Clip".to_string(), Role::video(),
    );
    engine.execute(Box::new(cmd), &mut project).unwrap();

    let timeline = project.timelines.get(&timeline_id).unwrap();
    // Should have gap (0-100) + clip (100-150)
    assert_eq!(timeline.primary.clips.len(), 2);
    assert!(timeline.primary.clips[0].is_gap);
    assert_eq!(timeline.primary.clips[0].duration, 100);
    assert!(!timeline.primary.clips[1].is_gap);
    assert_eq!(timeline.primary.clips[1].start, 100);
    assert_eq!(timeline.primary.clips[1].duration, 50);
}

#[test]
fn test_edit_replace_swaps_media() {
    let mut project = create_test_project();
    let media_ref1 = create_test_media_ref();
    let media_id1 = media_ref1.id;
    let media_ref2 = create_test_media_ref();
    let media_id2 = media_ref2.id;
    project.media.push(media_ref1.clone());
    project.media.push(media_ref2);

    let mut engine = EditingEngine::new();
    let timeline_id = project.active_timeline;

    // Insert first clip
    engine.ripple_insert(
        &mut project, timeline_id, media_id1, "Clip 1".to_string(),
        0, 100, 0, 100, Role::video()
    ).unwrap();

    let clip_id = project.timelines.get(&timeline_id).unwrap().primary.clips[0].id;

    // Replace with second media
    let cmd = video_editor::commands::three_point::EditReplaceCommand::new(
        clip_id, media_id2, 50, 150, timeline_id,
    );
    engine.execute(Box::new(cmd), &mut project).unwrap();

    let timeline = project.timelines.get(&timeline_id).unwrap();
    let clip = &timeline.primary.clips[0];
    assert_eq!(clip.media_ref, media_id2);
    assert_eq!(clip.media_in, 50);
    assert_eq!(clip.media_out, 150);
    assert_eq!(clip.duration, 100); // Duration preserved
}

#[test]
fn test_edit_append_at_end() {
    let mut project = create_test_project();
    let media_ref = create_test_media_ref();
    let media_id = media_ref.id;
    project.media.push(media_ref);

    let mut engine = EditingEngine::new();
    let timeline_id = project.active_timeline;

    // First insert a clip at frame 0
    engine.ripple_insert(
        &mut project, timeline_id, media_id, "Clip 1".to_string(),
        0, 100, 0, 100, Role::video()
    ).unwrap();

    // Append second clip
    let cmd = video_editor::commands::three_point::EditAppendCommand::new(
        media_id, 0, 50, timeline_id, "Clip 2".to_string(),
        Role::dialogue(), 0, ConnectionType::Audio,
    );
    engine.execute(Box::new(cmd), &mut project).unwrap();

    let timeline = project.timelines.get(&timeline_id).unwrap();
    // Should have connected clip at anchor 100 (end of primary)
    assert_eq!(timeline.connected_clips.len(), 1);
    assert_eq!(timeline.connected_clips[0].anchor, 100);
}

#[test]
fn test_edit_backtime_aligns_out_point() {
    let mut project = create_test_project();
    let media_ref = create_test_media_ref();
    let media_id = media_ref.id;
    project.media.push(media_ref);

    let mut engine = EditingEngine::new();
    let timeline_id = project.active_timeline;

    // Set playhead to 500
    {
        let timeline = project.timelines.get_mut(&timeline_id).unwrap();
        timeline.playhead = 500;
    }

    let cmd = video_editor::commands::three_point::EditBacktimeCommand::new(
        media_id, 0, 100, timeline_id, "Backtime Clip".to_string(), Role::video(),
    );
    engine.execute(Box::new(cmd), &mut project).unwrap();

    let timeline = project.timelines.get(&timeline_id).unwrap();
    // Clip should end at playhead (500), so start at 400
    assert_eq!(timeline.primary.clips[0].start, 400);
    assert_eq!(timeline.primary.clips[0].end(), 500);
}

// ===== Integration Tests =====

#[test]
fn test_full_workflow_insert_trim_play() {
    let mut project = create_test_project();
    let media_ref = create_test_media_ref();
    let media_id = media_ref.id;
    project.media.push(media_ref);

    let mut engine = EditingEngine::new();
    let mut playback = PlaybackEngine::new(&project.settings);
    let timeline_id = project.active_timeline;

    // Insert clip
    engine.ripple_insert(
        &mut project, timeline_id, media_id, "Clip".to_string(),
        0, 100, 0, 100, Role::video()
    ).unwrap();

    // Trim clip
    let clip_id = project.timelines.get(&timeline_id).unwrap().primary.clips[0].id;
    engine.ripple_trim(&mut project, timeline_id, clip_id, 50, Edge::End).unwrap();

    // Verify trim
    let timeline = project.timelines.get(&timeline_id).unwrap();
    assert_eq!(timeline.primary.clips[0].duration, 50);

    // Test playback
    playback.set_timeline(timeline.duration(), timeline.primary.edit_points());
    playback.handle_l(); // Play forward
    playback.update(1.0); // 1 second at 30fps
    assert_eq!(playback.state().current_frame, 30);

    // Step frame
    playback.step_frame(1);
    assert_eq!(playback.state().current_frame, 31);
}

#[test]
fn test_undo_redo_three_point_edits() {
    let mut project = create_test_project();
    let media_ref = create_test_media_ref();
    let media_id = media_ref.id;
    project.media.push(media_ref);

    let mut engine = EditingEngine::new();
    let timeline_id = project.active_timeline;

    // Connect clip
    let cmd = video_editor::commands::three_point::EditConnectCommand::new(
        media_id, 0, 100, timeline_id, "Connected".to_string(),
        Role::dialogue(), 0, ConnectionType::Audio,
    );
    engine.execute(Box::new(cmd), &mut project).unwrap();

    assert!(engine.can_undo());
    assert_eq!(project.timelines.get(&timeline_id).unwrap().connected_clips.len(), 1);

    // Undo
    engine.undo(&mut project).unwrap();
    assert_eq!(project.timelines.get(&timeline_id).unwrap().connected_clips.len(), 0);

    // Redo
    engine.redo(&mut project).unwrap();
    assert_eq!(project.timelines.get(&timeline_id).unwrap().connected_clips.len(), 1);
}