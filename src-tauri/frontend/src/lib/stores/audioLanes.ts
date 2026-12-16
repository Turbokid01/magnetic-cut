// Audio lanes store
import { writable, derived } from 'svelte/store';
import type { Role } from '../types';

interface LaneConfig {
  role: Role;
  visible: boolean;
  expanded: boolean;
  solo: boolean;
  mute: boolean;
  height: number;
  color: string;
  clipCount: number;
  totalDuration: number;
}

interface AudioLanesState {
  lanes: Map<Role, LaneConfig>;
  primaryLaneHeight: number;
  connectedVideoHeight: number;
  audioLaneExpandedHeight: number;
  audioLaneCollapsedHeight: number;
  roleLabelWidth: number;
}

function createAudioLanesStore() {
  const initialLanes = new Map<Role, LaneConfig>([
    ['dialogue', { role: 'dialogue', visible: true, expanded: true, solo: false, mute: false, height: 60, color: '#34C759', clipCount: 0, totalDuration: 0 }],
    ['music', { role: 'music', visible: true, expanded: true, solo: false, mute: false, height: 60, color: '#FF9500', clipCount: 0, totalDuration: 0 }],
    ['effects', { role: 'effects', visible: true, expanded: true, solo: false, mute: false, height: 60, color: '#FF3B30', clipCount: 0, totalDuration: 0 }],
  ]);

  const { subscribe, set, update } = writable<{
    lanes: Map<string, any>;
    primaryLaneHeight: number;
    connectedVideoHeight: number;
    audioLaneExpandedHeight: number;
    audioLaneCollapsedHeight: number;
    roleLabelWidth: number;
  }>({
    lanes: initialLanes,
    primaryLaneHeight: 80,
    connectedVideoHeight: 60,
    audioLaneExpandedHeight: 60,
    audioLaneCollapsedHeight: 24,
    roleLabelWidth: 120,
  });

  return {
    subscribe,
    toggleVisibility(role: string) {
      update(s => {
        const lane = s.lanes.get(role);
        if (lane) lane.visible = !lane.visible;
        return s;
      });
    },

    toggleExpanded(role: string) {
      update(s => {
        const lane = s.lanes.get(role);
        if (lane) lane.expanded = !lane.expanded;
        return s;
      });
    },

    setSolo(role: string, solo: boolean) {
      update(s => {
        if (solo) {
          // Turn off solo for all other lanes
          for (const lane of s.lanes.values()) {
            lane.solo = false;
          }
        }
        const lane = s.lanes.get(role);
        if (lane) lane.solo = solo;
        return s;
      });
    },

    setMute(role: string, mute: boolean) {
      update(s => {
        const lane = s.lanes.get(role);
        if (lane) lane.mute = mute;
        return s;
      });
    },

    setHeight(role: string, height: number) {
      update(s => {
        const lane = s.lanes.get(role);
        if (lane) lane.height = Math.max(32, Math.min(200, height));
        return s;
      });
    },

    updateClipCount(role: string, count: number) {
      update(s => {
        const lane = s.lanes.get(role);
        if (lane) lane.clipCount = count;
        return s;
      });
    },

    updateFromTimeline(timeline: any) {
      // Update clip counts from timeline
      update(s => {
        // Count clips per role
        for (const lane of s.lanes.values()) {
          lane.clipCount = 0;
          lane.totalDuration = 0;
        }
        // Would count from timeline connected clips
        return s;
      });
    },
  };
}

export const audioLaneManager = createAudioLanesStore();

// Derived
export const expandedRoles = derived(audioLaneManager, $s =>
  Array.from($s.lanes.values()).filter(l => l.expanded).map(l => l.role)
);

export const visibleRoles = derived(audioLaneManager, $s =>
  Array.from($s.lanes.values()).filter(l => l.visible).map(l => l.role)
);

export const soloRoles = derived(audioLaneManager, $s =>
  Array.from($s.lanes.values()).filter(l => l.solo).map(l => l.role)
);

export const muteRoles = derived(audioLaneManager, $s =>
  Array.from($s.lanes.values()).filter(l => l.mute).map(l => l.role)
);