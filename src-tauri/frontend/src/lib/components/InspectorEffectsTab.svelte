<script lang="ts">
  export let effects: any = {
    stack: [],
    searchQuery: '',
  };

  const categories = [
    'All', 'Color', 'Blur', 'Distort', 'Stylize', 'Time', 'Utility', 'Audio'
  ];

  function addEffect() {
    // Would open effect browser
  }

  function removeEffect(effectId: string) {
    // Would call store
  }

  function toggleEffect(effectId: string) {
    // Would call store
  }
</script>

<div class="inspector-section">
  <section class="inspector-group">
    <header class="group-header">
      <span class="group-title">Effect Stack</span>
    </header>
    <div class="group-content">
      <div class="effect-stack">
        {#each effects.stack as effect, index}
          <div class="effect-stack-item {effect.enabled ? 'enabled' : 'disabled'}">
            <div class="effect-drag-handle">⋮⋮</div>
            <input type="checkbox" bind:checked={effect.enabled} />
            <span class="effect-name">{effect.name}</span>
            <button class="btn-icon" on:click={() => removeEffect(effect.id)} title="Remove">✕</button>
          </div>
        {/each}
        {#if effects.stack.length === 0}
          <div class="effect-stack-empty">
            <span>No effects</span>
            <button class="btn btn-sm" on:click={addEffect}>+ Add Effect</button>
          </div>
        {/if}
      </div>
    </div>
  </section>

  <section class="inspector-group">
    <header class="group-header">
      <span class="group-title">Add Effect</span>
    </header>
    <div class="group-content">
      <div class="effect-browser">
        <div class="effect-search">
          <input type="text" class="search-input" placeholder="Search effects..." bind:value={effects.searchQuery} />
        </div>

        <div class="effect-categories">
          {#each ['Color', 'Blur', 'Distort', 'Stylize', 'Time', 'Utility', 'Audio'] as cat}
            <button class="cat-btn" on:click={() => {}}>{cat}</button>
          {/each}
        </div>

        <div class="effect-list">
          <!-- Would list effects based on category/search -->
          <div class="effect-list-item">
            <span>Color Correction</span>
            <button class="btn btn-sm" on:click={addEffect}>Add</button>
          </div>
          <div class="effect-list-item">
            <span>Gaussian Blur</span>
            <button class="btn btn-sm" on:click={addEffect}>Add</button>
          </div>
          <div class="effect-list-item">
            <span>Lumetri Color</span>
            <button class="btn btn-sm" on:click={addEffect}>Add</button>
          </div>
        </div>
      </div>
    </div>
  </section>
</div>

<style>
  .effect-stack {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .effect-stack-item {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 12px;
    background: var(--bg-secondary);
    border: 1px solid var(--border-color);
    border-radius: var(--radius-sm);
    transition: all var(--transition-fast);
  }

  .effect-stack-item:hover {
    border-color: var(--fg-muted);
  }

  .effect-stack-item.enabled {
    border-left: 3px solid var(--accent-green);
  }

  .effect-stack-item.disabled {
    opacity: 0.6;
  }

  .effect-drag-handle {
    color: var(--fg-muted);
    cursor: grab;
    font-size: 12px;
    user-select: none;
  }

  .effect-name {
    flex: 1;
    font-size: 12px;
    font-weight: 500;
  }

  .effect-stack-empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 24px;
    color: var(--fg-muted);
    text-align: center;
    gap: 12px;
  }

  .effect-browser {
    display: flex;
    flex-direction: column;
    height: 300px;
    overflow: hidden;
  }

  .effect-search {
    margin-bottom: 8px;
  }

  .search-input {
    width: 100%;
    padding: 6px 12px;
    border: 1px solid var(--border-color);
    border-radius: var(--radius-sm);
    background: var(--bg-primary);
    color: var(--fg-primary);
    font-size: 11px;
  }

  .effect-categories {
    display: flex;
    gap: 4px;
    margin-bottom: 8px;
    overflow-x: auto;
    padding-bottom: 4px;
  }

  .cat-btn {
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

  .cat-btn:hover {
    background: var(--bg-hover);
    color: var(--fg-primary);
  }

  .effect-list {
    flex: 1;
    overflow-y: auto;
  }

  .effect-list-item {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 8px 12px;
    border-radius: var(--radius-sm);
    transition: background var(--transition-fast);
  }

  .effect-list-item:hover {
    background: var(--bg-hover);
  }
</style>