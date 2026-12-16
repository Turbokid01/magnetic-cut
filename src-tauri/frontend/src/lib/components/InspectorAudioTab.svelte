<script lang="ts">
  export let audio: any = {
    volumeDb: 0,
    pan: 0,
    eqBands: [],
    effects: [],
    role: 'dialogue',
    solo: false,
    mute: false,
  };

  const roles = ['dialogue', 'music', 'effects', 'titles'];

  function addEqBand() {
    // Would call store
  }

  function removeEqBand(index: number) {
    // Would call store
  }
</script>

<div class="inspector-section">
  <section class="inspector-group">
    <header class="group-header">
      <span class="group-title">Volume & Pan</span>
    </header>
    <div class="group-content">
      <div class="slider-control">
        <label>Volume</label>
        <input type="range" class="slider" min="-60" max="12" step="0.5" bind:value={audio.volumeDb} />
        <span class="slider-value">{audio.volumeDb.toFixed(1)} dB</span>
      </div>
      <div class="slider-control">
        <label>Pan</label>
        <input type="range" class="slider" min="-1" max="1" step="0.01" bind:value={audio.pan} />
        <span class="slider-value">{audio.pan.toFixed(2)}</span>
      </div>
    </div>
  </section>

  <section class="inspector-group">
    <header class="group-header">
      <span class="group-title">Routing</span>
    </header>
    <div class="group-content">
      <div class="dropdown-control">
        <label>Role</label>
        <select bind:value={audio.role}>
          {#each ['dialogue', 'music', 'effects', 'titles'] as role}
            <option value={role}>{role}</option>
          {/each}
        </select>
      </div>
      <div class="checkbox-control">
        <input type="checkbox" id="solo" bind:checked={audio.solo} />
        <label for="solo">Solo</label>
      </div>
      <div class="checkbox-control">
        <input type="checkbox" id="mute" bind:checked={audio.mute} />
        <label for="mute">Mute</label>
      </div>
    </div>
  </section>

  <section class="inspector-group">
    <header class="group-header">
      <span class="group-title">Equalizer</span>
    </header>
    <div class="group-content">
      {#each audio.eqBands as band, index}
        <div class="eq-band-control">
          <div class="eq-band-header">
            <input type="checkbox" bind:checked={band.enabled} />
            <label>Band {band.index + 1}</label>
            <button class="btn-icon" title="Remove">✕</button>
          </div>
          <div class="eq-band-params">
            <div class="slider-control">
              <label>Type</label>
              <select bind:value={band.type}>
                <option value="peaking">Peaking</option>
                <option value="lowShelf">Low Shelf</option>
                <option value="highShelf">High Shelf</option>
                <option value="lowPass">Low Pass</option>
                <option value="highPass">High Pass</option>
                <option value="bandPass">Band Pass</option>
                <option value="notch">Notch</option>
              </select>
            </div>
            <div class="slider-control">
              <label>Freq</label>
              <input type="range" class="slider" min="20" max="20000" bind:value={band.frequency} />
              <span class="slider-value">{band.frequency} Hz</span>
            </div>
            <div class="slider-control">
              <label>Gain</label>
              <input type="range" class="slider" min="-24" max="24" step="0.5" bind:value={band.gain} />
              <span class="slider-value">{band.gain.toFixed(1)} dB</span>
            </div>
            <div class="slider-control">
              <label>Q</label>
              <input type="range" class="slider" min="0.1" max="10" step="0.1" bind:value={band.q} />
              <span class="slider-value">{band.q.toFixed(1)}</span>
            </div>
          </div>
        </div>
      {/each}
      <button class="btn btn-sm" on:click={addEqBand}>+ Add EQ Band</button>
    </div>
  </section>

  <section class="inspector-group">
    <header class="group-header">
      <span class="group-title">Audio Effects</span>
    </header>
    <div class="group-content">
      {#each audio.effects as effect}
        <div class="effect-rack-item">
          <input type="checkbox" bind:checked={effect.enabled} />
          <span class="effect-name">{effect.name}</span>
          <button class="btn-icon" title="Remove">✕</button>
        </div>
      {/each}
      <button class="btn btn-sm">+ Add Effect</button>
    </div>
  </section>
</div>

<style>
  .slider-control {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 8px;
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
    min-width: 60px;
    text-align: right;
    font-size: 11px;
    font-family: var(--font-mono);
    color: var(--fg-primary);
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

  .checkbox-control {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .checkbox-control label {
    font-size: 11px;
    color: var(--fg-secondary);
    cursor: pointer;
  }

  .eq-band-control {
    border: 1px solid var(--border-color);
    border-radius: var(--radius-sm);
    padding: 8px;
    margin-bottom: 8px;
    background: var(--bg-secondary);
  }

  .eq-band-header {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 8px;
  }

  .eq-band-header label {
    font-size: 11px;
    font-weight: 500;
    color: var(--fg-primary);
  }

  .btn-icon {
    padding: 2px 6px;
    background: transparent;
    border: none;
    color: var(--fg-muted);
    cursor: pointer;
    font-size: 10px;
  }

  .eq-band-params {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 8px;
  }

  .effect-rack-item {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 10px;
    background: var(--bg-secondary);
    border: 1px solid var(--border-color);
    border-radius: var(--radius-sm);
    margin-bottom: 4px;
  }

  .effect-name {
    flex: 1;
    font-size: 11px;
    font-weight: 500;
  }
</style>