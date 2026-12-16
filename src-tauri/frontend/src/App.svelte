<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import Toolbar from '$lib/components/Toolbar.svelte';
  import MediaBrowser from '$lib/components/MediaBrowser.svelte';
  import Viewer from '$lib/components/Viewer.svelte';
  import Timeline from '$lib/components/Timeline.svelte';
  import Inspector from '$lib/components/Inspector.svelte';
  import AudioLanes from '$lib/components/AudioLanes.svelte';
  import { projectStore } from '$lib/stores/project';
  import { timelineStore } from '$lib/stores/timeline';
  import { playbackStore } from '$lib/stores/playback';
  import { browserStore } from '$lib/stores/browser';
  import { selectionStore } from '$lib/stores/selection';
  import { keyboard } from '$lib/utils/keyboard';

  let unlistenKeys: (() => void)[] = [];

  onMount(async () => {
    // Initialize keyboard shortcuts
    keyboard.init(handleGlobalKey);

    // Listen for backend events
    unlistenKeys.push(await listen('playback-update', (event) => {
      playbackStore.updateFromEvent(event.payload);
    }));

    unlistenKeys.push(await listen('timeline-update', (event) => {
      timelineStore.updateFromEvent(event.payload);
    }));

    unlistenKeys.push(await listen('selection-change', (event) => {
      selectionStore.updateFromEvent(event.payload);
    }));

    unlistenKeys.push(await listen('media-imported', (event) => {
      browserStore.addMedia(event.payload);
    }));

    // Initialize project
    await projectStore.initialize();
  });

  onDestroy(() => {
    unlistenKeys.forEach(unlisten => unlisten());
    keyboard.destroy();
  });

  function handleGlobalKey(event: KeyboardEvent) {
    // Handle global shortcuts
    const isMac = navigator.platform.toUpperCase().indexOf('MAC') >= 0;
    const meta = isMac ? event.metaKey : event.ctrlKey;

    // Tool modes
    if (!meta && !event.altKey && !event.shiftKey) {
      switch (event.key.toLowerCase()) {
        case 'a': event.preventDefault(); timelineStore.setToolMode('select'); break;
        case 'p': event.preventDefault(); timelineStore.setToolMode('position'); break;
        case 't': event.preventDefault(); timelineStore.setToolMode('trim'); break;
        case 'b': event.preventDefault(); timelineStore.setToolMode('blade'); break;
        case 'h': event.preventDefault(); timelineStore.setToolMode('hand'); break;
        case 'z': event.preventDefault(); timelineStore.setToolMode('zoom'); break;
        case 'r': event.preventDefault(); timelineStore.setToolMode('range'); break;
      }
    }

    // Playback
    if (event.code === 'Space' && !event.target || (event.target as HTMLElement).tagName !== 'INPUT') {
      event.preventDefault();
      playbackStore.togglePlayPause();
    }

    if (event.key === 'j') {
      event.preventDefault();
      playbackStore.shuttleJ();
    }
    if (event.key === 'k') {
      event.preventDefault();
      if (event.shiftKey) {
        playbackStore.shuttleKHoldStart();
      } else {
        playbackStore.shuttleKTap();
      }
    }
    if (event.key === 'l') {
      event.preventDefault();
      playbackStore.shuttleL();
    }

    // Frame stepping
    if (event.code === 'ArrowLeft' || event.code === 'ArrowRight') {
      event.preventDefault();
      const delta = event.code === 'ArrowLeft' ? -1 : 1;
      if (event.shiftKey) {
        timelineStore.stepFrameLarge(delta);
      } else if (event.altKey || event.metaKey) {
        timelineStore.stepSecond(delta);
      } else {
        timelineStore.stepFrame(delta);
      }
    }

    if (event.code === 'ArrowUp' || event.code === 'ArrowDown') {
      event.preventDefault();
      browserStore.navigateSelection(event.code === 'ArrowUp' ? 'prev' : 'next');
    }

    // Three-point edits
    if (!meta && !event.altKey) {
      switch (event.key.toLowerCase()) {
        case 'q': event.preventDefault(); timelineStore.editConnect(); break;
        case 'w': event.preventDefault(); timelineStore.editInsert(); break;
        case 'e': event.preventDefault(); timelineStore.editOverwrite(); break;
        case 'd': event.preventDefault(); timelineStore.editReplace(); break;
      }
    }

    // Undo/Redo
    if (meta && event.key === 'z') {
      event.preventDefault();
      if (event.shiftKey) {
        timelineStore.redo();
      } else {
        timelineStore.undo();
      }
    }
  }
</script>

<div class="app">
  <Toolbar />

  <div class="main-layout">
    <div class="top-section">
      <div class="left-panels">
        <MediaBrowser />
        <Viewer />
      </div>
      <Inspector />
    </div>

    <div class="splitter splitter-horizontal"
         on:mousedown={startVerticalResize}
         role="separator"
         aria-label="Resize timeline"></div>

    <div class="bottom-section">
      <AudioLanes />
      <Timeline />
    </div>
  </div>
</div>

<script>
  let dragStartY = 0;
  let startViewerHeight = 400;
  let startTimelineHeight = 300;

  function startVerticalResize(event: MouseEvent) {
    event.preventDefault();
    dragStartY = event.clientY;
    startViewerHeight = document.querySelector('.viewer')?.clientHeight || 400;
    startTimelineHeight = document.querySelector('.timeline')?.clientHeight || 300;

    function onMove(e: MouseEvent) {
      const delta = e.clientY - dragStartY;
      const viewer = document.querySelector('.viewer') as HTMLElement;
      const timeline = document.querySelector('.timeline') as HTMLElement;
      if (viewer && timeline) {
        const newViewerHeight = Math.max(200, startViewerHeight - delta);
        const newTimelineHeight = Math.max(150, startTimelineHeight + delta);
        viewer.style.height = `${newViewerHeight}px`;
        timeline.style.height = `${newTimelineHeight}px`;
      }
    }

    function onUp() {
      document.removeEventListener('mousemove', onMove);
      document.removeEventListener('mouseup', onUp);
    }

    document.addEventListener('mousemove', onMove);
    document.addEventListener('mouseup', onUp);
  }
</script>

<style>
  .app {
    display: flex;
    flex-direction: column;
    height: 100vh;
    width: 100vw;
    background: var(--bg-primary);
    overflow: hidden;
  }

  .main-layout {
    flex: 1;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .top-section {
    flex: 1;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .left-panels {
    flex: 1;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .splitter {
    position: relative;
    z-index: 10;
    background: var(--bg-tertiary);
    border: 1px solid var(--border-color);
  }

  .splitter:hover {
    background: var(--accent-blue);
  }

  .splitter-horizontal {
    height: 4px;
    cursor: row-resize;
    width: 100%;
  }

  .splitter-vertical {
    width: 4px;
    cursor: col-resize;
    height: 100%;
  }

  .bottom-section {
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .viewer {
    min-height: 200px;
  }

  .timeline {
    min-height: 150px;
  }
</style>