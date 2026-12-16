// Inspector store
import { writable, derived } from 'svelte/store';
import type { InspectorTab, Uuid, ColorWheel, Curve, ScopesState, LutState } from '$lib/types';

interface VideoTabState {
  transform: {
    x: number; y: number; rotation: number;
    scaleX: number; scaleY: number;
    anchorX: number; anchorY: number;
  };
  crop: { left: number; right: number; top: number; bottom: number };
  opacity: number;
  blendMode: string;
  colorCorrection: {
    exposure: number; contrast: number; saturation: number;
    temperature: number; tint: number;
    highlights: number; shadows: number;
    whites: number; blacks: number; vibrance: number;
  };
}

interface AudioTabState {
  volumeDb: number;
  pan: number;
  eqBands: EqBandState[];
  effects: AudioEffectState[];
  role: string;
  solo: boolean;
  mute: boolean;
}

interface EqBandState {
  index: number;
  enabled: boolean;
  type: 'peaking' | 'lowShelf' | 'highShelf' | 'lowPass' | 'highPass' | 'bandPass' | 'notch';
  frequency: number;
  gain: number;
  q: number;
}

interface AudioEffectState {
  name: string;
  enabled: boolean;
  parameters: Record<string, number>;
}

interface ColorTabState {
  wheels: {
    lift: ColorWheel;
    gamma: ColorWheel;
    gain: ColorWheel;
    offset: ColorWheel;
  };
  curves: CurvesState;
  scopes: ScopesState;
  lut: LutState;
}

interface CurvesState {
  rgb: Curve;
  red: Curve;
  green: Curve;
  blue: Curve;
  hueVsHue: Curve;
  hueVsSat: Curve;
  hueVsLum: Curve;
  lumVsSat: Curve;
  activeCurve: string;
}

interface Curve {
  points: { x: number; y: number }[];
  interpolation: 'linear' | 'smooth';
}

interface InspectorState {
  activeTab: InspectorTab;
  selectedItems: Uuid[];
  video: VideoTabState;
  audio: AudioTabState;
  color: ColorTabState;
  effects: {
    stack: EffectStackItem[];
    searchQuery: string;
  };
  info: InfoTabState;
  metadata: MetadataTabState;
}

interface EffectStackItem {
  id: string;
  name: string;
  enabled: boolean;
  parameters: Record<string, EffectParameter>;
}

interface EffectParameter {
  value: number | boolean | string | number[];
  min: number;
  max: number;
  default: number;
}

interface InfoTabState {
  name: string;
  duration: number;
  mediaPath: string;
  frameRate: number;
  resolution: string;
  codec: string;
  fileSize: number;
  createdDate: string;
  modifiedDate: string;
}

interface MetadataTabState {
  camera: CameraMetadata;
  audio: AudioMetadata;
  gps: GpsMetadata | null;
  custom: Record<string, string>;
}

interface CameraMetadata {
  make: string; model: string; lens: string;
  iso: number; aperture: number; shutterSpeed: string;
  focalLength: number; whiteBalance: string; colorSpace: string;
}

interface AudioMetadata {
  sampleRate: number; channels: number; bitDepth: number;
  codec: string; bitRate: number;
}

interface GpsMetadata {
  latitude: number; longitude: number; altitude: number;
}

type InspectorTab = 'video' | 'audio' | 'color' | 'effects' | 'info' | 'metadata';
type Uuid = string;

function createInspectorStore() {
  const { subscribe, set, update } = writable<InspectorState>({
    activeTab: 'video',
    selectedItems: [],
    video: {
      transform: { x: 0, y: 0, rotation: 0, scaleX: 1, scaleY: 1, anchorX: 0.5, anchorY: 0.5 },
      crop: { left: 0, right: 0, top: 0, bottom: 0 },
      opacity: 1,
      blendMode: 'normal',
      colorCorrection: { exposure: 0, contrast: 0, saturation: 1, temperature: 0, tint: 0, highlights: 0, shadows: 0, whites: 0, blacks: 0, vibrance: 0 },
    },
    audio: {
      volumeDb: 0,
      pan: 0,
      eqBands: [],
      effects: [],
      role: 'dialogue',
      solo: false,
      mute: false,
    },
    color: {
      wheels: { lift: { hue: 0, saturation: 0, luma: 0 }, gamma: { hue: 0, saturation: 0, luma: 0 }, gain: { hue: 0, saturation: 0, luma: 0 }, offset: { hue: 0, saturation: 0, luma: 0 } },
      curves: { rgb: { points: [{x:0,y:0},{x:1,y:1}], interpolation: 'smooth' }, red: { points: [{x:0,y:0},{x:1,y:1}], interpolation: 'smooth' }, green: { points: [{x:0,y:0},{x:1,y:1}], interpolation: 'smooth' }, blue: { points: [{x:0,y:0},{x:1,y:1}], interpolation: 'smooth' }, hueVsHue: { points: [], interpolation: 'smooth' }, hueVsSat: { points: [], interpolation: 'smooth' }, hueVsLum: { points: [], interpolation: 'smooth' }, lumVsSat: { points: [], interpolation: 'smooth' }, activeCurve: 'rgb' },
      scopes: { waveformEnabled: true, vectorscopeEnabled: true, histogramEnabled: false, waveformMode: 'rgbParade', vectorscopeMode: 'yuv', histogramMode: 'rgb' },
      lut: { inputLut: null, creativeLut: null, intensity: 1, inputLutStrength: 1 },
    },
    effects: { stack: [], searchQuery: '' },
    info: { name: '', duration: 0, mediaPath: '', frameRate: 30, resolution: '1920x1080', codec: '', fileSize: 0, createdDate: '', modifiedDate: '' },
    metadata: { camera: { make: '', model: '', lens: '', iso: 0, aperture: 0, shutterSpeed: '', focalLength: 0, whiteBalance: '', colorSpace: '' }, audio: { sampleRate: 48000, channels: 2, bitDepth: 24, codec: '', bitRate: 0 }, gps: null, custom: {} },
  });

  return {
    subscribe,
    setActiveTab(tab: InspectorTab) {
      update(s => ({ ...s, activeTab: tab }));
    },

    setSelection(itemIds: Uuid[]) {
      update(s => ({ ...s, selectedItems: itemIds }));
      // Load parameters for first selected item
    },

    // Video tab
    updateTransform(transform: Partial<VideoTabState['transform']>) {
      update(s => ({ ...s, video: { ...s.video, transform: { ...s.video.transform, ...transform } } }));
    },

    updateCrop(crop: Partial<VideoTabState['crop']>) {
      update(s => ({ ...s, video: { ...s.video, crop: { ...s.video.crop, ...crop } } }));
    },

    setOpacity(opacity: number) {
      update(s => ({ ...s, video: { ...s.video, opacity } }));
    },

    setBlendMode(mode: string) {
      update(s => ({ ...s, video: { ...s.video, blendMode: mode } }));
    },

    updateColorCorrection(cc: Partial<VideoTabState['colorCorrection']>) {
      update(s => ({ ...s, video: { ...s.video, colorCorrection: { ...s.video.colorCorrection, ...cc } } }));
    },

    // Audio tab
    setVolumeDb(db: number) {
      update(s => ({ ...s, audio: { ...s.audio, volumeDb: db } }));
    },

    setPan(pan: number) {
      update(s => ({ ...s, audio: { ...s.audio, pan } }));
    },

    addEqBand() {
      update(s => {
        const newBand: EqBandState = { index: s.audio.eqBands.length, enabled: true, type: 'peaking', frequency: 1000, gain: 0, q: 1 };
        return { ...s, audio: { ...s.audio, eqBands: [...s.audio.eqBands, newBand] } };
      });
    },

    updateEqBand(index: number, band: Partial<EqBandState>) {
      update(s => ({
        ...s,
        audio: { ...s.audio, eqBands: s.audio.eqBands.map((b, i) => i === index ? { ...b, ...band } : b) },
      }));
    },

    removeEqBand(index: number) {
      update(s => ({
        ...s,
        audio: { ...s.audio, eqBands: s.audio.eqBands.filter((_, i) => i !== index) },
      }));
    },

    setAudioRole(role: string) {
      update(s => ({ ...s, audio: { ...s.audio, role } }));
    },

    toggleSolo() {
      update(s => ({ ...s, audio: { ...s.audio, solo: !s.audio.solo } }));
    },

    toggleMute() {
      update(s => ({ ...s, audio: { ...s.audio, mute: !s.audio.mute } }));
    },

    // Color tab
    updateColorWheel(wheel: 'lift' | 'gamma' | 'gain' | 'offset', wheelState: Partial<ColorWheel>) {
      update(s => ({ ...s, color: { ...s.color, wheels: { ...s.color.wheels, [wheel]: { ...s.color.wheels[wheel], ...wheelState } } } }));
    },

    resetColorWheel(wheel: 'lift' | 'gamma' | 'gain' | 'offset') {
      update(s => ({ ...s, color: { ...s.color, wheels: { ...s.color.wheels, [wheel]: { hue: 0, saturation: 0, luma: 0 } } } }));
    },

    addCurvePoint(curveType: keyof CurvesState, x: number, y: number) {
      update(s => {
        if (!s.color.curves[curveType]) return s;
        const newPoints = [...s.color.curves[curveType].points, { x, y }].sort((a, b) => a.x - b.x);
        return { ...s, color: { ...s.color, curves: { ...s.color.curves, [curveType]: { ...s.color.curves[curveType], points: newPoints } } } };
      });
    },

    removeCurvePoint(curveType: keyof CurvesState, index: number) {
      update(s => {
        if (!s.color.curves[curveType] || s.color.curves[curveType].points.length <= 2) return s;
        return { ...s, color: { ...s.color, curves: { ...s.color.curves, [curveType]: { ...s.color.curves[curveType], points: s.color.curves[curveType].points.filter((_, i) => i !== index) } } } };
      });
    },

    setCurveInterpolation(curveType: keyof CurvesState, interpolation: 'linear' | 'smooth') {
      update(s => {
        if (!s.color.curves[curveType]) return s;
        return { ...s, color: { ...s.color, curves: { ...s.color.curves, [curveType]: { ...s.color.curves[curveType], interpolation } } } };
      });
    },

    setActiveCurve(curveType: string) {
      update(s => ({ ...s, color: { ...s.color, curves: { ...s.color.curves, activeCurve: curveType } } }));
    },

    toggleScope(scope: 'waveform' | 'vectorscope' | 'histogram') {
      update(s => ({ ...s, color: { ...s.color, scopes: { ...s.color.scopes, [`${scope}Enabled`]: !s.color.scopes[`${scope}Enabled` as keyof ScopesState] } } }));
    },

    setWaveformMode(mode: 'luma' | 'rgbParade' | 'yCbCrParade' | 'rgbOverlay') {
      update(s => ({ ...s, color: { ...s.color, scopes: { ...s.color.scopes, waveformMode: mode } } }));
    },

    setVectorscopeMode(mode: 'yuv' | 'yCbCr') {
      update(s => ({ ...s, color: { ...s.color, scopes: { ...s.color.scopes, vectorscopeMode: mode } } }));
    },

    setHistogramMode(mode: 'rgb' | 'luma' | 'rgbOverlay') {
      update(s => ({ ...s, color: { ...s.color, scopes: { ...s.color.scopes, histogramMode: mode } } }));
    },

    setInputLut(path: string | null) {
      update(s => ({ ...s, color: { ...s.color, lut: { ...s.color.lut, inputLut: path } } }));
    },

    setCreativeLut(path: string | null) {
      update(s => ({ ...s, color: { ...s.color, lut: { ...s.color.lut, creativeLut: path } } }));
    },

    setLutIntensity(intensity: number) {
      update(s => ({ ...s, color: { ...s.color, lut: { ...s.color.lut, intensity } } }));
    },

    // Effects tab
    addEffect(effect: EffectStackItem) {
      update(s => ({ ...s, effects: { ...s.effects, stack: [...s.effects.stack, effect] } }));
    },

    removeEffect(effectId: string) {
      update(s => ({ ...s, effects: { ...s.effects, stack: s.effects.stack.filter(e => e.id !== effectId) } }));
    },

    toggleEffect(effectId: string) {
      update(s => ({
        ...s,
        effects: { ...s.effects, stack: s.effects.stack.map(e => e.id === effectId ? { ...e, enabled: !e.enabled } : e) },
      }));
    },

    reorderEffects(fromIndex: number, toIndex: number) {
      update(s => {
        const stack = [...s.effects.stack];
        const [removed] = stack.splice(fromIndex, 1);
        stack.splice(toIndex, 0, removed);
        return { ...s, effects: { ...s.effects, stack } };
      });
    },

    setEffectsSearch(query: string) {
      update(s => ({ ...s, effects: { ...s.effects, searchQuery: query } }));
    },
  };
}

export const inspectorStore = createInspectorStore();

// Derived
export const activeInspectorTab = derived(inspectorStore, $i => $i.activeTab);
export const selectedInspectorItems = derived(inspectorStore, $i => $i.selectedItems);
export const videoTabState = derived(inspectorStore, $i => $i.video);
export const audioTabState = derived(inspectorStore, $i => $i.audio);
export const colorTabState = derived(inspectorStore, $i => $i.color);
export const effectsTabState = derived(inspectorStore, $i => $i.effects);
export const infoTabState = derived(inspectorStore, $i => $i.info);
export const metadataTabState = derived(inspectorStore, $i => $i.metadata);