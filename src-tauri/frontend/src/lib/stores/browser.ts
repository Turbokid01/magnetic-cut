// Media browser store
import { writable, derived, get } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { MediaRef, MediaFilter, ViewMode, SortBy, FrameCount, Uuid, FrameRange, Thumbnail } from '$lib/types';

interface BrowserState {
  viewMode: ViewMode;
  sortBy: SortBy;
  filter: MediaFilter;
  filmstripInterval: FrameCount;
  selectedMedia: MediaRef[];
  selectedIds: Uuid[];
  inPoint: FrameCount | null;
  outPoint: FrameCount | null;
  hoveredId: Uuid | null;
  previewMedia: MediaRef | null;
  filteredMedia: MediaRef[];
  filmstripThumbnails: Map<Uuid, Thumbnail[]>;
  loading: boolean;
}

function createBrowserStore() {
  const { subscribe, set, update } = writable<BrowserState>({
    viewMode: 'filmstrip',
    sortBy: 'date',
    filter: { mediaType: undefined, keyword: undefined, rating: undefined },
    filmstripInterval: 150,
    selectedMedia: [],
    selectedIds: [],
    inPoint: null,
    outPoint: null,
    hoveredId: null,
    previewMedia: null,
    filteredMedia: [],
    filmstripThumbnails: new Map(),
    loading: false,
  });

  return {
    subscribe,
    async initialize() {
      // Listen for media events
      // await listen('media-imported', ...)
      await this.refreshFiltered();
    },

    setViewMode(mode: ViewMode) {
      update(s => ({ ...s, viewMode: mode }));
      invoke('set_browser_view_mode', { mode });
    },

    setSortBy(sort: SortBy) {
      update(s => ({ ...s, sortBy: sort }));
      invoke('set_browser_sort', { sort });
    },

    setFilter(filter: MediaFilter) {
      update(s => ({ ...s, filter }));
      invoke('set_browser_filter', { filterJson: JSON.stringify(filter) });
    },

    setFilmstripInterval(interval: FrameCount) {
      update(s => ({ ...s, filmstripInterval: interval }));
      invoke('set_browser_filmstrip_interval', { interval });
    },

    setInPoint(frame: FrameCount) {
      update(s => {
        const newIn = frame;
        const newOut = s.outPoint !== null && newIn > s.outPoint ? newIn : s.outPoint;
        return { ...s, inPoint: newIn, outPoint: newOut };
      });
      invoke('set_browser_in_point', { frame });
    },

    setOutPoint(frame: FrameCount) {
      update(s => {
        const newOut = frame;
        const newIn = s.inPoint !== null && newOut < s.inPoint ? newOut : s.inPoint;
        return { ...s, outPoint: newOut, inPoint: newIn };
      });
      invoke('set_browser_out_point', { frame });
    },

    clearRange() {
      update(s => ({ ...s, inPoint: null, outPoint: null }));
      invoke('clear_browser_range');
    },

    get selectionRange(): FrameRange | null {
      let range: FrameRange | null = null;
      subscribe(s => {
        if (s.inPoint !== null && s.outPoint !== null && s.inPoint < s.outPoint) {
          range = { start: s.inPoint, end: s.outPoint };
        }
      })();
      return range;
    },

    selectMedia(media: MediaRef, toggle = false) {
      update(s => {
        let newIds = [...s.selectedIds];
        let newMedia = [...s.selectedMedia];
        const idx = newIds.indexOf(media.id);

        if (toggle) {
          if (idx >= 0) {
            newIds.splice(idx, 1);
            newMedia.splice(idx, 1);
          } else {
            newIds.push(media.id);
            newMedia.push(media);
          }
        } else {
          newIds = [media.id];
          newMedia = [media];
        }
        return { ...s, selectedIds: newIds, selectedMedia: newMedia };
      });
      invoke('select_browser_clip', { mediaId: media.id.toString(), toggle });
    },

    clearSelection() {
      update(s => ({ ...s, selectedIds: [], selectedMedia: [] }));
      invoke('clear_browser_selection');
    },

    async refreshFiltered() {
      update(s => ({ ...s, loading: true }));
      try {
        const mediaJson = await invoke<string>('get_filtered_media');
        const media = JSON.parse(mediaJson) as MediaRef[];
        update(s => ({ ...s, filteredMedia: media, loading: false }));
      } catch (err) {
        update(s => ({ ...s, loading: false }));
      }
    },

    navigateSelection(direction: 'prev' | 'next') {
      invoke(direction === 'prev' ? 'select_prev_browser_clip' : 'select_next_browser_clip');
    },

    async loadFilmstrip(mediaId: Uuid, count = 20) {
      try {
        const thumbsJson = await invoke<string>('get_filmstrip_thumbnails', { mediaId: mediaId.toString(), count });
        const thumbs = JSON.parse(thumbsJson) as Thumbnail[];
        update(s => {
          const newMap = new Map(s.filmstripThumbnails);
          newMap.set(mediaId, thumbs);
          return { ...s, filmstripThumbnails: newMap };
        });
      } catch (err) {
        console.error('Failed to load filmstrip:', err);
      }
    },

    setHovered(id: Uuid | null) {
      update(s => ({ ...s, hoveredId: id }));
    },

    setPreviewMedia(media: MediaRef | null) {
      update(s => ({ ...s, previewMedia: media }));
      if (media) invoke('set_browser_clip', { mediaId: media.id.toString() });
    },

    async addMedia(media: any) {
      // Media imported event
    },
  };
}

export const browserStore = createBrowserStore();

// Derived
export const selectedMedia = derived(browserStore, $b => $b.selectedMedia);
export const browserSelectionRange = derived(browserStore, $b => $b.selectionRange);
export const filteredMedia = derived(browserStore, $b => $b.filteredMedia);
export const currentViewMode = derived(browserStore, $b => $b.viewMode);