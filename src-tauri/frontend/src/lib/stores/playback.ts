// Playback store
import { writable, derived } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';
import type { PlaybackState, Direction, FrameCount } from '$lib/types';

interface PlaybackStoreState {
  isPlaying: boolean;
  speed: number;
  direction: Direction;
  loopEnabled: boolean;
  currentFrame: FrameCount;
  duration: FrameCount;
  timecode: string;
}

function createPlaybackStore() {
  const { subscribe, set, update } = writable<PlaybackStoreState>({
    isPlaying: false,
    speed: 1.0,
    direction: 1,
    loopEnabled: false,
    currentFrame: 0,
    duration: 0,
    timecode: '00:00:00:00',
  });

  let animationFrame: number | null = null;
  let lastTimestamp = 0;

  return {
    subscribe,
    initialize() {
      // Listen for playback updates
      // listen('playback-update', ...)
    },

    setTimelineDuration(duration: FrameCount) {
      update(s => ({ ...s, duration }));
    },

    togglePlayPause() {
      update(s => {
        const newState = { ...s, isPlaying: !s.isPlaying };
        if (newState.isPlaying) {
          this.startPlaybackLoop();
        } else {
          this.stopPlaybackLoop();
        }
        invoke('play_pause');
        return newState;
      });
    },

    startPlaybackLoop() {
      if (animationFrame) return;
      const loop = (timestamp: number) => {
        if (!lastTimestamp) lastTimestamp = timestamp;
        const deltaTime = (timestamp - lastTimestamp) / 1000;
        lastTimestamp = timestamp;

        invoke('update_playback', { deltaTime: deltaTime as number }).then((frame: FrameCount) => {
          update(s => ({ ...s, currentFrame: frame, timecode: this.frameToTimecode(frame) }));
        });

        animationFrame = requestAnimationFrame(loop);
      };
      animationFrame = requestAnimationFrame(loop);
    },

    stopPlaybackLoop() {
      if (animationFrame) {
        cancelAnimationFrame(animationFrame);
        animationFrame = null;
        lastTimestamp = 0;
      }
    },

    shuttleJ() { invoke('shuttle_j'); },
    shuttleKTap() { invoke('shuttle_k_tap'); },
    shuttleKHoldStart() { invoke('shuttle_k_hold_start'); },
    shuttleKHoldEnd() { invoke('shuttle_k_hold_end'); },
    shuttleL() { invoke('shuttle_l'); },

    stepFrame(delta: number) {
      this.stopPlaybackLoop();
      invoke('step_frame', { timelineId: '', delta });
    },

    stepFrameLarge(delta: number) {
      this.stopPlaybackLoop();
      invoke('step_frame_large', { timelineId: '', delta });
    },

    stepSecond(delta: number) {
      this.stopPlaybackLoop();
      invoke('step_second', { timelineId: '', delta });
    },

    jumpToEditPoint(direction: Direction) {
      invoke('jump_to_edit_point', { timelineId: '', direction });
    },

    playAround(preRoll: FrameCount, postRoll: FrameCount) {
      invoke('play_around', { preRoll, postRoll });
    },

    setLoop(enabled: boolean) {
      update(s => ({ ...s, loopEnabled: enabled }));
      invoke('set_loop', { enabled });
    },

    setPlayhead(frame: FrameCount) {
      invoke('set_playhead', { timelineId: '', frame });
    },

    updateFromEvent(payload: Partial<PlaybackStoreState>) {
      update(s => ({ ...s, ...payload }));
    },

    frameToTimecode(frame: FrameCount, frameRate: number = 30): string {
      const fps = frameRate;
      const totalSeconds = frame / fps;
      const hours = Math.floor(totalSeconds / 3600);
      const minutes = Math.floor((totalSeconds % 3600) / 60);
      const seconds = Math.floor(totalSeconds % 60);
      const frames = Math.round((totalSeconds % 1) * fps);
      return `${hours.toString().padStart(2, '0')}:${minutes.toString().padStart(2, '0')}:${seconds.toString().padStart(2, '0')}:${frames.toString().padStart(2, '0')}`;
    },

    getSpeedDisplay(): string {
      let display = '⏸';
      const s = get(this);
      if (s.isPlaying) {
        if (s.speed >= 1) display = `▶ ${s.speed.toFixed(0)}x`;
        else display = `▶ 1/${(1/s.speed).toFixed(0)}x`;
      }
      return display;
    },
  };
}

export const playbackStore = createPlaybackStore();

// Derived
export const isPlaying = derived(playbackStore, $p => $p.isPlaying);
export const playbackSpeed = derived(playbackStore, $p => $p.speed);
export const playbackTimecode = derived(playbackStore, $p => $p.timecode);