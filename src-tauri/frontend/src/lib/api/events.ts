// Tauri event listeners
import { listen, emit, Event } from '@tauri-apps/api/event';

// Event types
export interface PlaybackUpdateEvent {
  isPlaying: boolean;
  currentFrame: number;
  timecode: string;
  speed: number;
}

export interface TimelineUpdateEvent {
  duration: number;
  editPoints: number[];
  viewState?: Partial<any>;
}

export interface SelectionChangeEvent {
  items: string[];
  range: { start: number; end: number } | null;
}

export interface MediaImportedEvent {
  id: string;
  path: string;
  mediaType: 'video' | 'audio' | 'image';
  duration: number;
  metadata: any;
}

export interface ProjectSavedEvent {
  path: string;
}

export interface ProjectOpenedEvent {
  project: any;
}

// Listen for events
export async function onPlaybackUpdate(handler: (event: Event<PlaybackUpdateEvent>) => void) {
  return listen<PlaybackUpdateEvent>('playback-update', handler);
}

export async function onTimelineUpdate(handler: (event: Event<TimelineUpdateEvent>) => void) {
  return listen<TimelineUpdateEvent>('timeline-update', handler);
}

export async function onSelectionChange(handler: (event: Event<SelectionChangeEvent>) => void) {
  return listen<SelectionChangeEvent>('selection-change', handler);
}

export async function onMediaImported(handler: (event: Event<MediaImportedEvent>) => void) {
  return listen<MediaImportedEvent>('media-imported', handler);
}

export async function onProjectSaved(handler: (event: Event<ProjectSavedEvent>) => void) {
  return listen<ProjectSavedEvent>('project-saved', handler);
}

export async function onProjectOpened(handler: (event: Event<ProjectOpenedEvent>) => void) {
  return listen<ProjectOpenedEvent>('project-opened', handler);
}

// Emit events to backend
export async function emitPlaybackState(state: PlaybackUpdateEvent) {
  await emit('playback-state', state);
}

export async function emitTimelineState(state: TimelineUpdateEvent) {
  await emit('timeline-state', state);
}

export async function emitSelectionChange(state: SelectionChangeEvent) {
  await emit('selection-change', state);
}

// Generic event helpers
export function createEventListener<T>(eventName: string, handler: (event: Event<T>) => void) {
  return listen<T>(eventName, handler);
}

export function createEventEmitter<T>(eventName: string) {
  return (payload: T) => emit(eventName, payload);
}