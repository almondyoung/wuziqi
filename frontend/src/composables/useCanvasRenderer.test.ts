import { describe, expect, it } from 'vitest';
import { ref } from 'vue';
import { Stone } from '@/types';
import { useCanvasRenderer, type RenderOptions } from './useCanvasRenderer';

const TEST_THEME: RenderOptions = {
  cellSize: 10,
  padding: 5,
  bgColor: '#000000',
  lineColor: '#111111',
  blackColor: '#222222',
  whiteColor: '#eeeeee',
  starColor: '#333333',
  lastMoveColor: '#444444',
  hintColor: '#555555',
};

interface FakeCanvas {
  width: number;
  height: number;
  getContext: (kind: string) => FakeContext | null;
  getBoundingClientRect: () => { left: number; top: number; width: number; height: number };
}

interface FakeContext {
  fillStyle: unknown;
  strokeStyle: unknown;
  lineWidth: number;
  font: string;
  textAlign: string;
  textBaseline: string;
  fillRect: () => void;
  beginPath: () => void;
  moveTo: () => void;
  lineTo: () => void;
  stroke: () => void;
  arc: () => void;
  fill: () => void;
  save: () => void;
  restore: () => void;
  fillText: () => void;
  createRadialGradient: () => { addColorStop: () => void };
}

function fakeContext(): FakeContext {
  const noop = () => undefined;
  return {
    fillStyle: '',
    strokeStyle: '',
    lineWidth: 0,
    font: '',
    textAlign: '',
    textBaseline: '',
    fillRect: noop,
    beginPath: noop,
    moveTo: noop,
    lineTo: noop,
    stroke: noop,
    arc: noop,
    fill: noop,
    save: noop,
    restore: noop,
    fillText: noop,
    createRadialGradient: () => ({ addColorStop: noop }),
  };
}

function fakeCanvas(): FakeCanvas {
  const canvas = {
    width: 0,
    height: 0,
    getContext: (kind: string) => (kind === '2d' ? fakeContext() : null),
    getBoundingClientRect: () => ({
      left: 10,
      top: 20,
      width: canvas.width,
      height: canvas.height,
    }),
  };
  return canvas;
}

function emptyBoard(): Stone[][] {
  return Array.from({ length: 15 }, () =>
    Array.from({ length: 15 }, () => Stone.Empty),
  );
}

describe('useCanvasRenderer', () => {
  it('initializes after a Vue ref receives its mounted canvas', () => {
    const canvasRef = ref<HTMLCanvasElement | null>(null);
    const renderer = useCanvasRenderer(canvasRef, TEST_THEME);
    const canvas = fakeCanvas();

    renderer.init();
    expect(renderer.ctx.value).toBeNull();

    canvasRef.value = canvas as unknown as HTMLCanvasElement;
    renderer.init();

    expect(canvas.width).toBe(150);
    expect(canvas.height).toBe(150);
    expect(renderer.ctx.value).not.toBeNull();
  });

  it('maps pointer coordinates using the current mounted canvas ref', () => {
    const canvasRef = ref<HTMLCanvasElement | null>(fakeCanvas() as unknown as HTMLCanvasElement);
    const renderer = useCanvasRenderer(canvasRef, TEST_THEME);

    renderer.init();

    expect(renderer.pixelToBoard(95, 105)).toEqual({ r: 8, c: 8 });
    expect(renderer.pixelToBoard(0, 0)).toBeNull();
  });

  it('still supports callers that pass a raw canvas element', () => {
    const canvas = fakeCanvas();
    const renderer = useCanvasRenderer(canvas as unknown as HTMLCanvasElement, TEST_THEME);
    const board = emptyBoard();
    board[7][7] = Stone.Black;

    renderer.init();
    renderer.render(board, { r: 7, c: 7 }, { r: 8, c: 8 });

    expect(canvas.width).toBe(150);
    expect(renderer.ctx.value).not.toBeNull();
  });
});
