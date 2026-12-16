<script lang="ts">
  import { formatTimecode } from '$lib/utils/timecode';

  export let media: any;
  export let selected = false;

  function getThumbnail() {
    return `data:image/svg+xml,<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 160 90"><rect fill="%232d2d32" width="160" height="90"/><text x="50%" y="50%" dominant-baseline="middle" text-anchor="middle" fill="%23666" font-family="system-ui" font-size="12">{media.name}</text></svg>`;
  }

  function formatDuration(frames: number): string {
    const seconds = frames / 30;
    const mins = Math.floor(seconds / 60);
    const secs = Math.floor(seconds % 60);
    return `${mins}:${secs.toString().padStart(2, '0')}`;
  }
</script>

<div class="media-grid-item {selected ? 'selected' : ''}" role="button" tabindex="0">
  <div class="grid-thumbnail">
    <img src={getThumbnail()} alt={media.name} />
    <div class="grid-duration">{formatDuration(media.duration)}</div>
  </div>
  <div class="grid-info">
    <span class="grid-name">{media.name}</span>
    <span class="grid-meta">{formatDuration(media.duration)}</span>
  </div>
</div>

<style>
  .media-grid-item {
    display: flex;
    flex-direction: column;
    background: var(--bg-secondary);
    border: 1px solid var(--border-color);
    border-radius: var(--radius-sm);
    overflow: hidden;
    transition: all var(--transition-fast);
    cursor: pointer;
  }

  .media-grid-item:hover {
    border-color: var(--fg-muted);
    transform: translateY(-2px);
    box-shadow: var(--shadow-md);
  }

  .media-grid-item.selected {
    border-color: var(--accent-blue);
    box-shadow: 0 0 0 2px rgba(0, 122, 255, 0.3);
  }

  .grid-thumbnail {
    aspect-ratio: 16/9;
    background: var(--bg-tertiary);
    position: relative;
    overflow: hidden;
  }

  .grid-thumbnail img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .grid-duration {
    position: absolute;
    bottom: 4px;
    right: 4px;
    padding: 2px 6px;
    background: rgba(0, 0, 0, 0.7);
    border-radius: 3px;
    font-size: 10px;
    font-family: var(--font-mono);
    color: white;
  }

  .grid-info {
    padding: 8px;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .grid-name {
    font-size: 11px;
    font-weight: 500;
    color: var(--fg-primary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .grid-meta {
    font-size: 10px;
    color: var(--fg-muted);
  }
</style>