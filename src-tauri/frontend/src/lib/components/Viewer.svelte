<script lang="ts">
  import { viewerStore } from '$lib/stores';
  import { timelineStore } from '$lib/stores/timeline';
  import { playbackStore } from '$lib/stores/playback';
  import { formatTimecode } from '$lib/utils/timecode';
  import { onMount, onDestroy } from 'svelte';

  let viewerWidth = 0;
  let viewerHeight = 0;
  let videoElement: HTMLVideoElement | null = null;
  let canvasElement: HTMLCanvasElement | null = null;
  let canvasContext: CanvasRenderingContext2D | null = null;

  let showScopes = $derived.by(() => {
    let scopes = false;
    viewerStore.subscribe(s => scopes = s.scopes.waveformEnabled || s.scopes.vectorscopeEnabled || s.scopes.histogramEnabled)();
    return scopes;
  });

  function formatTimecode(frame: number): string {
    return formatTimecode(frame, 30);
  }

  function togglePlayPause() {
    playbackStore.togglePlayPause();
  }

  function handleVideoLoad() {
    if (videoElement) {
      // Video loaded
    }
  }

  function handleTimeUpdate() {
    if (videoElement) {
      const frame = Math.round(videoElement.currentTime * 30);
      timelineStore.setPlayhead(frame);
    }
  }

  function handleVideoEnded() {
    if (videoElement) {
      // Loop or stop
    }
  }
</script>

<div class="viewer" bind:clientWidth={viewerWidth} bind:clientHeight={viewerHeight}>
  <!-- Video Canvas/Element -->
  <div class="viewer-stage">
    <canvas
      bind:this={canvasElement}
      class="viewer-canvas"
      width={viewerWidth}
      height={viewerHeight - (showScopes ? 150 : 0) - 80}
    ></canvas>
    <video
      bind:this={videoElement}
      class="viewer-video"
      on:loadeddata={handleVideoLoad}
      on:timeupdate={handleTimeUpdate}
      on:ended={handleVideoEnded}
      style="display: none;"
    ></video>

    <!-- Overlays -->
    <div class="viewer-overlays">
      {#if $viewerStore.showTimecode}
        <div class="overlay-timecode" style="--position: #{$viewerStore.timecodePosition}">
          <span class="timecode">{formatTimecode($playbackStore.currentFrame)}</span>
        </div>
      {/if}

      {#if $viewerStore.showSafeZones}
        <div class="overlay-safe-zones" data-type="{$viewerStore.safeZoneType}"></div>
      {/if}

      {#if $viewerStore.showGuides}
        <div class="overlay-guides" data-type="{$viewerStore.guideType}"></div>
      {/if}

      {#if $viewerStore.showFocusPeaking}
        <div class="overlay-focus-peaking"></div>
      {/if}

      {#if $viewerStore.showZebra}
        <div class="overlay-zebra" data-threshold="{$viewerStore.zebraThreshold}"></div>
      {/if}
    </div>
  </div>

  <!-- Bottom Bar -->
  <div class="viewer-bottom-bar">
    <div class="viewer-transport">
      <button class="transport-btn" on:click={togglePlayPause} aria-label={$playbackStore.isPlaying ? 'Pause' : 'Play'}>
        <span>{$playbackStore.isPlaying ? '⏸' : '▶'}</span>
      </button>
      <button class="transport-btn" on:click={() => playbackStore.shuttleJ()} aria-label="Reverse (J)">◀</button>
      <button class="transport-btn" on:click={() => playbackStore.shuttleKTap()} aria-label="Pause (K)">■</button>
      <button class="transport-btn" on:click={() => playbackStore.shuttleL()} aria-label="Forward (L)">▶</button>

      <div class="viewer-timecode">
        <span class="timecode-current">{formatTimecode($playbackStore.currentFrame)}</span>
        <span>/</span>
        <span class="timecode-duration">{formatTimecode($playbackStore.duration)}</span>
      </div>

      <div class="viewer-speed">
        {$playbackStore.isPlaying ? ($playbackStore.speed >= 1 ? `▶ ${$playbackStore.speed.toFixed(0)}x` : `▶ 1/${(1/$playbackStore.speed).toFixed(0)}x`) : '⏸'}
      </div>

      <button class="transport-btn loop-btn" on:click={() => playbackStore.setLoop(!$playbackStore.loopEnabled)} class:active={$playbackStore.loopEnabled}>
        🔁
      </button>
    </div>

    <div class="viewer-scopes-toggle">
      <button class="scope-btn" class:active={$viewerStore.scopes.waveformEnabled} on:click={() => viewerStore.toggleScope('waveform')}>
        📈 Waveform
      </button>
      <button class="scope-btn" class:active={$viewerStore.scopes.vectorscopeEnabled} on:click={() => viewerStore.toggleScope('vectorscope')}>
        🎯 Vectorscope
      </button>
      <button class="scope-btn" class:active={$viewerStore.scopes.histogramEnabled} on:click={() => viewerStore.toggleScope('histogram')}>
        📊 Histogram
      </button>
    </div>
  </div>

  <!-- Scopes -->
  {#if showScopes}
    <div class="viewer-scopes">
      {#if $viewerStore.scopes.waveformEnabled}
        <div class="scope-panel waveform-scope">
          <div class="scope-header">
            <span>Waveform ({$viewerStore.scopes.waveformMode})</span>
            <select bind:value={$viewerStore.scopes.waveformMode} class="scope-mode-select">
              <option value="luma">Luma</option>
              <option value="rgbParade">RGB Parade</option>
              <option value="yCbCrParade">YCbCr Parade</option>
              <option value="rgbOverlay">RGB Overlay</option>
            </select>
          </div>
          <canvas class="scope-canvas"></canvas>
        </div>
      {/if}

      {#if $viewerStore.scopes.vectorscopeEnabled}
        <div class="scope-panel vectorscope-scope">
          <div class="scope-header">
            <span>Vectorscope ({$viewerStore.scopes.vectorscopeMode})</span>
            <select bind:value={$viewerStore.scopes.vectorscopeMode} class="scope-mode-select">
              <option value="yuv">YUV</option>
              <option value="yCbCr">YCbCr</option>
            </select>
          </div>
          <canvas class="scope-canvas"></canvas>
        </div>
      {/if}

      {#if $viewerStore.scopes.histogramEnabled}
        <div class="scope-panel histogram-scope">
          <div class="scope-header">
            <span>Histogram ({$viewerStore.scopes.histogramMode})</span>
            <select bind:value={$viewerStore.scopes.histogramMode} class="scope-mode-select">
              <option value="rgb">RGB</option>
              <option value="luma">Luma</option>
              <option value="rgbOverlay">RGB Overlay</option>
            </select>
          </div>
          <canvas class="scope-canvas"></canvas>
        </div>
      {/if}
    </div>
  {/if}
</div>

<style>
  .viewer {
    display: flex;
    flex-direction: column;
    height: 100%;
    background: #000;
    overflow: hidden;
  }

  .viewer-stage {
    flex: 1;
    position: relative;
    background: #000;
    overflow: hidden;
  }

  .viewer-canvas,
  .viewer-video {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }

  .viewer-overlays {
    position: absolute;
    inset: 0;
    pointer-events: none;
    z-index: 10;
  }

  .overlay-timecode {
    position: absolute;
    padding: 4px 8px;
    background: rgba(0, 0, 0, 0.6);
    border-radius: var(--radius-sm);
    font-family: var(--font-mono);
    font-size: 14px;
    font-variant-numeric: tabular-nums;
    color: white;
    z-index: 20;
  }

  .overlay-timecode[style*="TopLeft"] { top: 8px; left: 8px; }
  .overlay-timecode[style*="TopCenter"] { top: 8px; left: 50%; transform: translateX(-50%); }
  .overlay-timecode[style*="TopRight"] { top: 8px; right: 8px; }
  .overlay-timecode[style*="BottomLeft"] { bottom: 8px; left: 8px; }
  .overlay-timecode[style*="BottomCenter"] { bottom: 8px; left: 50%; transform: translateX(-50%); }
  .overlay-timecode[style*="BottomRight"] { bottom: 8px; right: 8px; }

  .overlay-safe-zones {
    position: absolute;
    inset: 0;
    pointer-events: none;
  }

  .overlay-safe-zones::before {
    content: '';
    position: absolute;
    top: 5%; left: 5%; right: 5%; bottom: 5%;
    border: 2px dashed rgba(255, 255, 0, 0.8);
    pointer-events: none;
  }

  .overlay-safe-zones::after {
    content: '';
    position: absolute;
    top: 2.5%; left: 2.5%; right: 2.5%; bottom: 2.5%;
    border: 1px dashed rgba(255, 0, 0, 0.6);
    pointer-events: none;
  }

  .overlay-guides {
    position: absolute;
    inset: 0;
    pointer-events: none;
  }

  .overlay-guides::before,
  .overlay-guides::after {
    content: '';
    position: absolute;
    background: rgba(255, 255, 255, 0.3);
    pointer-events: none;
  }

  .overlay-guides::before {
    left: 33.33%; right: 66.66%; top: 0; bottom: 0;
  }

  .overlay-guides::after {
    top: 33.33%; bottom: 66.66%; left: 0; right: 0;
  }

  .overlay-focus-peaking {
    position: absolute;
    inset: 0;
    mix-blend-mode: overlay;
    pointer-events: none;
  }

  .overlay-zebra {
    position: absolute;
    inset: 0;
    background: repeating-linear-gradient(
      45deg,
      rgba(255, 255, 0, 0.3),
      rgba(255, 255, 0, 0.3) 10px,
      transparent 10px,
      transparent 20px
    );
    pointer-events: none;
  }

  .viewer-bottom-bar {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 8px 16px;
    background: var(--bg-tertiary);
    border-top: 1px solid var(--border-color);
    flex-wrap: wrap;
    gap: 8px;
  }

  .viewer-transport {
    display: flex;
    align-items: center;
    gap: 4px;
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

  .viewer-timecode {
    display: flex;
    align-items: center;
    gap: 4px;
    margin: 0 16px;
    padding: 0 12px;
    background: rgba(0, 0, 0, 0.6);
    border-radius: var(--radius-sm);
    border: 1px solid var(--border-color);
  }

  .timecode-current {
    font-family: var(--font-mono);
    font-size: 12px;
    font-variant-numeric: tabular-nums;
    color: var(--accent-green);
  }

  .timecode-duration {
    font-family: var(--font-mono);
    font-size: 12px;
    font-variant-numeric: tabular-nums;
    color: var(--fg-secondary);
  }

  .viewer-speed {
    display: flex;
    align-items: center;
    justify-content: center;
    min-width: 70px;
    padding: 0 12px;
    font-size: 11px;
    font-weight: 600;
    font-family: var(--font-mono);
    color: var(--accent-orange);
    background: rgba(0, 0, 0, 0.4);
    border-radius: var(--radius-sm);
    border: 1px solid var(--border-color);
  }

  .loop-btn.active {
    background: var(--accent-green);
    color: white;
  }

  .viewer-scopes-toggle {
    display: flex;
    gap: 4px;
  }

  .scope-btn {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 4px 10px;
    border: 1px solid var(--border-color);
    border-radius: var(--radius-sm);
    background: var(--bg-secondary);
    color: var(--fg-secondary);
    font-size: 11px;
    cursor: pointer;
    transition: all var(--transition-fast);
  }

  .scope-btn:hover {
    background: var(--bg-hover);
    color: var(--fg-primary);
  }

  .scope-btn.active {
    background: var(--accent-blue);
    border-color: var(--accent-blue);
    color: white;
  }

  /* Scopes */
  .viewer-scopes {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    height: 150px;
    background: #000;
    border-top: 1px solid #333;
  }

  .scope-panel {
    display: flex;
    flex-direction: column;
    background: #000;
    border-right: 1px solid #333;
  }

  .scope-panel:last-child {
    border-right: none;
  }

  .scope-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 4px 8px;
    background: #111;
    border-bottom: 1px solid #333;
    font-size: 11px;
    color: #888;
  }

  .scope-mode-select {
    padding: 2px 6px;
    border: 1px solid #444;
    border-radius: 3px;
    background: #222;
    color: #ccc;
    font-size: 10px;
  }

  .scope-canvas {
    flex: 1;
    width: 100%;
    height: 100%;
  }
</style>