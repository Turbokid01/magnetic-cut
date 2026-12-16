<script lang="ts">
  import { timelineStore } from '$lib/stores/timeline';
  import { playbackStore } from '$lib/stores/playback';
  import { selectionStore } from '$lib/stores/selection';
  import { projectStore } from '$lib/stores/project';
  import { formatTimecode } from '$lib/utils/timecode';
  import { onMount, onDestroy } from 'svelte';

  let canvasElement: HTMLCanvasElement | null = null;
  let canvasContext: CanvasRenderingContext2D | null = null;
  let animationFrame: number | null = null;

  let viewState = $derived.by(() => {
    let vs: any = null;
    timelineStore.subscribe(s => vs = s.viewState)();
    return vs;
  });

  let toolMode = $derived.by(() => {
    let mode = 'select';
    timelineStore.subscribe(t => mode = t.toolMode)();
    return mode;
  });

  let duration = $derived.by(() => {
    let d = 0;
    timelineStore.subscribe(t => d = t.duration)();
    return d;
  });

  let editPoints = $derived.by(() => {
    let ep: number[] = [];
    timelineStore.subscribe(t => ep = t.editPoints)();
    return ep;
  });

  let playheadPosition = $derived.by(() => {
    let p = 0;
    playbackStore.subscribe(p => p = p.currentFrame)();
    return p;
  });

  let selectedClips = $derived.by(() => {
    let clips: string[] = [];
    selectionStore.subscribe(s => clips = s.items)();
    return clips;
  });

  let timelineWidth = 0;
  let timelineHeight = 300;

  function formatTimecode(frame: number): string {
    return formatTimecode(frame, 30);
  }

  function frameToX(frame: number): number {
    if (!viewState) return 0;
    return ((frame - viewState.scrollX) / viewState.zoomLevel);
  }

  function xToFrame(x: number): number {
    if (!viewState) return 0;
    return Math.round(viewState.scrollX + x * viewState.zoomLevel);
  }

  function durationToWidth(frames: number): number {
    if (!viewState) return 0;
    return frames / viewState.zoomLevel;
  }

  onMount(() => {
    if (canvasElement) {
      canvasContext = canvasElement.getContext('2d');
      canvasElement.width = canvasElement.clientWidth * window.devicePixelRatio;
      canvasElement.height = canvasElement.clientHeight * window.devicePixelRatio;
      canvasContext.scale(window.devicePixelRatio, window.devicePixelRatio);
      timelineWidth = canvasElement.clientWidth;
      timelineHeight = canvasElement.clientHeight;
      startRenderLoop();
    }
  });

  onDestroy(() => {
    if (animationFrame) cancelAnimationFrame(animationFrame);
  });

  function startRenderLoop() {
    const render = () => {
      if (canvasContext && canvasElement) {
        drawTimeline();
      }
      animationFrame = requestAnimationFrame(render);
    };
    animationFrame = requestAnimationFrame(render);
  }

  function drawTimeline() {
    if (!canvasContext || !canvasElement || !viewState) return;

    const ctx = canvasContext;
    const width = canvasElement.clientWidth;
    const height = canvasElement.clientHeight;

    // Clear
    ctx.clearRect(0, 0, width, height);
    ctx.fillStyle = '#1a1a1d';
    ctx.fillRect(0, 0, width, height);

    // Ruler
    drawRuler(ctx, width);

    // Primary storyline
    drawPrimaryStoryline(ctx, width, height);

    // Edit points
    drawEditPoints(ctx, width, height);

    // Playhead
    drawPlayhead(ctx, width, height);

    // Selection
    drawSelection(ctx, width, height);
  }

  function drawRuler(ctx: CanvasRenderingContext2D, width: number) {
    if (!viewState) return;

    const rulerHeight = 32;
    ctx.fillStyle = '#151518';
    ctx.fillRect(0, 0, width, rulerHeight);

    ctx.strokeStyle = '#3a3a40';
    ctx.lineWidth = 1;

    const fps = 30;
    const majorInterval = fps;
    const minorInterval = 10;

    const startFrame = viewState.scrollX;
    const endFrame = startFrame + width * viewState.zoomLevel;

    // Major ticks (seconds)
    const firstMajor = Math.ceil(startFrame / majorInterval) * majorInterval;
    for (let frame = firstMajor; frame < endFrame; frame += majorInterval) {
      const x = frameToX(frame);
      ctx.beginPath();
      ctx.moveTo(x, 0);
      ctx.lineTo(x, rulerHeight);
      ctx.stroke();

      // Timecode label
      ctx.fillStyle = '#ccc';
      ctx.font = '10px "JetBrains Mono", monospace';
      ctx.textAlign = 'center';
      ctx.fillText(formatTimecode(frame), x, rulerHeight - 4);
    }

    // Minor ticks
    const firstMinor = Math.ceil(startFrame / minorInterval) * minorInterval;
    for (let frame = firstMinor; frame < endFrame; frame += minorInterval) {
      if (frame % majorInterval === 0) continue;
      const x = frameToX(frame);
      ctx.beginPath();
      ctx.moveTo(x, rulerHeight * 0.5);
      ctx.lineTo(x, rulerHeight);
      ctx.stroke();
    }
  }

  function drawPrimaryStoryline(ctx: CanvasRenderingContext2D, width: number, height: number) {
    if (!viewState) return;

    const rulerHeight = 32;
    const laneY = rulerHeight;
    const laneHeight = 80;

    // Lane background
    ctx.fillStyle = '#151518';
    ctx.fillRect(0, laneY, width, laneHeight);

    // Lane divider
    ctx.strokeStyle = '#3a3a40';
    ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.moveTo(0, laneY + laneHeight);
    ctx.lineTo(width, laneY + laneHeight);
    ctx.stroke();

    // Would draw clips here
    // For now, draw placeholder
    ctx.fillStyle = '#007aff';
    ctx.fillRect(100, laneY + 4, 200, laneHeight - 8);

    // Clip label
    ctx.fillStyle = 'white';
    ctx.font = '12px Inter, sans-serif';
    ctx.fillText('Sample Clip', 110, laneY + laneHeight / 2 + 4);
  }

  function drawEditPoints(ctx: CanvasRenderingContext2D, width: number, height: number) {
    if (!viewState) return;

    const rulerHeight = 32;
    ctx.strokeStyle = '#888';
    ctx.lineWidth = 1;
    ctx.setLineDash([4, 4]);

    for (const frame of editPoints) {
      if (frame < viewState.scrollX || frame > viewState.scrollX + width * viewState.zoomLevel) continue;
      const x = frameToX(frame);
      ctx.beginPath();
      ctx.moveTo(x, rulerHeight);
      ctx.lineTo(x, height);
      ctx.stroke();
    }

    ctx.setLineDash([]);
  }

  function drawPlayhead(ctx: CanvasRenderingContext2D, width: number, height: number) {
    if (!viewState) return;

    const frame = playheadPosition;
    if (frame < viewState.scrollX || frame > viewState.scrollX + width * viewState.zoomLevel) return;

    const x = frameToX(frame);
    ctx.strokeStyle = '#ff6600';
    ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.moveTo(x, 0);
    ctx.lineTo(x, height);
    ctx.stroke();

    // Playhead triangle at top
    ctx.fillStyle = '#ff6600';
    ctx.beginPath();
    ctx.moveTo(x - 6, 0);
    ctx.lineTo(x + 6, 0);
    ctx.lineTo(x, 10);
    ctx.closePath();
    ctx.fill();
  }

  function drawSelection(ctx: CanvasRenderingContext2D, width: number, height: number) {
    if (!viewState) return;

    // Would draw selection rectangles
    // For now, skip
  }

  // Event handlers
  function handleWheel(event: WheelEvent) {
    event.preventDefault();
    if (event.shiftKey) {
      // Zoom
      const zoomCenter = event.offsetX;
      const zoomFactor = event.deltaY > 0 ? 0.9 : 1.1;
      const newZoom = Math.max(viewState.minZoom, Math.min(viewState.maxZoom, viewState.zoomLevel * zoomFactor));
      const frameAtCenter = viewState.scrollX + zoomCenter * viewState.zoomLevel;
      const newScrollX = frameAtCenter - zoomCenter * newZoom;
      timelineStore.setViewState({ zoomLevel: newZoom, scrollX: Math.max(0, newScrollX) });
    } else if (event.altKey || event.metaKey) {
      // Horizontal scroll
      timelineStore.setViewState({ scrollX: Math.max(0, viewState.scrollX - event.deltaX) });
    } else {
      // Vertical scroll (not implemented)
    }
  }

  function handleMouseDown(event: MouseEvent) {
    // Handle selection, dragging, etc.
  }

  function handleMouseMove(event: MouseEvent) {
    // Update hover
  }

  function handleMouseUp(event: MouseEvent) {
    // End drag
  }

  function handleDoubleClick(event: MouseEvent) {
    // Open clip in viewer
  }
</script>

<div class="timeline" tabindex="0">
  <canvas
    bind:this={canvasElement}
    class="timeline-canvas"
    on:wheel={handleWheel}
    on:mousedown={handleMouseDown}
    on:mousemove={handleMouseMove}
    on:mouseup={handleMouseUp}
    on:dblclick={handleDoubleClick}
    on:contextmenu={(e) => e.preventDefault()}
  ></canvas>

  <div class="timeline-status-bar">
    <span class="status-item">
      <span class="status-label">Zoom:</span>
      <span class="status-value">{viewState?.zoomLevel.toFixed(1) || '30'}x</span>
    </span>
    <span class="status-item">
      <span class="status-label">Tool:</span>
      <span class="status-value">{toolMode}</span>
    </span>
    <span class="status-item">
      <span class="status-label">Frame:</span>
      <span class="status-value">{$playbackStore.currentFrame} / {duration}</span>
    </span>
    <span class="status-item">
      <span class="status-label">Selection:</span>
      <span class="status-value">{selectedClips.length} clips</span>
    </span>
  </div>
</div>

<style>
  .timeline {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-height: 150px;
    background: #1a1a1d;
    border-top: 1px solid var(--border-color);
    overflow: hidden;
  }

  .timeline-canvas {
    flex: 1;
    width: 100%;
    height: 100%;
    display: block;
    cursor: crosshair;
  }

  .timeline:focus .timeline-canvas {
    outline: 2px solid var(--accent-blue);
    outline-offset: -2px;
  }

  .timeline-status-bar {
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 4px 12px;
    background: var(--bg-tertiary);
    border-top: 1px solid var(--border-color);
    font-size: 11px;
    font-family: var(--font-mono);
  }

  .status-item {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .status-label {
    color: var(--fg-muted);
    text-transform: uppercase;
    font-size: 10px;
  }

  .status-value {
    color: var(--fg-primary);
    font-weight: 500;
  }
</style>