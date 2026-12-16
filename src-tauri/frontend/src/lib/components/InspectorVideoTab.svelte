<script lang="ts">
  export let video: any = {
    transform: { x: 0, y: 0, rotation: 0, scaleX: 1, scaleY: 1, anchorX: 0.5, anchorY: 0.5 },
    crop: { left: 0, right: 0, top: 0, bottom: 0 },
    opacity: 1,
    blendMode: 'normal',
    colorCorrection: { exposure: 0, contrast: 0, saturation: 1, temperature: 0, tint: 0, highlights: 0, shadows: 0, whites: 0, blacks: 0, vibrance: 0 },
  };

  const blendModes = [
    'normal', 'multiply', 'screen', 'overlay', 'darken', 'lighten',
    'colorDodge', 'colorBurn', 'hardLight', 'softLight', 'difference',
    'exclusion', 'hue', 'saturation', 'color', 'luminosity'
  ];

  function updateTransform(key: string, value: number) {
    // Would update store
  }

  function updateCrop(key: string, value: number) {
    // Would update store
  }

  function updateCC(key: string, value: number) {
    // Would update store
  }
</script>

<div class="inspector-section">
  <section class="inspector-group">
    <header class="group-header">
      <span class="group-title">Transform</span>
      <button class="group-toggle">▼</button>
    </header>
    <div class="group-content">
      <div class="vector-control">
        <label>Position</label>
        <div class="vector-inputs">
          <input type="number" class="vector-input" placeholder="X" bind:value={video.transform.x} on:input={() => updateTransform('x', video.transform.x)} />
          <input type="number" class="vector-input" placeholder="Y" bind:value={video.transform.y} on:input={() => updateTransform('y', video.transform.y)} />
        </div>
      </div>
      <div class="slider-control">
        <label>Rotation</label>
        <input type="range" class="slider" min="-360" max="360" step="0.1" bind:value={video.transform.rotation} on:input={() => updateTransform('rotation', video.transform.rotation)} />
        <span class="slider-value">{video.transform.rotation.toFixed(1)}°</span>
      </div>
      <div class="vector-control">
        <label>Scale</label>
        <div class="vector-inputs">
          <input type="number" class="vector-input" placeholder="X" bind:value={video.transform.scaleX} on:input={() => updateTransform('scaleX', video.transform.scaleX)} />
          <input type="number" class="vector-input" placeholder="Y" bind:value={video.transform.scaleY} on:input={() => updateTransform('scaleY', video.transform.scaleY)} />
        </div>
      </div>
      <div class="vector-control">
        <label>Anchor</label>
        <div class="vector-inputs">
          <input type="number" class="vector-input" placeholder="X" min="0" max="1" step="0.01" bind:value={video.transform.anchorX} on:input={() => updateTransform('anchorX', video.transform.anchorX)} />
          <input type="number" class="vector-input" placeholder="Y" min="0" max="1" step="0.01" bind:value={video.transform.anchorY} on:input={() => updateTransform('anchorY', video.transform.anchorY)} />
        </div>
      </div>
    </div>
  </section>

  <section class="inspector-group">
    <header class="group-header">
      <span class="group-title">Crop</span>
      <button class="group-toggle">▼</button>
    </header>
    <div class="group-content">
      <div class="slider-control">
        <label>Left</label>
        <input type="range" class="slider" min="0" max="1" step="0.01" bind:value={video.crop.left} on:input={() => updateCrop('left', video.crop.left)} />
        <span class="slider-value">{(video.crop.left * 100).toFixed(1)}%</span>
      </div>
      <div class="slider-control">
        <label>Right</label>
        <input type="range" class="slider" min="0" max="1" step="0.01" bind:value={video.crop.right} on:input={() => updateCrop('right', video.crop.right)} />
        <span class="slider-value">{(video.crop.right * 100).toFixed(1)}%</span>
      </div>
      <div class="slider-control">
        <label>Top</label>
        <input type="range" class="slider" min="0" max="1" step="0.01" bind:value={video.crop.top} on:input={() => updateCrop('top', video.crop.top)} />
        <span class="slider-value">{(video.crop.top * 100).toFixed(1)}%</span>
      </div>
      <div class="slider-control">
        <label>Bottom</label>
        <input type="range" class="slider" min="0" max="1" step="0.01" bind:value={video.crop.bottom} on:input={() => updateCrop('bottom', video.crop.bottom)} />
        <span class="slider-value">{(video.crop.bottom * 100).toFixed(1)}%</span>
      </div>
    </div>
  </section>

  <section class="inspector-group">
    <header class="group-header">
      <span class="group-title">Composite</span>
      <button class="group-toggle">▼</button>
    </header>
    <div class="group-content">
      <div class="slider-control">
        <label>Opacity</label>
        <input type="range" class="slider" min="0" max="1" step="0.01" bind:value={video.opacity} />
        <span class="slider-value">{(video.opacity * 100).toFixed(0)}%</span>
      </div>
      <div class="dropdown-control">
        <label>Blend Mode</label>
        <select bind:value={video.blendMode}>
          <option value="normal">Normal</option>
          <option value="multiply">Multiply</option>
          <option value="screen">Screen</option>
          <option value="overlay">Overlay</option>
          <option value="darken">Darken</option>
          <option value="lighten">Lighten</option>
          <option value="colorDodge">Color Dodge</option>
          <option value="colorBurn">Color Burn</option>
          <option value="hardLight">Hard Light</option>
          <option value="softLight">Soft Light</option>
          <option value="difference">Difference</option>
          <option value="exclusion">Exclusion</option>
          <option value="hue">Hue</option>
          <option value="saturation">Saturation</option>
          <option value="color">Color</option>
          <option value="luminosity">Luminosity</option>
        </select>
      </div>
    </div>
  </section>

  <section class="inspector-group">
    <header class="group-header">
      <span class="group-title">Color Correction</span>
      <button class="group-toggle">▼</button>
    </header>
    <div class="group-content">
      {#each [
        { key: 'exposure', label: 'Exposure', min: -5, max: 5 },
        { key: 'contrast', label: 'Contrast', min: -100, max: 100 },
        { key: 'saturation', label: 'Saturation', min: 0, max: 2 },
        { key: 'temperature', label: 'Temperature', min: -100, max: 100 },
        { key: 'tint', label: 'Tint', min: -100, max: 100 },
        { key: 'highlights', label: 'Highlights', min: -100, max: 100 },
        { key: 'shadows', label: 'Shadows', min: -100, max: 100 },
        { key: 'whites', label: 'Whites', min: -100, max: 100 },
        { key: 'blacks', label: 'Blacks', min: -100, max: 100 },
        { key: 'vibrance', label: 'Vibrance', min: -100, max: 100 },
      ] as { key: string; label: string; min: number; max: number }[]}
        <div class="slider-control">
          <label>{@.label}</label>
          <input type="range" class="slider" min={@.min} max={@.max} step="0.1" bind:value={video.colorCorrection[@.key]} />
          <span class="slider-value">{video.colorCorrection[@.key].toFixed(1)}</span>
        </div>
      {/each}
    </div>
  </section>
</div>

<style>
  .inspector-group {
    margin-bottom: 12px;
  }

  .group-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 4px 0;
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.5px;
    color: var(--fg-muted);
    cursor: pointer;
    user-select: none;
  }

  .group-toggle {
    background: none;
    border: none;
    color: var(--fg-muted);
    cursor: pointer;
    padding: 0;
    font-size: 10px;
  }

  .group-content {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .slider-control {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .slider-control label {
    min-width: 80px;
    font-size: 11px;
    color: var(--fg-secondary);
  }

  .slider {
    flex: 1;
    height: 4px;
    -webkit-appearance: none;
    appearance: none;
    background: var(--bg-tertiary);
    border-radius: 2px;
    cursor: pointer;
  }

  .slider::-webkit-slider-thumb {
    -webkit-appearance: none;
    appearance: none;
    width: 14px;
    height: 14px;
    border-radius: 50%;
    background: var(--accent-blue);
    margin-top: -5px;
  }

  .slider-value {
    min-width: 50px;
    text-align: right;
    font-size: 11px;
    font-family: var(--font-mono);
    color: var(--fg-primary);
  }

  .vector-control {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .vector-control label {
    font-size: 11px;
    color: var(--fg-secondary);
  }

  .vector-inputs {
    display: flex;
    gap: 8px;
  }

  .vector-input {
    flex: 1;
    padding: 4px 8px;
    border: 1px solid var(--border-color);
    border-radius: var(--radius-sm);
    background: var(--bg-primary);
    color: var(--fg-primary);
    font-size: 11px;
    font-family: var(--font-mono);
  }

  .dropdown-control {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .dropdown-control label {
    min-width: 80px;
    font-size: 11px;
    color: var(--fg-secondary);
  }

  .dropdown-control select {
    flex: 1;
    padding: 4px 8px;
    border: 1px solid var(--border-color);
    border-radius: var(--radius-sm);
    background: var(--bg-primary);
    color: var(--fg-primary);
    font-size: 11px;
  }
</style>