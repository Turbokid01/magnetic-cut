// Tauri command wrappers
import { invoke } from '@tauri-apps/api/core';
import type { Uuid, FrameCount, MediaRef, Project, TimelineViewState, MediaFilter, ViewMode, SortBy, Thumbnail, PlaybackState, Direction, Edge, Role, ConnectionType, ToolMode } from '../types';

// Project commands
export async function newProject(name: string): Promise<Project> {
  const json = await invoke<string>('new_project', { name });
  return JSON.parse(json);
}

export async function openProject(path: string): Promise<Project> {
  const json = await invoke<string>('open_project', { path });
  return JSON.parse(json);
}

export async function saveProject(path: string): Promise<void> {
  await invoke('save_project_cmd', { path });
}

export async function getProject(): Promise<Project> {
  const json = await invoke<string>('get_project');
  return JSON.parse(json);
}

// Editing commands
export async function rippleInsert(
  timelineId: Uuid, mediaRef: Uuid, name: string,
  at: FrameCount, duration: FrameCount, mediaIn: FrameCount, mediaOut: FrameCount, role: string
): Promise<void> {
  await invoke('ripple_insert', { timelineId, mediaRef, name, at, duration, mediaIn, mediaOut, role });
}

export async function rippleDelete(timelineId: Uuid, clipId: Uuid): Promise<void> {
  await invoke('ripple_delete', { timelineId, clipId });
}

export async function rippleTrim(timelineId: Uuid, clipId: Uuid, newDuration: FrameCount, edge: Edge): Promise<void> {
  await invoke('ripple_trim', { timelineId, clipId, newDuration, edge });
}

export async function overwriteEdit(
  timelineId: Uuid, mediaRef: Uuid, name: string,
  at: FrameCount, duration: FrameCount, mediaIn: FrameCount, mediaOut: FrameCount, role: string
): Promise<void> {
  await invoke('overwrite_edit', { timelineId, mediaRef, name, at, duration, mediaIn, mediaOut, role });
}

export async function rollEdit(timelineId: Uuid, editPointIdx: number, delta: number): Promise<void> {
  await invoke('roll_edit', { timelineId, editPointIdx, delta });
}

export async function slipEdit(timelineId: Uuid, clipId: Uuid, delta: number): Promise<void> {
  await invoke('slip_edit', { timelineId, clipId, delta });
}

export async function slideEdit(timelineId: Uuid, clipId: Uuid, delta: number): Promise<void> {
  await invoke('slide_edit', { timelineId, clipId, delta });
}

export async function bladeEdit(timelineId: Uuid, clipId: Uuid, atFrame: FrameCount): Promise<void> {
  await invoke('blade_edit', { timelineId, clipId, atFrame });
}

export async function connectClip(
  timelineId: Uuid, mediaRef: Uuid, name: string,
  anchor: FrameCount, offset: FrameCount, offsetNegative: boolean,
  duration: FrameCount, mediaIn: FrameCount, mediaOut: FrameCount,
  role: string, laneIndex: number, connectionType: string
): Promise<void> {
  await invoke('connect_clip', {
    timelineId, mediaRef, name, anchor, offset, offsetNegative,
    duration, mediaIn, mediaOut, role, laneIndex, connectionType,
  });
}

// Playback commands
export async function playPause(): Promise<void> {
  await invoke('play_pause');
}

export async function shuttleJ(): Promise<void> {
  await invoke('shuttle_j');
}

export async function shuttleKTap(): Promise<void> {
  await invoke('shuttle_k_tap');
}

export async function shuttleKHoldStart(): Promise<void> {
  await invoke('shuttle_k_hold_start');
}

export async function shuttleKHoldEnd(): Promise<void> {
  await invoke('shuttle_k_hold_end');
}

export async function shuttleL(): Promise<void> {
  await invoke('shuttle_l');
}

export async function stepFrame(timelineId: Uuid, delta: number): Promise<void> {
  await invoke('step_frame', { timelineId, delta });
}

export async function stepFrameLarge(timelineId: Uuid, delta: number): Promise<void> {
  await invoke('step_frame_large', { timelineId, delta });
}

export async function stepSecond(timelineId: Uuid, delta: number): Promise<void> {
  await invoke('step_second', { timelineId, delta });
}

export async function jumpToEditPoint(timelineId: Uuid, direction: Direction): Promise<void> {
  await invoke('jump_to_edit_point', { timelineId, direction });
}

export async function playAround(timelineId: Uuid, preRoll: FrameCount, postRoll: FrameCount): Promise<void> {
  await invoke('play_around', { timelineId, preRoll, postRoll });
}

export async function setLoop(enabled: boolean): Promise<void> {
  await invoke('set_loop', { enabled });
}

export async function getPlaybackState(): Promise<PlaybackState> {
  const json = await invoke<string>('get_playback_state');
  return JSON.parse(json);
}

export async function updatePlayback(deltaTime: number): Promise<FrameCount> {
  return invoke('update_playback', { deltaTime });
}

// Media Browser commands
export async function setBrowserViewMode(mode: ViewMode): Promise<void> {
  await invoke('set_browser_view_mode', { mode });
}

export async function setBrowserSort(sort: SortBy): Promise<void> {
  await invoke('set_browser_sort', { sort });
}

export async function setBrowserFilter(filter: MediaFilter): Promise<void> {
  await invoke('set_browser_filter', { filterJson: JSON.stringify(filter) });
}

export async function setBrowserFilmstripInterval(interval: FrameCount): Promise<void> {
  await invoke('set_browser_filmstrip_interval', { interval });
}

export async function setBrowserInPoint(frame: FrameCount): Promise<void> {
  await invoke('set_browser_in_point', { frame });
}

export async function setBrowserOutPoint(frame: FrameCount): Promise<void> {
  await invoke('set_browser_out_point', { frame });
}

export async function clearBrowserRange(): Promise<void> {
  await invoke('clear_browser_range');
}

export async function selectBrowserClip(mediaId: Uuid, toggle: boolean): Promise<void> {
  await invoke('select_browser_clip', { mediaId, toggle });
}

export async function clearBrowserSelection(): Promise<void> {
  await invoke('clear_browser_selection');
}

export async function getBrowserSelectionRange(): Promise<{ start: FrameCount; end: FrameCount } | null> {
  const json = await invoke<string>('get_browser_selection_range');
  return JSON.parse(json);
}

export async function getFilmstripThumbnails(mediaId: Uuid, count?: number): Promise<Thumbnail[]> {
  const json = await invoke<string>('get_filmstrip_thumbnails', { mediaId, count });
  return JSON.parse(json);
}

export async function getFilteredMedia(): Promise<any[]> {
  const json = await invoke<string>('get_filtered_media');
  return JSON.parse(json);
}

export async function getSelectedMedia(): Promise<MediaRef[]> {
  const json = await invoke<string>('get_selected_media');
  return JSON.parse(json);
}

export async function selectNextBrowserClip(): Promise<void> {
  await invoke('select_next_browser_clip');
}

export async function selectPrevBrowserClip(): Promise<void> {
  await invoke('select_prev_browser_clip');
}

// Three-point edit commands
export async function editConnect(
  timelineId: Uuid, mediaRef: Uuid,
  browserIn: FrameCount, browserOut: FrameCount,
  name: string, role: string, laneIndex: number, connectionType: string
): Promise<void> {
  await invoke('edit_connect', { timelineId, mediaRef, browserIn, browserOut, name, role, laneIndex, connectionType });
}

export async function editInsert(
  timelineId: Uuid, mediaRef: Uuid,
  browserIn: FrameCount, browserOut: FrameCount,
  name: string, role: string
): Promise<void> {
  await invoke('edit_insert', { timelineId, mediaRef, browserIn, browserOut, name, role });
}

export async function editOverwrite(
  timelineId: Uuid, mediaRef: Uuid,
  browserIn: FrameCount, browserOut: FrameCount,
  name: string, role: string
): Promise<void> {
  await invoke('edit_overwrite', { timelineId, mediaRef, browserIn, browserOut, name, role });
}

export async function editReplace(
  timelineId: Uuid, targetClipId: Uuid, mediaRef: Uuid,
  browserIn: FrameCount, browserOut: FrameCount
): Promise<void> {
  await invoke('edit_replace', { timelineId, targetClipId, mediaRef, browserIn, browserOut });
}

export async function editAppend(
  timelineId: Uuid, mediaRef: Uuid,
  browserIn: FrameCount, browserOut: FrameCount,
  name: string, role: string, laneIndex: number, connectionType: string
): Promise<void> {
  await invoke('edit_append', { timelineId, mediaRef, browserIn, browserOut, name, role, laneIndex, connectionType });
}

export async function editBacktime(
  timelineId: Uuid, mediaRef: Uuid,
  browserIn: FrameCount, browserOut: FrameCount,
  name: string, role: string
): Promise<void> {
  await invoke('edit_backtime', { timelineId, mediaRef, browserIn, browserOut, name, role });
}

// Selection commands
export async function setSelection(timelineId: Uuid, clipIds: Uuid[]): Promise<void> {
  await invoke('set_selection', { timelineId, clipIds });
}

export async function toggleSelection(timelineId: Uuid, clipId: Uuid): Promise<void> {
  await invoke('toggle_selection', { timelineId, clipId });
}

export async function clearSelection(timelineId: Uuid): Promise<void> {
  await invoke('clear_selection', { timelineId });
}

// Undo/Redo
export async function undo(): Promise<void> {
  await invoke('undo');
}

export async function redo(): Promise<void> {
  await invoke('redo');
}

export async function canUndo(): Promise<boolean> {
  return invoke('can_undo');
}

export async function canRedo(): Promise<boolean> {
  return invoke('can_redo');
}

// Media commands
export async function importMedia(path: string): Promise<MediaRef> {
  const json = await invoke<string>('import_media', { path });
  return JSON.parse(json);
}

export async function generateThumbnail(mediaId: Uuid, frame: FrameCount, width: number): Promise<string> {
  return invoke('generate_thumbnail', { mediaId, frame, width });
}

export async function generateWaveform(mediaId: Uuid, samples: number): Promise<number[]> {
  return invoke('generate_waveform', { mediaId, samples });
}