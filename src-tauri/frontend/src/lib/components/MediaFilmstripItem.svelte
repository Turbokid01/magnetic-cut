<script lang="ts">
  import { formatTimecode, timecodeToFrame } from '$lib/utils/timecode';

  export let media: any;
  export let selected = false;
  export let inPoint: number | null = null;
  export let outPoint: number | null = null;

  let hoverFrame = 0;
  let showMarkers = false;

  function getThumbnail() {
    // Would return actual thumbnail URL
    return `data:image/svg+xml,<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 160 90"><rect fill="%232d2d32" width="160" height="90"/><text x="50%" y="50%" dominant-baseline="middle" text-anchor="middle" fill="%23666" font-family="system-ui" font-size="12">${media.name}</text></svg>`;
  }

  function handleClick(event: MouseEvent) {
    event.stopPropagation();
    // Selection handled by parent
  }

  function handleMouseMove(event: MouseEvent) {
    const rect = (event.currentTarget as HTMLElement).getBoundingClientRect();
    const x = event.clientX - rect.left;
    const percent = x / rect.width;
    hoverFrame = Math.round(percent * media.duration);
  }

  function handleMouseLeave() {
    hoverFrame = 0;
  }

  function formatDuration(frames: number): string {
    const seconds = frames / 30;
    const mins = Math.floor(seconds / 60);
    const secs = Math.floor(seconds % 60);
    return `${mins}:${secs.toString().padStart(2, '0')}`;
  }

  function isInRange(frame: number): boolean {
    if (inPoint === null || outPoint === null) return false;
    return frame >= inPoint && frame <= outPoint;
  }
</script>

<div
  class="media-item filmstrip-item {selected ? 'selected' : ''}"
  on:click={handleClick}
  on:mousemove={handleMouseMove}
  on:mouseleave={handleMouseLeave}
>
  <div class="filmstrip-thumbnail">
    <img src={getThumbnail()} alt={media.name} />
    {#if hoverFrame > 0}
      <div class="scrub-indicator" style="left: {hoverFrame / media.duration * 100}%"></div>
    {/if}
    {#if showMarkers && inPoint !== null && outPoint !== null}
      <div class="range-indicator" style="left: {inPoint / media.duration * 100}%; width: {(outPoint - inPoint) / media.duration * 100}%"></div>
    {/if}
  </div>

  <div class="filmstrip-info">
    <div class="filmstrip-header">
      <span class="filmstrip-name">{media.name}</span>
      <span class="filmstrip-duration">{formatDuration(media.duration)}</span>
    </div>
    <div class="filmstrip-meta">
      <span class="filmstrip-type">{media.mediaType}</span>
      <span class="filmstrip-resolution">{media.metadata?.resolution?.width || '?'}x{media.metadata?.resolution?.height || '?'}</span>
    </div>
  </div>

  {#if inPoint !== null && outPoint !== null}
    <div class="in-out-markers">
      <span class="marker marker-in">In {formatTimecode(inPoint, 30)}</span>
      <span class="marker marker-out">Out {formatTimecode(outPoint, 30)}</span>
    </div>
  {/if}
</div>

<style>
  .filmstrip-item {
    display: flex;
    flex-direction: column;
    background: var(--bg-secondary);
    border: 1px solid var(--border-color);
    border-radius: var(--radius-sm);
    overflow: hidden;
    transition: all var(--transition-fast);
    min-width: 0;
  }

  .filmstrip-item:hover {
    border-color: var(--fg-muted);
    transform: translateY(-2px);
    box-shadow: var(--shadow-md);
  }

  .filmstrip-item.selected {
    border-color: var(--accent-blue);
    box-shadow: 0 0 0 2px rgba(0, 122, 255, 0.3);
  }

  .filmstrip-thumbnail {
    position: relative;
    aspect-ratio: 16/9;
    background: var(--bg-tertiary);
    overflow: hidden;
  }

  .filmstrip-thumbnail img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .scrub-indicator {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 2px;
    background: var(--accent-blue);
    pointer-events: none;
    z-index: 10;
  }

  .range-indicator {
    position: absolute;
    top: 0;
    bottom: 0;
    background: rgba(0, 122, 255, 0.2);
    pointer-events: none;
    z-index: 5;
  }

  .filmstrip-info {
    padding: 8px;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .filmstrip-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }

  .filmstrip-name {
    font-size: 12px;
    font-weight: 500;
    color: var(--fg-primary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .filmstrip-duration {
    font-size: 11px;
    font-family: var(--font-mono);
    color: var(--fg-secondary);
  }

  .filmstrip-meta {
    display: flex;
    gap: 8px;
    font-size: 10px;
    color: var(--fg-muted);
  }
</style>