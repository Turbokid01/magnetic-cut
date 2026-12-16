<script lang="ts">
  import { browserStore } from '$lib/stores/browser';
  import { formatTimecode, timecodeToFrame } from '$lib/utils/timecode';
  import { get } from 'svelte/store';

  let viewMode = $derived.by(() => {
    let mode = 'filmstrip';
    browserStore.subscribe(s => mode = s.viewMode)();
    return mode;
  });

  let filteredMedia = $derived.by(() => {
    let media: any[] = [];
    browserStore.subscribe(s => media = s.filteredMedia)();
    return media;
  });

  let selectedIds = $derived.by(() => {
    let ids: string[] = [];
    browserStore.subscribe(s => ids = s.selectedIds)();
    return ids;
  });

  let inPoint = $derived.by(() => {
    let pt: number | null = null;
    browserStore.subscribe(s => pt = s.inPoint)();
    return pt;
  });

  let outPoint = $derived.by(() => {
    let pt: number | null = null;
    browserStore.subscribe(s => pt = s.outPoint)();
    return pt;
  });

  let searchQuery = '';

  function setViewMode(mode: 'list' | 'filmstrip' | 'grid') {
    browserStore.setViewMode(mode);
  }

  function setSort(sort: 'name' | 'date' | 'duration' | 'type') {
    browserStore.setSortBy(sort);
  }

  function handleSearch() {
    browserStore.setFilter({ ...get(browserStore).filter, keyword: searchQuery });
  }

  function selectMedia(media: any, event: MouseEvent) {
    browserStore.selectMedia(media, event.shiftKey || event.metaKey || event.ctrlKey);
  }

  function clearRange() {
    browserStore.clearRange();
  }

  function navigate(direction: 'prev' | 'next') {
    browserStore.navigateSelection(direction);
  }

  function handleKeyDown(event: KeyboardEvent) {
    if (event.key === 'Enter') {
      const sel = get(browserStore).selectedMedia;
      if (sel.length > 0) {
        browserStore.setPreviewMedia(sel[0]);
      }
    }
    if (event.key === 'ArrowUp') {
      event.preventDefault();
      browserStore.navigateSelection('prev');
    }
    if (event.key === 'ArrowDown') {
      event.preventDefault();
      browserStore.navigateSelection('next');
    }
    if (event.key === 'i') {
      browserStore.setInPoint(0); // Would use playhead
    }
    if (event.key === 'o') {
      const sel = get(browserStore).selectedMedia;
      if (sel.length > 0) {
        browserStore.setOutPoint(sel[0].duration);
      }
    }
    if (event.key === 'x') {
      browserStore.clearRange();
    }
  }

  function getMediaIcon(type: string) {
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

<div class="media-browser" tabindex="0" on:keydown={handleKeyDown} on:click={() => {}}>
  <!-- Sidebar -->
  <div class="browser-sidebar">
    <div class="sidebar-header">Media Browser</div>
    <div class="sidebar-categories">
      <div class="category {viewMode === 'filmstrip' ? 'active' : ''}" on:click={() => setViewMode('filmstrip')}>
        <span class="cat-icon">🎞️</span>
        <span class="cat-name">Filmstrip</span>
      </div>
      <div class="category {viewMode === 'list' ? 'active' : ''}" on:click={() => setViewMode('list')}>
        <span class="cat-icon">📋</span>
        <span class="cat-name">List</span>
      </div>
      <div class="category {viewMode === 'grid' ? 'active' : ''}" on:click={() => setViewMode('grid')}>
        <span class="cat-icon">⊞</span>
        <span class="cat-name">Grid</span>
      </div>
      <div class="sidebar-divider"></div>
      <div class="category" on:click={() => {}}>
        <span class="cat-icon">🎬</span>
        <span class="cat-name">Video</span>
      </div>
      <div class="category" on:click={() => {}}>
        <span class="cat-icon">🎵</span>
        <span class="cat-name">Audio</span>
      </div>
      <div class="category" on:click={() => {}}>
        <span class="cat-icon">🖼️</span>
        <span class="cat-name">Images</span>
      </div>
      <div class="category" on:click={() => {}}>
        <span class="cat-icon">⭐</span>
        <span class="cat-name">Favorites</span>
      </div>
    </div>
  </div>

  <div class="browser-divider-vertical"></div>

  <!-- Main Content -->
  <div class="browser-main">
    <!-- Toolbar -->
    <div class="browser-toolbar">
      <div class="toolbar-search">
        <input
          type="text"
          class="search-input"
          placeholder="Search media..."
          bind:value={searchQuery}
          on:input={handleSearch}
          placeholder="Search media..."
        />
      </div>

      <div class="toolbar-controls">
        <select class="sort-select" bind:value={$browserStore.sortBy} on:change={() => {}}>
          <option value="name">Name</option>
          <option value="date">Date</option>
          <option value="duration">Duration</option>
          <option value="type">Type</option>
        </select>

        <div class="range-controls">
          <span class="range-label">In:</span>
          <input
            type="text"
            class="timecode-input"
            value={inPoint !== null ? formatTimecode(inPoint, 30) : ''}
            on:blur={(e) => browserStore.setInPoint(timecodeToFrame(e.target.value, 30))}
            placeholder="00:00:00:00"
          />
          <span class="range-label">Out:</span>
          <input
            type="text"
            class="timecode-input"
            value={outPoint !== null ? formatTimecode(outPoint, 30) : ''}
            on:blur={(e) => browserStore.setOutPoint(timecodeToFrame(e.target.value, 30))}
            placeholder="00:00:00:00"
          />
          {#if inPoint !== null && outPoint !== null}
            <button class="btn btn-sm" on:click={clearRange}>Clear</button>
          {/if}
        </div>
      </div>
    </div>

    <!-- Content -->
    <div class="browser-content" tabindex="0">
      {#if viewMode === 'filmstrip'}
        <div class="filmstrip-view">
          {#each filteredMedia as media}
            <MediaFilmstripItem
              media={media}
              selected={selectedIds.includes(media.id)}
              inPoint={inPoint}
              outPoint={outPoint}
              on:click={(e) => selectMedia(media, e)}
            />
          {/each}
        </div>
      {:else if viewMode === 'list'}
        <div class="list-view">
          {#each filteredMedia as media}
            <MediaListItem
              media={media}
              selected={selectedIds.includes(media.id)}
              on:click={(e) => selectMedia(media, e)}
            />
          {/each}
        </div>
      {:else}
        <div class="grid-view">
          {#each filteredMedia as media}
            <MediaGridItem
              media={media}
              selected={selectedIds.includes(media.id)}
              on:click={(e) => selectMedia(media, e)}
            />
          {/each}
        </div>
      {/if}

      {#if filteredMedia.length === 0}
        <div class="empty-state">
          <span class="empty-icon">📁</span>
          <p>No media found</p>
          <p class="empty-hint">Import media or adjust filters</p>
        </div>
      {/if}
    </div>
  </div>
</div>

<style>
  .media-browser {
    display: flex;
    flex-direction: column;
    height: 100%;
    background: var(--bg-secondary);
    overflow: hidden;
  }

  .browser-sidebar {
    width: var(--sidebar-width);
    background: var(--bg-tertiary);
    border-right: 1px solid var(--border-color);
    display: flex;
    flex-direction: column;
    overflow-y: auto;
  }

  .sidebar-header {
    padding: 12px;
    font-weight: 600;
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.5px;
    color: var(--fg-muted);
    border-bottom: 1px solid var(--border-color);
  }

  .sidebar-categories {
    padding: 8px;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .category {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 12px;
    border-radius: var(--radius-sm);
    cursor: pointer;
    color: var(--fg-secondary);
    font-size: 12px;
    transition: all var(--transition-fast);
  }

  .category:hover {
    background: var(--bg-hover);
    color: var(--fg-primary);
  }

  .category.active {
    background: var(--accent-blue);
    color: white;
  }

  .cat-icon { font-size: 14px; }
  .cat-name { font-weight: 500; }

  .sidebar-divider {
    height: 1px;
    background: var(--border-color);
    margin: 8px 0;
  }

  .browser-divider-vertical {
    width: 1px;
    background: var(--border-color);
  }

  .browser-main {
    flex: 1;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .browser-toolbar {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 8px 12px;
    background: var(--bg-tertiary);
    border-bottom: 1px solid var(--border-color);
    flex-wrap: wrap;
  }

  .toolbar-search {
    flex: 1;
    max-width: 300px;
  }

  .search-input {
    width: 100%;
    padding: 6px 12px;
    border: 1px solid var(--border-color);
    border-radius: var(--radius-sm);
    background: var(--bg-primary);
    color: var(--fg-primary);
    font-size: 12px;
  }

  .search-input:focus {
    border-color: var(--border-focus);
    outline: none;
  }

  .toolbar-controls {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .sort-select {
    padding: 4px 8px;
    border: 1px solid var(--border-color);
    border-radius: var(--radius-sm);
    background: var(--bg-primary);
    color: var(--fg-primary);
    font-size: 11px;
  }

  .range-controls {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .range-label {
    font-size: 10px;
    color: var(--fg-muted);
    text-transform: uppercase;
  }

  .timecode-input {
    width: 100px;
    padding: 4px 8px;
    border: 1px solid var(--border-color);
    border-radius: var(--radius-sm);
    background: var(--bg-primary);
    color: var(--fg-primary);
    font-size: 11px;
    font-family: var(--font-mono);
  }

  .btn-sm {
    padding: 4px 8px;
    font-size: 10px;
  }

  .browser-content {
    flex: 1;
    overflow: auto;
    padding: 8px;
  }

  /* Filmstrip View */
  .filmstrip-view {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  /* List View */
  .list-view {
    display: flex;
    flex-direction: column;
  }

  /* Grid View */
  .grid-view {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(180px, 1fr));
    gap: 8px;
  }

  /* Empty State */
  .empty-state {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    height: 100%;
    color: var(--fg-muted);
    text-align: center;
    padding: 24px;
  }

  .empty-icon {
    font-size: 48px;
    margin-bottom: 12px;
  }

  .empty-hint {
    font-size: 12px;
    opacity: 0.7;
  }
</style>