// Timecode utilities

export type TimecodeFormat = 'timecode' | 'frames' | 'seconds';

export interface TimecodeParts {
  hours: number;
  minutes: number;
  seconds: number;
  frames: number;
}

export function frameToTimecode(frame: number, frameRate: number, format: TimecodeFormat = 'timecode'): string {
  switch (format) {
    case 'frames':
      return frame.toString();
    case 'seconds':
      return (frame / frameRate).toFixed(3);
    case 'timecode':
    default:
      return frameToTimecodeString(frame, frameRate);
  }
}

export function frameToTimecodeString(frame: number, frameRate: number): string {
  const totalSeconds = frame / frameRate;
  const hours = Math.floor(totalSeconds / 3600);
  const minutes = Math.floor((totalSeconds % 3600) / 60);
  const seconds = Math.floor(totalSeconds % 60);
  const frames = Math.round((totalSeconds % 1) * frameRate);

  return `${hours.toString().padStart(2, '0')}:${minutes.toString().padStart(2, '0')}:${seconds.toString().padStart(2, '0')}:${frames.toString().padStart(2, '0')}`;
}

export function timecodeToFrame(timecode: string, frameRate: number): number {
  const parts = timecode.split(':');
  if (parts.length !== 4) return 0;

  const hours = parseInt(parts[0], 10) || 0;
  const minutes = parseInt(parts[1], 10) || 0;
  const seconds = parseInt(parts[2], 10) || 0;
  const frames = parseInt(parts[3], 10) || 0;

  return ((hours * 3600 + minutes * 60 + seconds) * frameRate) + frames;
}

export function formatDuration(frames: number, frameRate: number, format: TimecodeFormat = 'timecode'): string {
  if (format === 'seconds') {
    return (frames / frameRate).toFixed(3);
  }
  return frameToTimecodeString(frames, frameRate);
}

export function parseTimecode(input: string, frameRate: number): number | null {
  // Try parsing as frames
  if (/^\d+$/.test(input)) {
    return parseInt(input, 10);
  }

  // Try parsing as seconds
  if (/^\d+(\.\d+)?$/.test(input)) {
    return Math.round(parseFloat(input) * frameRate);
  }

  // Try parsing as timecode
  const parts = input.split(':');
  if (parts.length === 4) {
    return timecodeToFrame(input, frameRate);
  }

  return null;
}

export function formatTime(frame: number, frameRate: number, showFrames = true): string {
  const totalSeconds = frame / frameRate;
  const hours = Math.floor(totalSeconds / 3600);
  const minutes = Math.floor((totalSeconds % 3600) / 60);
  const seconds = Math.floor(totalSeconds % 60);
  const frames = Math.round((totalSeconds % 1) * frameRate);

  if (showFrames) {
    return `${hours}:${minutes.toString().padStart(2, '0')}:${seconds.toString().padStart(2, '0')}.${frames.toString().padStart(2, '0')}`;
  }

  return `${hours}:${minutes.toString().padStart(2, '0')}:${seconds.toString().padStart(2, '0')}`;
}

export function addTimecodes(tc1: string, tc2: string, frameRate: number): string {
  const f1 = timecodeToFrame(tc1, frameRate);
  const f2 = timecodeToFrame(tc2, frameRate);
  return frameToTimecodeString(f1 + f2, frameRate);
}

export function subtractTimecodes(tc1: string, tc2: string, frameRate: number): string {
  const f1 = timecodeToFrame(tc1, frameRate);
  const f2 = timecodeToFrame(tc2, frameRate);
  return frameToTimecodeString(Math.max(0, f1 - f2), frameRate);
}

export function multiplyTimecode(tc: string, factor: number, frameRate: number): string {
  const f = timecodeToFrame(tc, frameRate);
  return frameToTimecodeString(Math.round(f * factor), frameRate);
}

export function timecodeToSeconds(timecode: string, frameRate: number): number {
  return timecodeToFrame(timecode, frameRate) / frameRate;
}

export function secondsToTimecode(seconds: number, frameRate: number): string {
  return frameToTimecodeString(Math.round(seconds * frameRate), frameRate);
}