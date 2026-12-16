// Timeline store
import { writable, derived } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { projectStore } from './project';
import type { Timeline, TimelineViewState, ToolMode, FrameCount, Uuid, Edge, Direction } from '$lib/types';

interface TimelineState {
  viewState: TimelineViewState;
  toolMode: ToolMode;
  duration: FrameCount;
  editPoints: FrameCount[];
}

function createTimelineStore() {
  const { subscribe, set, update } = writable<TimelineState>({
    viewState: {
      zoomLevel: 30,
      minZoom: 1,
      maxZoom: 500,
      scrollX: 0,
      showAudioLanes: true,
      expandedRoles: [],
      laneHeights: {},
      showWaveforms: true,
      showFilmstrips: true,
      clipNameVisibility: 'auto',
      playheadPosition: 0,
      playheadLocked: true,
      selection: { clips: [], editPoints: [] },
      skimPosition: undefined,
      markers: [],
    },
    toolMode: 'select',
    duration: 0,
    editPoints: [],
  });

  let unlisten: (() => void) | null = null;

  return {
    subscribe,
    async initialize() {
      // Listen for timeline updates from backend
      unlisten = await listen('timeline-update', (event) => {
        const payload = event.payload as Partial<TimelineState>;
        update(s => ({ ...s, ...payload }));
      });

      // Initialize from project
      const project = get(projectStore);
      if (project.activeTimeline) {
        const timeline = project.activeTimeline;
        update(s => ({
          ...s,
          duration: timeline.duration(),
          editPoints: timeline.primary.editPoints(),
        }));
      }
    },

    setToolMode(mode: ToolMode) {
      update(s => ({ ...s, toolMode: mode }));
    },

    setViewState(viewState: Partial<TimelineViewState>) {
      update(s => ({ ...s, viewState: { ...s.viewState, ...viewState } }));
    },

    setZoom(zoom: number) {
      update(s => ({ ...s, viewState: { ...s.viewState, zoomLevel: Math.max(s.viewState.minZoom, Math.min(s.viewState.maxZoom, zoom)) } }));
    },

    zoomIn() {
      update(s => ({ ...s, viewState: { ...s.viewState, zoomLevel: s.viewState.zoomLevel * 1.2 } }));
    },

    zoomOut() {
      update(s => ({ ...s, viewState: { ...s.viewState, zoomLevel: s.viewState.zoomLevel / 1.2 } }));
    },

    setScrollX(scrollX: FrameCount) {
      update(s => ({ ...s, viewState: { ...s.viewState, scrollX } }));
    },

    setPlayhead(frame: FrameCount) {
      invoke('set_playhead', {
        timelineId: get(projectStore).activeTimeline?.toString() || '',
        frame,
      });
      update(s => ({ ...s, viewState: { ...s.viewState, playheadPosition: frame } }));
    },

    stepFrame(delta: number) {
      invoke('step_frame', {
        timelineId: get(projectStore).activeTimeline?.toString() || '',
        delta,
      });
    },

    stepFrameLarge(delta: number) {
      invoke('step_frame_large', {
        timelineId: get(projectStore).activeTimeline?.toString() || '',
        delta,
      });
    },

    stepSecond(delta: number) {
      invoke('step_second', {
        timelineId: get(projectStore).activeTimeline?.toString() || '',
        delta,
      });
    },

    jumpToEditPoint(direction: Direction) {
      invoke('jump_to_edit_point', {
        timelineId: get(projectStore).activeTimeline?.toString() || '',
        direction,
      });
    },

    // Editing operations
    rippleInsert(mediaRef: string, name: string, at: FrameCount, duration: FrameCount, mediaIn: FrameCount, mediaOut: FrameCount, role: string) {
      return invoke('ripple_insert', {
        timelineId: get(projectStore).activeTimeline?.toString() || '',
        mediaRef, name, at, duration, mediaIn, mediaOut, role,
      });
    },

    rippleDelete(clipId: string) {
      return invoke('ripple_delete', {
        timelineId: get(projectStore).activeTimeline?.toString() || '',
        clipId,
      });
    },

    rippleTrim(clipId: string, newDuration: FrameCount, edge: Edge) {
      return invoke('ripple_trim', {
        timelineId: get(projectStore).activeTimeline?.toString() || '',
        clipId, newDuration, edge,
      });
    },

    overwriteEdit(mediaRef: string, name: string, at: FrameCount, duration: FrameCount, mediaIn: FrameCount, mediaOut: FrameCount, role: string) {
      return invoke('overwrite_edit', {
        timelineId: get(projectStore).activeTimeline?.toString() || '',
        mediaRef, name, at, duration, mediaIn, mediaOut, role,
      });
    },

    rollEdit(editPointIdx: number, delta: number) {
      return invoke('roll_edit', {
        timelineId: get(projectStore).activeTimeline?.toString() || '',
        editPointIdx, delta,
      });
    },

    slipEdit(clipId: string, delta: number) {
      return invoke('slip_edit', {
        timelineId: get(projectStore).activeTimeline?.toString() || '',
        clipId, delta,
      });
    },

    slideEdit(clipId: string, delta: number) {
      return invoke('slide_edit', {
        timelineId: get(projectStore).activeTimeline?.toString() || '',
        clipId, delta,
      });
    },

    bladeEdit(clipId: string, atFrame: FrameCount) {
      return invoke('blade_edit', {
        timelineId: get(projectStore).activeTimeline?.toString() || '',
        clipId, atFrame,
      });
    },

    connectClip(mediaRef: string, name: string, anchor: FrameCount, offset: FrameCount, offsetNegative: boolean, duration: FrameCount, mediaIn: FrameCount, mediaOut: FrameCount, role: string, laneIndex: number, connectionType: string) {
      return invoke('connect_clip', {
        timelineId: get(projectStore).activeTimeline?.toString() || '',
        mediaRef, name, anchor, offset, offsetNegative, duration, mediaIn, mediaOut, role, laneIndex, connectionType,
      });
    },

    // Three-point edits
    editConnect() {
      const browser = get(browserStore);
      const selection = browser.selectionRange;
      if (!selection || browser.selectedMedia.length === 0) return;

      const media = browser.selectedMedia[0];
      return invoke('edit_connect', {
        timelineId: get(projectStore).activeTimeline?.toString() || '',
        mediaRef: media.id.toString(),
        browserIn: selection.start,
        browserOut: selection.end,
        name: media.path.split('/').pop() || 'Clip',
        role: 'dialogue',
        laneIndex: 0,
        connectionType: 'audio',
      });
    },

    editInsert() {
      const browser = get(browserStore);
      const selection = browser.selectionRange;
      if (!selection || browser.selectedMedia.length === 0) return;

      const media = browser.selectedMedia[0];
      return invoke('edit_insert', {
        timelineId: get(projectStore).activeTimeline?.toString() || '',
        mediaRef: media.id.toString(),
        browserIn: selection.start,
        browserOut: selection.end,
        name: media.path.split('/').pop() || 'Clip',
        role: 'video',
      });
    },

    editOverwrite() {
      const browser = get(browserStore);
      const selection = browser.selectionRange;
      if (!selection || browser.selectedMedia.length === 0) return;

      const media = browser.selectedMedia[0];
      return invoke('edit_overwrite', {
        timelineId: get(projectStore).activeTimeline?.toString() || '',
        mediaRef: media.id.toString(),
        browserIn: selection.start,
        browserOut: selection.end,
        name: media.path.split('/').pop() || 'Clip',
        role: 'video',
      });
    },

    editReplace() {
      const selection = get(selectionStore);
      const browser = get(browserStore);
      const browserSelection = browser.selectionRange;
      if (!browserSelection || browser.selectedMedia.length === 0 || selection.items.length === 0) return;

      return invoke('edit_replace', {
        timelineId: get(projectStore).activeTimeline?.toString() || '',
        targetClipId: selection.items[0].toString(),
        mediaRef: browser.selectedMedia[0].id.toString(),
        browserIn: browserSelection.start,
        browserOut: browserSelection.end,
      });
    },

    // Undo/Redo
    undo() { return invoke('undo'); },
    redo() { return invoke('redo'); },
    canUndo() { return invoke('can_undo'); },
    canRedo() { return invoke('can_redo'); },

    // Selection
    setSelection(clipIds: Uuid[]) {
      invoke('set_selection', {
        timelineId: get(projectStore).activeTimeline?.toString() || '',
        clipIds: clipIds.map(id => id.toString()),
      });
    },

    toggleSelection(clipId: Uuid) {
      invoke('toggle_selection', {
        timelineId: get(projectStore).activeTimeline?.toString() || '',
        clipId: clipId.toString(),
      });
    },

    clearSelection() {
      invoke('clear_selection', {
        timelineId: get(projectStore).activeTimeline?.toString() || '',
      });
    },
  };
}

export const timelineStore = createTimelineStore();

// Derived stores
export const currentToolMode = derived(timelineStore, $t => $t.toolMode);
export const currentViewState = derived(timelineStore, $t => $t.viewState);
export const timelineDuration = derived(timelineStore, $t => $t.duration);
export const editPoints = derived(timelineStore, $t => $t.editPoints);