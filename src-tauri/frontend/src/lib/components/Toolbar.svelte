<script lang="ts">
  import { toolbarStore } from '$lib/stores';
  import { timelineStore } from '$lib/stores/timeline';
  import { playbackStore } from '$lib/stores/playback';
  import { projectStore } from '$lib/stores/project';
  import { formatTimecode } from '$lib/utils/timecode';
  import { get } from 'svelte/store';

  let activeTool = $derived.by(() => {
    let tool = 'select';
    timelineStore.subscribe(t => tool = t.toolMode)();
    return tool;
  });

  let playbackState = $derived.by(() => {
    let state = get(playbackStore);
    return state;
  });

  let projectName = $derived.by(() => {
    let name = 'No Project';
    projectStore.subscribe(p => name = p.project?.name || 'No Project')();
    return name;
  });

  const tools = [
    { mode: 'select', label: 'Select', shortcut: 'A', icon: 'cursor' },
    { mode: 'position', label: 'Position', shortcut: 'P', icon: 'move' },
    { mode: 'trim', label: 'Trim', shortcut: 'T', icon: 'trim' },
    { mode: 'blade', label: 'Blade', shortcut: 'B', icon: 'scissors' },
    { mode: 'hand', label: 'Hand', shortcut: 'H', icon: 'hand' },
    { mode: 'zoom', label: 'Zoom', shortcut: 'Z', icon: 'zoom' },
    { mode: 'range', label: 'Range', shortcut: 'R', icon: 'range' },
  ];

  function setTool(mode: string) {
    timelineStore.setToolMode(mode as any);
  }

  function formatTime(seconds: number): string {
    const h = Math.floor(seconds / 3600);
    const m = Math.floor((seconds % 3600) / 60);
    const s = Math.floor(seconds % 60);
    return `${h}:${m.toString().padStart(2, '0')}:${s.toString().padStart(2, '0')}`;
  }

  function getSpeedDisplay(): string {
    if (!playbackState.isPlaying) return '⏸';
    if (playbackState.speed >= 1) return `▶ ${playbackState.speed.toFixed(0)}x`;
    return `▶ 1/${(1/playbackState.speed).toFixed(0)}x`;
  }
</script>

<div class="toolbar" role="toolbar" aria-label="Main toolbar">
  <!-- Left: Tools -->
  <div class="toolbar-section toolbar-tools">
    {#each tools as tool}
      <button
        class="tool-btn {activeTool === tool.mode ? 'active' : ''}"
        on:click={() => setTool(tool.mode)}
        title="{tool.label} ({tool.shortcut})"
        aria-label="{tool.label}"
        aria-pressed={activeTool === tool.mode}
      >
        <span class="tool-icon" data-icon={tool.icon}></span>
        <span class="tool-label">{tool.label}</span>
        <span class="tool-shortcut">{tool.shortcut}</span>
      </button>
    {/each}
  </div>

  <div class="toolbar-divider"></div>

  <!-- Center: Transport Controls -->
  <div class="toolbar-section toolbar-transport">
    <button class="transport-btn" on:click={playbackStore.togglePlayPause} aria-label={playbackState.isPlaying ? 'Pause' : 'Play'}>
      <span class="transport-icon">{playbackState.isPlaying ? '⏸' : '▶'}</span>
    </button>
    <button class="transport-btn" on:click={playbackStore.shuttleJ} aria-label="Shuttle Reverse (J)">
      <span class="transport-icon">◀</span>
    </button>
    <button class="transport-btn" on:click={playbackStore.shuttleKTap} aria-label="Pause (K)">
      <span class="transport-icon">■</span>
    </button>
    <button class="transport-btn" on:click={playbackStore.shuttleL} aria-label="Shuttle Forward (L)">
      <span class="transport-icon">▶</span>
    </button>

    <div class="transport-timecode">
      <span class="timecode-current">{playbackState.timecode}</span>
      <span class="timecode-separator">/</span>
      <span class="timecode-duration">{formatTime(playbackState.duration / 30)}</span>
    </div>

    <div class="transport-speed">{getSpeedDisplay()}</div>

    <button class="transport-btn loop-btn" on:click={() => playbackStore.setLoop(!playbackState.loopEnabled)} aria-label="Loop" class:active={playbackState.loopEnabled}>
      <span class="transport-icon">🔁</span>
    </button>
  </div>

  <div class="toolbar-divider"></div>

  <!-- Right: Status -->
  <div class="toolbar-section toolbar-status">
    <div class="status-item">
      <span class="status-label">Project:</span>
      <span class="status-value">{projectName}</span>
    </div>
    <div class="status-divider"></div>
    <div class="status-item">
      <span class="status-label">Zoom:</span>
      <span class="status-value">{$timelineStore.viewState.zoomLevel.toFixed(1)}x</span>
    </div>
    <div class="status-divider"></div>
    <div class="status-item">
      <span class="status-label">Frame:</span>
      <span class="status-value">{$playbackStore.currentFrame}</span>
    </div>
  </div>
</div>

<style>
  .toolbar {
    display: flex;
    align-items: center;
    height: var(--toolbar-height);
    background: var(--bg-tertiary);
    border-bottom: 1px solid var(--border-color);
    padding: 0 12px;
    gap: 8px;
    user-select: none;
  }

  .toolbar-section {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .toolbar-divider {
    width: 1px;
    height: 24px;
    background: var(--border-color);
    margin: 0 8px;
  }

  .status-divider {
    width: 1px;
    height: 16px;
    background: var(--border-color);
    margin: 0 8px;
  }

  /* Tools */
  .toolbar-tools {
    display: flex;
    gap: 2px;
  }

  .tool-btn {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 4px 8px;
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--fg-secondary);
    font-size: 11px;
    font-weight: 500;
    cursor: pointer;
    transition: all var(--transition-fast);
    white-space: nowrap;
  }

  .tool-btn:hover {
    background: var(--bg-hover);
    color: var(--fg-primary);
    border-color: var(--border-color);
  }

  .tool-btn.active {
    background: var(--accent-blue);
    color: white;
    border-color: var(--accent-blue);
  }

  .tool-icon {
    width: 14px;
    height: 14px;
    display: inline-block;
  }

  .tool-icon[data-icon="cursor"]::before { content: "➤"; }
  .tool-icon[data-icon="move"]::before { content: "✦"; }
  .tool-icon[data-icon="trim"]::before { content: "✂"; }
  .tool-icon[data-icon="scissors"]::before { content: "✄"; }
  .tool-icon[data-icon="hand"]::before { content: "☚"; }
  .tool-icon[data-icon="zoom"]::before { content: "🔍"; }
  .tool-icon[data-icon="range"]::before { content: "⧉"; }

  .tool-shortcut {
    font-size: 9px;
    opacity: 0.6;
    font-family: var(--font-mono);
  }

  /* Transport */
  .toolbar-transport {
    display: flex;
    align-items: center;
    gap: 2px;
    padding: 0 12px;
    background: var(--bg-secondary);
    border-radius: var(--radius-md);
    border: 1px solid var(--border-color);
  }

  .transport-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 32px;
    height: 28px;
    border: none;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--fg-primary);
    font-size: 14px;
    cursor: pointer;
    transition: all var(--transition-fast);
  }

  .transport-btn:hover {
    background: var(--bg-hover);
  }

  .transport-btn.active {
    background: var(--accent-blue);
    color: white;
  }

  .transport-btn.loop-btn.active {
    background: var(--accent-green);
  }

  .transport-timecode {
    display: flex;
    align-items: center;
    gap: 4px;
    margin: 0 8px;
    padding: 0 8px;
    background: var(--bg-primary);
    border-radius: var(--radius-sm);
    border: 1px solid var(--border-color);
  }

  .timecode-current {
    font-family: var(--font-mono);
    font-size: 12px;
    font-variant-numeric: tabular-nums;
    color: var(--accent-green);
  }

  .timecode-separator {
    color: var(--fg-muted);
  }

  .timecode-duration {
    font-family: var(--font-mono);
    font-size: 12px;
    font-variant-numeric: tabular-nums;
    color: var(--fg-secondary);
  }

  .transport-speed {
    display: flex;
    align-items: center;
    justify-content: center;
    min-width: 60px;
    padding: 0 8px;
    font-size: 11px;
    font-weight: 600;
    font-family: var(--font-mono);
    color: var(--accent-orange);
    background: var(--bg-primary);
    border-radius: var(--radius-sm);
    border: 1px solid var(--border-color);
  }

  /* Status */
  .toolbar-status {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-left: auto;
  }

  .status-item {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .status-label {
    font-size: 10px;
    color: var(--fg-muted);
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .status-value {
    font-size: 11px;
    font-weight: 500;
    color: var(--fg-primary);
    font-family: var(--font-mono);
  }
</style>