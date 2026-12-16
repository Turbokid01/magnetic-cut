<script lang="ts">
  export let info: any = {
    name: '',
    duration: 0,
    mediaPath: '',
    frameRate: 30,
    resolution: '1920x1080',
    codec: '',
    fileSize: 0,
    createdDate: '',
    modifiedDate: '',
  };

  function formatBytes(bytes: number): string {
    if (bytes >= 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024 * 1024)).toFixed(2)} GB`;
    if (bytes >= 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
    if (bytes >= 1024) return `${(bytes / 1024).toFixed(2)} KB`;
    return `${bytes} bytes`;
  }
</script>

<div class="inspector-section">
  <section class="inspector-group">
    <header class="group-header">
      <span class="group-title">Clip Info</span>
    </header>
    <div class="group-content">
      <div class="info-grid">
        <div class="info-line">
          <span class="info-label">Name</span>
          <span class="info-value">{info.name || '—'}</span>
        </div>
        <div class="info-line">
          <span class="info-label">Duration</span>
          <span class="info-value">{info.duration} frames ({formatTimecode(info.duration, info.frameRate)})</span>
        </div>
        <div class="info-line">
          <span class="info-label">Path</span>
          <span class="info-value" title={info.mediaPath}>{info.mediaPath || '—'}</span>
        </div>
        <div class="info-line">
          <span class="info-label">Frame Rate</span>
          <span class="info-value">{info.frameRate} fps</span>
        </div>
        <div class="info-line">
          <span class="info-label">Resolution</span>
          <span class="info-value">{info.resolution}</span>
        </div>
        <div class="info-line">
          <span class="info-label">Codec</span>
          <span class="info-value">{info.codec || '—'}</span>
        </div>
        <div class="info-line">
          <span class="info-label">File Size</span>
          <span class="info-value">{formatBytes(info.fileSize)}</span>
        </div>
        <div class="info-line">
          <span class="info-label">Created</span>
          <span class="info-value">{info.createdDate || '—'}</span>
        </div>
        <div class="info-line">
          <span class="info-label">Modified</span>
          <span class="info-value">{info.modifiedDate || '—'}</span>
        </div>
      </div>
    </div>
  </section>
</div>

<style>
  .info-grid {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .info-line {
    display: flex;
    justify-content: space-between;
    padding: 4px 0;
    border-bottom: 1px solid var(--border-color);
  }

  .info-line:last-child {
    border-bottom: none;
  }

  .info-label {
    font-size: 11px;
    color: var(--fg-muted);
    text-transform: uppercase;
    letter-spacing: 0.5px;
    min-width: 100px;
  }

  .info-value {
    font-size: 11px;
    font-weight: 500;
    color: var(--fg-primary);
    text-align: right;
    word-break: break-all;
    max-width: 180px;
  }
</style>