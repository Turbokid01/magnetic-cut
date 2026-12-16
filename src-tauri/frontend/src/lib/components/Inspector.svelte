<script lang="ts">
  import { inspectorStore } from '$lib/stores/inspector';
  import { formatTimecode } from '$lib/utils/timecode';
  import { get } from 'svelte/store';

  let activeTab = $derived.by(() => {
    let tab = 'video';
    inspectorStore.subscribe(s => tab = s.activeTab)();
    return tab;
  });

  let selectedItems = $derived.by(() => {
    let items: string[] = [];
    inspectorStore.subscribe(s => items = s.selectedItems)();
    return items;
  });

  let video = $derived.by(() => {
    let v: any = null;
    inspectorStore.subscribe(s => v = s.video)();
    return v;
  });

  let audio = $derived.by(() => {
    let a: any = null;
    inspectorStore.subscribe(s => a = s.audio)();
    return a;
  });

  let color = $derived.by(() => {
    let c: any = null;
    inspectorStore.subscribe(s => c = s.color)();
    return c;
  });

  let effects = $derived.by(() => {
    let e: any = null;
    inspectorStore.subscribe(s => e = s.effects)();
    return e;
  });

  let info = $derived.by(() => {
    let i: any = null;
    inspectorStore.subscribe(s => i = s.info)();
    return i;
  });

  let metadata = $derived.by(() => {
    let m: any = null;
    inspectorStore.subscribe(s => m = s.metadata)();
    return m;
  });

  const tabs = [
    { id: 'video', label: 'Video', icon: '🎬' },
    { id: 'audio', label: 'Audio', icon: '🔊' },
    { id: 'color', label: 'Color', icon: '🎨' },
    { id: 'effects', label: 'Effects', icon: '✨' },
    { id: 'info', label: 'Info', icon: 'ℹ️' },
    { id: 'metadata', label: 'Meta', icon: '📋' },
  ];

  function setTab(tabId: string) {
    inspectorStore.setActiveTab(tabId as any);
  }

  function formatBytes(bytes: number): string {
    if (bytes >= 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024 * 1024)).toFixed(2)} GB`;
    if (bytes >= 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
    if (bytes >= 1024) return `${(bytes / 1024).toFixed(2)} KB`;
    return `${bytes} bytes`;
  }
</script>

<div class="inspector" role="complementary" aria-label="Inspector">
  <!-- Tab Bar -->
  <div class="inspector-tabs" role="tablist">
    {#each tabs as tab}
      <button
        role="tab"
        class="inspector-tab {activeTab === tab.id ? 'active' : ''}"
        on:click={() => setTab(tab.id)}
        aria-selected={activeTab === tab.id}
        aria-controls={`panel-${tab.id}`}
      >
        <span class="tab-icon">{tab.icon}</span>
        <span class="tab-label">{tab.label}</span>
      </button>
    {/each}
  </div>

  <!-- Panels -->
  <div class="inspector-panels">
    <!-- Video Tab -->
    <div id="panel-video" class="inspector-panel {activeTab === 'video' ? 'active' : ''}" role="tabpanel" aria-labelledby="tab-video">
      <InspectorVideoTab bind:video />
    </div>

    <!-- Audio Tab -->
    <div id="panel-audio" class="inspector-panel {activeTab === 'audio' ? 'active' : ''}" role="tabpanel" aria-labelledby="tab-audio">
      <InspectorAudioTab bind:audio />
    </div>

    <!-- Color Tab -->
    <div id="panel-color" class="inspector-panel {activeTab === 'color' ? 'active' : ''}" role="tabpanel" aria-labelledby="tab-color">
      <InspectorColorTab bind:color />
    </div>

    <!-- Effects Tab -->
    <div id="panel-effects" class="inspector-panel {activeTab === 'effects' ? 'active' : ''}" role="tabpanel" aria-labelledby="tab-effects">
      <InspectorEffectsTab bind:effects />
    </div>

    <!-- Info Tab -->
    <div id="panel-info" class="inspector-panel {activeTab === 'info' ? 'active' : ''}" role="tabpanel" aria-labelledby="tab-info">
      <InspectorInfoTab bind:info />
    </div>

    <!-- Metadata Tab -->
    <div id="panel-metadata" class="inspector-panel {activeTab === 'metadata' ? 'active' : ''}" role="tabpanel" aria-labelledby="tab-metadata">
      <InspectorMetadataTab bind:metadata />
    </div>
  </div>

  {#if selectedItems.length === 0}
    <div class="inspector-empty">
      <span class="empty-icon">🎬</span>
      <p>Select a clip to inspect</p>
    </div>
  {/if}
</div>

<style>
  .inspector {
    display: flex;
    flex-direction: column;
    width: var(--inspector-width);
    background: var(--bg-secondary);
    border-left: 1px solid var(--border-color);
    overflow: hidden;
  }

  .inspector-tabs {
    display: flex;
    background: var(--bg-tertiary);
    border-bottom: 1px solid var(--border-color);
    overflow-x: auto;
  }

  .inspector-tab {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 8px 12px;
    border: none;
    background: transparent;
    color: var(--fg-secondary);
    font-size: 11px;
    font-weight: 500;
    cursor: pointer;
    transition: all var(--transition-fast);
    white-space: nowrap;
  }

  .inspector-tab:hover {
    color: var(--fg-primary);
    background: var(--bg-hover);
  }

  .inspector-tab.active {
    color: var(--accent-blue);
  }

  .inspector-tab.active::after {
    content: '';
    position: absolute;
    bottom: -1px;
    left: 0;
    right: 0;
    height: 2px;
    background: var(--accent-blue);
  }

  .tab-icon { font-size: 12px; }

  .inspector-panels {
    flex: 1;
    overflow-y: auto;
  }

  .inspector-panel {
    display: none;
    padding: 12px;
  }

  .inspector-panel.active {
    display: block;
    animation: fade-in var(--transition-fast);
  }

  .inspector-empty {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    color: var(--fg-muted);
    text-align: center;
    padding: 24px;
  }

  .empty-icon {
    font-size: 48px;
    margin-bottom: 12px;
    opacity: 0.5;
  }

  @keyframes fade-in {
    from { opacity: 0; transform: translateY(4px); }
    to { opacity: 1; transform: translateY(0); }
  }
</style>