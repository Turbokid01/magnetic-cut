// TypeScript types matching the Rust backend

export type Uuid = string;
export type FrameCount = number;
export type Timecode = string;

export type MediaType = 'video' | 'audio' | 'image';

export interface Resolution {
  width: number;
  height: number;
}

export interface MediaMetadata {
  frameRate?: number;
  resolution?: Resolution;
  audioChannels?: number;
  durationSeconds?: number;
  codec?: string;
  bitRate?: number;
}

export interface MediaRef {
  id: Uuid;
  path: string;
  mediaType: MediaType;
  duration: FrameCount;
  metadata: MediaMetadata;
}

export interface ProjectSettings {
  frameRate: number;
  resolution: Resolution;
  audioSampleRate: number;
  colorSpace: string;
}

export type Role = string;

export interface RoleDefinition {
  name: Role;
  color: string;
  isAudio: boolean;
  defaultLane: number;
  soloable: boolean;
  mutable: boolean;
}

export type ConnectionType = 'video' | 'audio' | 'title' | 'effect';

export type ToolMode = 'select' | 'position' | 'trim' | 'blade' | 'hand' | 'zoom' | 'range';

export type TrimType = 'roll' | 'slip' | 'slide' | 'extend';

export type Edge = 'start' | 'end';

export type Direction = 'forward' | 'reverse';

export interface FrameRange {
  start: FrameCount;
  end: FrameCount;
}

export interface SelectionState {
  clips: Uuid[];
  range: FrameRange | null;
  editPoints: Uuid[];
}

export interface StoryClip {
  id: Uuid;
  mediaRef: Uuid;
  name: string;
  start: FrameCount;
  duration: FrameCount;
  mediaIn: FrameCount;
  mediaOut: FrameCount;
  role: Role;
  isGap: boolean;
  gapColor?: string;
  compoundTimelineId?: Uuid;
}

export interface ConnectedClip {
  id: Uuid;
  mediaRef: Uuid;
  name: string;
  anchor: FrameCount;
  offset: FrameCount;
  offsetNegative: boolean;
  duration: FrameCount;
  mediaIn: FrameCount;
  mediaOut: FrameCount;
  role: Role;
  laneIndex: number;
  connectionType: ConnectionType;
}

export interface SecondaryStoryline {
  id: Uuid;
  anchor: FrameCount;
  offset: FrameCount;
  offsetNegative: boolean;
  clips: StoryClip[];
  laneIndex: number;
  role: Role;
}

export interface CompoundClip {
  id: Uuid;
  name: string;
  timeline: Timeline;
  mediaIn: FrameCount;
  mediaOut: FrameCount;
}

export interface PrimaryStoryline {
  id: Uuid;
  clips: StoryClip[];
}

export interface Timeline {
  id: Uuid;
  name: string;
  settings: ProjectSettings;
  primary: PrimaryStoryline;
  connectedClips: ConnectedClip[];
  secondaryStorylines: SecondaryStoryline[];
  compoundClips: CompoundClip[];
  roles: Map<Role, RoleDefinition>;
  selection: SelectionState;
  playhead: FrameCount;
  markers: Marker[];
}

export interface Marker {
  id: Uuid;
  frame: FrameCount;
  name: string;
  color: string;
  note?: string;
}

export interface Project {
  version: number;
  id: Uuid;
  name: string;
  created: string;
  modified: string;
  settings: ProjectSettings;
  media: MediaRef[];
  timelines: Map<Uuid, Timeline>;
  activeTimeline: Uuid;
  windowState: WindowState;
}

export interface WindowState {
  mediaBrowser: MediaBrowserState;
  previewViewer: PreviewViewerState;
  inspector: InspectorState;
  timeline: TimelineViewState;
}

export interface MediaBrowserState {
  viewMode: ViewMode;
  sortBy: SortBy;
  filter: MediaFilter;
  filmstripInterval: FrameCount;
  selectedClips: Uuid[];
  browserInPoint: FrameCount | null;
  browserOutPoint: FrameCount | null;
}

export type ViewMode = 'list' | 'filmstrip' | 'grid';
export type SortBy = 'name' | 'date' | 'duration' | 'type';

export interface MediaFilter {
  mediaType?: MediaType;
  keyword?: string;
  rating?: 'favorite' | 'rejected' | 'none';
}

export type Rating = 'favorite' | 'rejected' | 'none';

export interface PreviewViewerState {
  source: ViewerSource;
  timecodeFormat: TimecodeFormat;
  showTimecode: boolean;
  transport: TransportState;
  overlays: OverlayState;
  playbackQuality: PlaybackQuality;
  colorSpace: string;
  lut: string | null;
}

export type ViewerSource = 'timeline' | 'browser' | 'source';
export type TimecodeFormat = 'timecode' | 'frames' | 'seconds';

export interface TransportState {
  playhead: FrameCount;
  duration: FrameCount;
  inPoint: FrameCount | null;
  outPoint: FrameCount | null;
  loopPlayback: boolean;
}

export interface OverlayState {
  safeZones: boolean;
  guides: boolean;
  audioMeters: boolean;
  timecodeBurnIn: boolean;
}

export type PlaybackQuality = 'full' | 'half' | 'proxy';

export interface InspectorState {
  activeTab: InspectorTab;
  selectedItems: Uuid[];
}

export type InspectorTab = 'video' | 'audio' | 'color' | 'effects' | 'info' | 'metadata';

export interface TimelineViewState {
  zoomLevel: number;
  minZoom: number;
  maxZoom: number;
  scrollX: FrameCount;
  showAudioLanes: boolean;
  expandedRoles: Role[];
  laneHeights: Map<Role, number>;
  showWaveforms: boolean;
  showFilmstrips: boolean;
  clipNameVisibility: ClipNameVisibility;
  playheadPosition: FrameCount;
  playheadLocked: boolean;
  selection: SelectionState;
  skimPosition: FrameCount | null;
  markers: Marker[];
}

export type ClipNameVisibility = 'always' | 'auto' | 'never';

export interface Thumbnail {
  frame: FrameCount;
  imageData: string; // base64
  width: number;
  height: number;
  mediaId: string;
}