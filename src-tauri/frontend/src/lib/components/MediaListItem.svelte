<script lang="ts">
  import { formatTimecode } from '$lib/utils/timecode';

  export let media: any;
  export let selected = false;

  function getTypeIcon(type: string) {
    switch (type) {
      case 'video': return '🎬';
      case 'audio': return '🎵';
      case 'image': return '🖼️';
      default: return '📄';
    }
  }

  function formatDuration(frames: number): string {
    return formatTimecode(frames, 30);
  }
</script>

<div class="media-list-item {selected ? 'selected' : ''}" role="row" aria-selected={selected}>
  <span class="list-type-icon">{getTypeIcon(media.mediaType)}</span>
  <div class="list-info">
    <span class="list-name">{media.name}</span>
    <span class="list-meta">
      {media.metadata?.resolution?.width || '?'}x{media.metadata?.resolution?.height || '?'} • {media.duration} frames
    </span>
  </div>
  <span class="list-duration">{formatDuration(media.duration)}</span>
  <span class="list-type-badge">{media.mediaType}</span>
</div>

<style>
  .media-list-item {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 8px 12px;
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
    background: var(--bg-secondary);
    transition: all var(--transition-fast);
    cursor: pointer;
  }

  .media-list-item:hover {
    background: var(--bg-hover);
    border-color: var(--border-color);
  }

  .media-list-item.selected {
    background: var(--bg-hover);
    border-color: var(--accent-blue);
  }

  .list-type-icon {
    font-size: 16px;
    width: 24px;
    text-align: center;
  }

  .list-info {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .list-name {
    font-size: 12px;
    font-weight: 500;
    color: var(--fg-primary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .list-meta {
    font-size: 10px;
    color: var(--fg-muted);
  }

  .list-duration {
    font-size: 11px;
    font-family: var(--font-mono);
    color: var(--fg-secondary);
    white-space: nowrap;
  }

  .list-type-badge {
    font-size: 9px;
    padding: 1px 6px;
    border-radius: 3px;
    background: var(--bg-tertiary);
    color: var(--fg-muted);
    text-transform: uppercase;
    font-weight: 500;
  }
</style>