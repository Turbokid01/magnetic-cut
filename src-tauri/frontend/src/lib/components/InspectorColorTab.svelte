<script lang="ts">
  export let color: any = {
    wheels: {
      lift: { hue: 0, saturation: 0, luma: 0 },
      gamma: { hue: 0, saturation: 0, luma: 0 },
      gain: { hue: 0, saturation: 0, luma: 0 },
      offset: { hue: 0, saturation: 0, luma: 0 },
    },
    curves: {
      rgb: { points: [{x:0,y:0},{x:1,y:1}], interpolation: 'smooth' },
      red: { points: [{x:0,y:0},{x:1,y:1}], interpolation: 'smooth' },
      green: { points: [{x:0,y:0},{x:1,y:1}], interpolation: 'smooth' },
      blue: { points: [{x:0,y:0},{x:1,y:1}], interpolation: 'smooth' },
      hueVsHue: { points: [], interpolation: 'smooth' },
      hueVsSat: { points: [], interpolation: 'smooth' },
      hueVsLum: { points: [], interpolation: 'smooth' },
      lumVsSat: { points: [], interpolation: 'smooth' },
      activeCurve: 'rgb',
    },
    scopes: {
      waveformEnabled: true,
      vectorscopeEnabled: true,
      histogramEnabled: false,
      waveformMode: 'rgbParade',
      vectorscopeMode: 'yuv',
      histogramMode: 'rgb',
    },
    lut: { inputLut: null, creativeLut: null, intensity: 1, inputLutStrength: 1 },
  };

  const wheels = [
    { key: 'lift', label: 'Lift', color: '#444' },
    { key: 'gamma', label: 'Gamma', color: '#666' },
    { key: 'gain', label: 'Gain', color: '#999' },
    { key: 'offset', label: 'Offset', color: '#ccc' },
  ];

  function resetWheel(key: string) {
    color.wheels[key] = { hue: 0, saturation: 0, luma: 0 };
  }
</script>

<div class="inspector-section">
  <!-- Color Wheels -->
  <section class="inspector-group">
    <header class="group-header">
      <span class="group-title">Color Wheels</span>
    </header>
    <div class="group-content">
      <div class="color-wheels-container">
        {#each wheels as wheel}
          <div class="color-wheel-panel">
            <div class="wheel-label">{wheel.label}</div>
            <div class="color-wheel-container">
              <ColorWheel
                bind:hue={color.wheels[wheel.key].hue}
                bind:saturation={color.wheels[wheel.key].saturation}
                bind:luma={color.wheels[wheel.key].luma}
                background={wheel.color}
              />
              <button class="btn btn-sm reset-btn" on:click={() => resetWheel(wheel.key)}>Reset</button>
            </div>
          </div>
        {/each}
      </div>

      <!-- Master Controls -->
      <div class="master-controls">
        <div class="slider-control">
          <label>Global Hue</label>
          <input type="range" class="slider" min="-180" max="180" step="1" bind:value={color.wheels.globalHue || 0} />
          <span class="slider-value">{color.wheels.globalHue || 0}°</span>
        </div>
        <div class="slider-control">
          <label>Global Saturation</label>
          <input type="range" class="slider" min="0" max="2" step="0.01" bind:value={color.wheels.globalSaturation || 1} />
          <span class="slider-value">{color.wheels.globalSaturation?.toFixed(2) || 1}</span>
        </div>
        <div class="slider-control">
          <label>Global Luma</label>
          <input type="range" class="slider" min="-1" max="1" step="0.01" bind:value={color.wheels.globalLuma || 0} />
          <span class="slider-value">{color.wheels.globalLuma?.toFixed(2) || 0}</span>
        </div>
      </div>
    </div>
  </section>

  <!-- Curves -->
  <section class="inspector-group">
    <header class="group-header">
      <span class="group-title">Curves</span>
    </header>
    <div class="group-content">
      <div class="curves-tabs">
        {#each ['rgb', 'red', 'green', 'blue', 'hueVsHue', 'hueVsSat', 'hueVsLum', 'lumVsSat'] as curveType}
          <button class="curve-tab {color.curves.activeCurve === curveType ? 'active' : ''}" on:click={() => color.curves.activeCurve = curveType}>
            {curveType}
          </button>
        {/each}
      </div>

      <div class="curves-editor">
        <CurvesEditor
          bind:points={color.curves[color.curves.activeCurve].points}
          bind:interpolation={color.curves[color.curves.activeCurve].interpolation}
        />
      </div>
    </div>
  </section>

  <!-- Scopes -->
  <section class="inspector-group">
    <header class="group-header">
      <span class="group-title">Scopes</span>
    </header>
    <div class="group-content">
      <div class="scope-toggles">
        <label class="checkbox-control">
          <input type="checkbox" bind:checked={color.scopes.waveformEnabled} />
          <span>Waveform</span>
        </label>
        <label class="checkbox-control">
          <input type="checkbox" bind:checked={color.scopes.vectorscopeEnabled} />
          <span>Vectorscope</span>
        </label>
        <label class="checkbox-control">
          <input type="checkbox" bind:checked={color.scopes.histogramEnabled} />
          <span>Histogram</span>
        </label>
      </div>

      <div class="scope-modes">
        <div class="dropdown-control">
          <label>Waveform</label>
          <select bind:value={color.scopes.waveformMode}>
            <option value="luma">Luma</option>
            <option value="rgbParade">RGB Parade</option>
            <option value="yCbCrParade">YCbCr Parade</option>
            <option value="rgbOverlay">RGB Overlay</option>
          </select>
        </div>
        <div class="dropdown-control">
          <label>Vectorscope</label>
          <select bind:value={color.scopes.vectorscopeMode}>
            <option value="yuv">YUV</option>
            <option value="yCbCr">YCbCr</option>
          </select>
        </div>
        <div class="dropdown-control">
          <label>Histogram</label>
          <select bind:value={color.scopes.histogramMode}>
            <option value="rgb">RGB</option>
            <option value="luma">Luma</option>
            <option value="rgbOverlay">RGB Overlay</option>
          </select>
        </div>
      </div>
    </div>
  </section>

  <!-- LUT -->
  <section class="inspector-group">
    <header class="group-header">
      <span class="group-title">LUT</span>
    </header>
    <div class="group-content">
      <div class="lut-control">
        <div class="file-control">
          <label>Input LUT</label>
          <input type="file" accept=".cube,.3dl" />
          <div class="slider-control">
            <label>Strength</label>
            <input type="range" class="slider" min="0" max="1" step="0.01" bind:value={color.lut.inputLutStrength} />
            <span class="slider-value">{color.lut.inputLutStrength}</span>
          </div>
        </div>
        <div class="file-control">
          <label>Creative LUT</label>
          <input type="file" accept=".cube,.3dl" />
          <div class="slider-control">
            <label>Intensity</label>
            <input type="range" class="slider" min="0" max="1" step="0.01" bind:value={color.lut.intensity} />
            <span class="slider-value">{color.lut.intensity}</span>
          </div>
        </div>
      </div>
    </div>
  </section>
</div>

<style>
  .color-wheels-container {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 12px;
    margin-bottom: 16px;
  }

  .color-wheel-panel {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
  }

  .wheel-label {
    font-size: 11px;
    font-weight: 500;
    color: var(--fg-secondary);
    text-align: center;
  }

  .color-wheel-container {
    position: relative;
    width: 80px;
    height: 80px;
  }

  .color-wheel {
    width: 80px;
    height: 80px;
    border-radius: 50%;
    background: conic-gradient(
      from 0deg,
      hsl(0, 100%, 50%),
      hsl(60, 100%, 50%),
      hsl(120, 100%, 50%),
      hsl(180, 100%, 50%),
      hsl(240, 100%, 50%),
      hsl(300, 100%, 50%),
      hsl(360, 100%, 50%)
    );
    cursor: crosshair;
    position: relative;
  }

  .color-wheel::before {
    content: '';
    position: absolute;
    inset: 8px;
    border-radius: 50%;
    background: radial-gradient(circle at center, var(--bg-secondary) 0%, transparent 70%);
  }

  .color-wheel-handle {
    position: absolute;
    width: 12px;
    height: 12px;
    border-radius: 50%;
    border: 2px solid white;
    box-shadow: 0 0 4px rgba(0, 0, 0, 0.5);
    transform: translate(-50%, -50%);
    pointer-events: none;
  }

  .reset-btn {
    font-size: 10px;
    padding: 2px 8px;
  }

  .master-controls {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 12px;
    margin-top: 8px;
  }

  .curves-tabs {
    display: flex;
    gap: 4px;
    margin-bottom: 8px;
    overflow-x: auto;
    padding-bottom: 4px;
  }

  .curve-tab {
    padding: 4px 10px;
    border: 1px solid var(--border-color);
    border-radius: var(--radius-sm);
    background: var(--bg-secondary);
    color: var(--fg-secondary);
    font-size: 10px;
    font-weight: 500;
    cursor: pointer;
    white-space: nowrap;
    transition: all var(--transition-fast);
  }

  .curve-tab:hover {
    background: var(--bg-hover);
    color: var(--fg-primary);
  }

  .curve-tab.active {
    background: var(--accent-blue);
    border-color: var(--accent-blue);
    color: white;
  }

  .curves-editor {
    height: 160px;
    background: var(--bg-primary);
    border: 1px solid var(--border-color);
    border-radius: var(--radius-sm);
    position: relative;
  }

  .scope-toggles {
    display: flex;
    gap: 16px;
    margin-bottom: 12px;
  }

  .scope-modes {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 12px;
  }

  .file-control {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .file-control label {
    font-size: 11px;
    color: var(--fg-secondary);
  }

  .file-control input[type="file"] {
    font-size: 11px;
    color: var(--fg-secondary);
  }
</style>