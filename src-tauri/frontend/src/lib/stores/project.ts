// Project store
import { writable, derived, get } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { Project, MediaRef, Timeline, ProjectSettings, Uuid } from '$lib/types';

interface ProjectState {
  project: Project | null;
  loading: boolean;
  error: string | null;
}

function createProjectStore() {
  const { subscribe, set, update } = writable<ProjectState>({
    project: null,
    loading: false,
    error: null,
  });

  return {
    subscribe,
    async initialize() {
      update(s => ({ ...s, loading: true, error: null }));
      try {
        // Try to load last project or create new
        const project = await invoke<Project>('get_project').catch(() => null);
        if (project) {
          set({ project, loading: false, error: null });
        } else {
          await this.newProject('Untitled Project');
        }
      } catch (err) {
        set({ project: null, loading: false, error: String(err) });
      }
    },

    async newProject(name: string) {
      update(s => ({ ...s, loading: true, error: null }));
      try {
        const projectJson = await invoke<string>('new_project', { name });
        const project = JSON.parse(projectJson) as Project;
        set({ project, loading: false, error: null });
      } catch (err) {
        update(s => ({ ...s, loading: false, error: String(err) }));
        throw err;
      }
    },

    async openProject(path: string) {
      update(s => ({ ...s, loading: true, error: null }));
      try {
        const projectJson = await invoke<string>('open_project', { path });
        const project = JSON.parse(projectJson) as Project;
        set({ project, loading: false, error: null });
      } catch (err) {
        update(s => ({ ...s, loading: false, error: String(err) }));
        throw err;
      }
    },

    async saveProject(path: string) {
      try {
        await invoke('save_project_cmd', { path });
      } catch (err) {
        throw err;
      }
    },

    async importMedia(filePath: string) {
      try {
        const mediaJson = await invoke<string>('import_media', { path: filePath });
        return JSON.parse(mediaJson) as MediaRef;
      } catch (err) {
        throw err;
      }
    },

    addMedia(media: MediaRef) {
      update(s => {
        if (s.project) {
          s.project.media.push(media);
        }
      });
    },

    get activeTimelineId() {
      let id: Uuid | null = null;
      subscribe(s => { id = s.project?.activeTimeline || null; })();
      return id;
    },

    get activeTimeline(): Timeline | null {
      let timeline: Timeline | null = null;
      subscribe(s => { timeline = s.project?.timelines.get(s.project.activeTimeline) || null; })();
      return timeline;
    },
  };
}

export const projectStore = createProjectStore();

// Derived stores
export const activeTimeline = derived(projectStore, $project => $project.activeTimeline);
export const mediaPool = derived(projectStore, $project => $project.project?.media || []);
export const projectSettings = derived(projectStore, $project => $project.project?.settings);