<script lang="ts">
  import { timelineStore } from '$lib/stores/timeline';
  import { audioLaneManager } from '$lib/stores/audioLanes';
  import { get } from 'svelte/store';

  let lanes = $derived.by(() => {
    let l: any[] = [];
    audioLaneManager.subscribe(s => l = s.audio)();
    return l;
  });

  let primaryHeight = $derived.by(() => {
    let h = 80;
    audioLaneManager.subscribe(s => h = s.primaryLaneHeight)();
    return h;
  });

  let roleLabelWidth = 120;

  function toggleVisibility(role: string) {
    audioLaneManager.toggleVisibility(role);
  }

  function toggleExpanded(role: string) {
    audioLaneManager.toggleExpanded(role);
  }

  function setSolo(role: string) {
    audioLaneManager.setSolo(role, true);
  }

  function setMute(role: string, muted: boolean) {
    audioLaneManager.setMute(role, muted);
  }

  function getRoleColor(role: string): string {
    const colors: Record<string, string> = {
      dialogue: '#34C759',
      music: '#FF9500',
      effects: '#FF3B30',
    };
    return colors[role] || '#8E8E93';
  }

  function getLaneHeight(role: string): number {
    const lane = get(audioLaneManager).lanes.get(role);
    return lane?.effectiveHeight(get(audioLaneManager)) || 24;
  }
</script>

<div class="audio-lanes" role="region" aria-label="Audio Lanes">
  <!-- Role labels sidebar -->
  <div class="audio-lanes-sidebar" style="width: {roleLabelWidth}px">
    <div class="sidebar-header">Audio</div>

    {#each ['dialogue', 'music', 'effects'] as role}
      <div class="lane-role-header" style="background: {getRoleColor(role)}20; border-left: 3px solid {getRoleColor(role)};">
        <div class="role-controls">
          <button
            class="control-btn visibility-btn"
            class:active={get(audioLaneManager).lanes.get(role)?.visible}
            on:click={() => toggleVisibility(role)}
            aria-label={get(audioLaneManager).lanes.get(role)?.visible ? 'Hide' : 'Show'} {role}
            title={get(audioLaneManager).lanes.get(role)?.visible ? 'Hide lane' : 'Show lane'}
          >
            {get(audioLaneManager).lanes.get(role)?.visible ? '👁' : '🚫'}
          </button>
          <button
            class="control-btn solo-btn"
            class:active={get(audioLaneManager).lanes.get(role)?.solo}
            on:click={() => setSolo(role)}
            aria-label="Solo {role}"
            title="Solo"
          >
            S
          </button>
          <button
            class="control-btn mute-btn"
            class:active={get(audioLaneManager).lanes.get(role)?.mute}
            on:click={() => setMute(role, !get(audioLaneManager).lanes.get(role)?.mute)}
            aria-label={get(audioLaneManager).lanes.get(role)?.mute ? 'Unmute' : 'Mute'} {role}
            title={get(audioLaneManager).lanes.get(role)?.mute ? 'Unmute' : 'Mute'}
          >
            🔇
          </button>
        </div>

        <div class="role-info">
          <div class="role-color" style="background: {getRoleColor(role)}"></div>
          <div class="role-details">
            <span class="role-name">{role}</span>
            <span class="role-count">{get(audioLaneManager).lanes.get(role)?.clipCount || 0} clips</span>
          </div>
        </div>

        <div class="role-expand">
          <button
            class="expand-btn"
            class:expanded={get(audioLaneManager).lanes.get(role)?.expanded}
            on:click={() => toggleExpanded(role)}
            aria-label={get(audioLaneManager).lanes.get(role)?.expanded ? 'Collapse' : 'Expand'} {role}
            title={get(audioLaneManager).lanes.get(role)?.expanded ? 'Collapse lane' : 'Expand lane'}
          >
            {get(audioLaneManager).lanes.get(role)?.expanded ? '▼' : '▶'}
          </button>
        </div>
      </div>
    {/each}
  </div>

  <div class="audio-lanes-divider"></div>

  <!-- Lane content area -->
  <div class="audio-lanes-content">
    <div class="lane-ruler" style="height: 32px"></div>

    <!-- Primary storyline (placeholder) -->
    <div class="lane primary-lane" style="height: {primaryHeight}px">
      <div class="lane-background"></div>
      <div class="lane-label">Primary</div>
    </div>

    {#each ['dialogue', 'music', 'effects'] as role}
      <div
        class="lane audio-lane"
        class:expanded={get(audioLaneManager).lanes.get(role)?.expanded}
        class:collapsed={!get(audioLaneManager).lanes.get(role)?.expanded}
        class:hidden={!get(audioLaneManager).lanes.get(role)?.visible}
        style="height: {getLaneHeight(role)}px; border-left-color: {getRoleColor(role)};"
      >
        <div class="lane-background"></div>

        {#if get(audioLaneManager).lanes.get(role)?.expanded}
          <!-- Expanded: show individual clips -->
          <div class="lane-clips">
            <!-- Would render individual clips here -->
            <div class="lane-empty">No clips</div>
          </div>
        {:else}
          <!-- Collapsed: show summary -->
          <div class="lane-summary">
            <div class="summary-waveform">
              <!-- Would show summary waveform -->
            </div>
            <span class="summary-text">{get(audioLaneManager).lanes.get(role)?.clipCount || 0} clips</span>
          </div>
        {/if}
      </div>
    {/each}
  </div>
</div>

<style>
  .audio-lanes {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-height: 200px;
    background: var(--bg-secondary);
    border-top: 1px solid var(--border-color);
    overflow: hidden;
  }

  .audio-lanes-sidebar {
    width: 120px;
    background: var(--bg-tertiary);
    border-right: 1px solid var(--border-color);
    flex-shrink: 0;
    display: flex;
    flex-direction: column;
  }

  .sidebar-header {
    padding: 8px 12px;
    font-weight: 600;
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.5px;
    color: var(--fg-muted);
    border-bottom: 1px solid var(--border-color);
  }

  .lane-role-header {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 4px 8px;
    border-bottom: 1px solid var(--border-color);
    min-height: 40px;
  }

  .role-controls {
    display: flex;
    gap: 4px;
  }

  .control-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 24px;
    height: 24px;
    border: none;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--fg-muted);
    font-size: 10px;
    cursor: pointer;
    transition: all var(--transition-fast);
  }

  .control-btn:hover {
    background: var(--bg-hover);
    color: var(--fg-primary);
  }

  .control-btn.active {
    background: var(--accent-blue);
    color: white;
  }

  .solo-btn.active {
    background: #ffcc00;
    color: #000;
  }

  .mute-btn.active {
    background: var(--accent-red);
    color: white;
  }

  .role-info {
    display: flex;
    align-items: center;
    gap: 6px;
    flex: 1;
    min-width: 0;
  }

  .role-color {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .role-details {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .role-name {
    font-size: 11px;
    font-weight: 500;
    color: var(--fg-primary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .role-count {
    font-size: 9px;
    color: var(--fg-muted);
  }

  .role-expand {
    display: flex;
    align-items: center;
  }

  .expand-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 20px;
    height: 20px;
    border: none;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--fg-muted);
    font-size: 8px;
    cursor: pointer;
    transition: transform var(--transition-fast);
  }

  .expand-btn:hover {
    background: var(--bg-hover);
    color: var(--fg-primary);
  }

  .expand-btn.expanded {
    transform: rotate(90deg);
  }

  .audio-lanes-divider {
    width: 1px;
    background: var(--border-color);
  }

  .audio-lanes-content {
    flex: 1;
    display: flex;
    flex-direction: column;
    overflow: auto;
  }

  .lane-ruler {
    background: #151518;
    border-bottom: 1px solid var(--border-color);
  }

  .lane {
    position: relative;
    border-left: 3px solid transparent;
    border-bottom: 1px solid var(--border-color);
    overflow: hidden;
  }

  .lane.primary-lane {
    background: #151518;
  }

  .lane.audio-lane {
    background: #121215;
  }

  .lane.expanded {
    /* Already handled by height */
  }

  .lane.collapsed {
    /* Already handled by height */
  }

  .lane.hidden {
    display: none;
  }

  .lane-background {
    position: absolute;
    inset: 0;
    background: linear-gradient(90deg, transparent 50%, rgba(255,255,255,0.02) 50%);
    background-size: 20px 100%;
  }

  .lane-label {
    position: absolute;
    left: 8px;
    top: 50%;
    transform: translateY(-50%);
    font-size: 11px;
    font-weight: 500;
    color: var(--fg-muted);
    pointer-events: none;
  }

  .lane-clips {
    position: absolute;
    inset: 0;
    padding: 4px;
    overflow: hidden;
  }

  .lane-empty {
    display: flex;
    align-items: center;
    justify-content: center;
    height: 100%;
    color: var(--fg-muted);
    font-size: 11px;
  }

  .lane-summary {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    height: 100%;
    padding: 0 12px;
    color: var(--fg-muted);
    font-size: 10px;
  }

  .summary-waveform {
    width: 60px;
    height: 16px;
    background: var(--bg-tertiary);
    border-radius: 2px;
  }

  .summary-text {
    font-size: 10px;
    color: var(--fg-muted);
  }
</style>