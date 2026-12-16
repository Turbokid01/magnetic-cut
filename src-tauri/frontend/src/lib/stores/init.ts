// Store initialization
import { projectStore } from './project';
import { timelineStore } from './timeline';
import { playbackStore } from './playback';
import { browserStore } from './browser';
import { selectionStore } from './selection';
import { inspectorStore } from './inspector';
import { invoke } from '@tauri-apps/api/core';

let initialized = false;

export async function initStores() {
  if (initialized) return;
  initialized = true;

  // Initialize all stores
  await Promise.all([
    projectStore.initialize(),
    timelineStore.initialize(),
    playbackStore.initialize(),
    browserStore.initialize(),
    selectionStore.initialize(),
    inspectorStore.initialize(),
  ]);

  // Set up cross-store subscriptions
  setupCrossStoreSync();
}

function setupCrossStoreSync() {
  // Sync timeline changes to playback
  timelineStore.subscribe((timeline) => {
    if (timeline) {
      playbackStore.setTimelineDuration(timeline.duration);
    }
  });

  // Sync selection to inspector
  selectionStore.subscribe((selection) => {
    if (selection.items.length > 0) {
      inspectorStore.setSelection(selection.items);
    }
  });

  // Sync browser selection to timeline
  browserStore.subscribe((browser) => {
    if (browser.selectedMedia.length > 0) {
      // Could auto-preview in viewer
    }
  });
}