// Selection store
import { writable, derived } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';
import type { Uuid } from '$lib/types';

interface SelectionState {
  items: Uuid[];
  range: { start: number; end: number } | null;
  editPoints: Uuid[];
  lastClicked: Uuid | null;
}

function createSelectionStore() {
  const { subscribe, set, update } = writable<SelectionState>({
    items: [],
    range: null,
    editPoints: [],
    lastClicked: null,
  });

  return {
    subscribe,
    setSelection(items: Uuid[]) {
      update(s => ({ ...s, items, lastClicked: items[0] || null }));
      // invoke('set_selection', { clipIds: items.map(id => id.toString()) });
    },

    addToSelection(item: Uuid) {
      update(s => {
        if (s.items.includes(item)) return s;
        return { ...s, items: [...s.items, item], lastClicked: item };
      });
    },

    removeFromSelection(item: Uuid) {
      update(s => ({
        ...s,
        items: s.items.filter(id => id !== item),
        lastClicked: s.lastClicked === item ? (s.items[0] || null) : s.lastClicked,
      }));
    },

    toggleSelection(item: Uuid) {
      update(s => {
        if (s.items.includes(item)) {
          return { ...s, items: s.items.filter(id => id !== item), lastClicked: null };
        } else {
          return { ...s, items: [...s.items, item], lastClicked: item };
        }
      });
    },

    clearSelection() {
      set({ items: [], range: null, editPoints: [], lastClicked: null });
      // invoke('clear_selection');
    },

    setRange(start: number, end: number) {
      update(s => ({ ...s, range: { start, end } }));
    },

    clearRange() {
      update(s => ({ ...s, range: null }));
    },

    selectAll(items: Uuid[]) {
      update(s => ({ ...s, items, lastClicked: items[0] || null }));
    },
  };
}

export const selectionStore = createSelectionStore();

// Derived
export const hasSelection = derived(selectionStore, $s => $s.items.length > 0);
export const singleSelection = derived(selectionStore, $s => $s.items.length === 1 ? $s.items[0] : null);
export const multiSelection = derived(selectionStore, $s => $s.items.length > 1);