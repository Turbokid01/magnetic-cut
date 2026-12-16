<script lang="ts">
  export let metadata: any = {
    camera: {
      make: '', model: '', lens: '',
      iso: 0, aperture: 0, shutterSpeed: '',
      focalLength: 0, whiteBalance: '', colorSpace: ''
    },
    audio: {
      sampleRate: 48000, channels: 2, bitDepth: 24,
      codec: '', bitRate: 0
    },
    gps: null,
    custom: {}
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
      <span class="group-title">Camera</span>
    </header>
    <div class="group-content">
      <div class="info-grid">
        <div class="info-line">
          <span class="info-label">Make</span>
          <span class="info-value">{metadata.camera.make || '—'}</span>
        </div>
        <div class="info-line">
          <span class="info-label">Model</span>
          <span class="info-value">{metadata.camera.model || '—'}</span>
        </div>
        <div class="info-line">
          <span class="info-label">Lens</span>
          <span class="info-value">{metadata.camera.lens || '—'}</span>
        </div>
        <div class="info-line">
          <span class="info-label">ISO</span>
          <span class="info-value">{metadata.camera.iso || '—'}</span>
        </div>
        <div class="info-line">
          <span class="info-label">Aperture</span>
          <span class="info-value">f/{metadata.camera.aperture || '—'}</span>
        </div>
        <div class="info-line">
          <span class="info-label">Shutter</span>
          <span class="info-value">{metadata.camera.shutterSpeed || '—'}</span>
        </div>
        <div class="info-line">
          <span class="info-label">Focal Length</span>
          <span class="info-value">{metadata.camera.focalLength} mm</span>
        </div>
        <div class="info-line">
          <span class="info-label">White Balance</span>
          <span class="info-value">{metadata.camera.whiteBalance || '—'}</span>
        </div>
        <div class="info-line">
          <span class="info-label">Color Space</span>
          <span class="info-value">{metadata.camera.colorSpace || '—'}</span>
        </div>
      </div>
    </div>
  </section>

  <section class="inspector-group">
    <header class="group-header">
      <span class="group-title">Audio</span>
    </header>
    <div class="group-content">
      <div class="info-grid">
        <div class="info-line">
          <span class="info-label">Sample Rate</span>
          <span class="info-value">{metadata.audio.sampleRate} Hz</span>
        </div>
        <div class="info-line">
          <span class="info-label">Channels</span>
          <span class="info-value">{metadata.audio.channels}</span>
        </div>
        <div class="info-line">
          <span class="info-label">Bit Depth</span>
          <span class="info-value">{metadata.audio.bitDepth} bit</span>
        </div>
        <div class="info-line">
          <span class="info-label">Codec</span>
          <span class="info-value">{metadata.audio.codec || '—'}</span>
        </div>
        <div class="info-line">
          <span class="info-label">Bit Rate</span>
          <span class="info-value">{formatBytes(metadata.audio.bitRate)}/s</span>
        </div>
      </div>
    </div>
  </section>

  {#if metadata.gps}
    <section class="inspector-group">
      <header class="group-header">
        <span class="group-title">GPS</span>
      </header>
      <div class="group-content">
        <div class="info-grid">
          <div class="info-line">
            <span class="info-label">Latitude</span>
            <span class="info-value">{metadata.gps.latitude}</span>
          </div>
          <div class="info-line">
            <span class="info-label">Longitude</span>
            <span class="info-value">{metadata.gps.longitude}</span>
          </div>
          <div class="info-line">
            <span class="info-label">Altitude</span>
            <span class="info-value">{metadata.gps.altitude} m</span>
          </div>
        </div>
      </div>
    </section>
  {/if}

  {#if Object.keys(metadata.custom).length > 0}
    <section class="inspector-group">
      <header class="group-header">
        <span class="group-title">Custom</span>
      </header>
      <div class="group-content">
        <div class="info-grid">
          {#each Object.entries(metadata.custom) as [key, value]}
            <div class="info-line">
              <span class="info-label">{key}</span>
              <span class="info-value">{value}</span>
            </div>
          {/each}
        </div>
      </div>
    </section>
  {/if}
</div>

<style>
  .info-grid {
    display: flex;
    flex-direction: column;
    gap: 4px;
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
    min-width: 120px;
  }

  .info-value {
    font-size: 11px;
    font-weight: 500;
    color: var(--fg-primary);
    text-align: right;
    word-break: break-all;
  }
</style>