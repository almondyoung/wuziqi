import { ref, unref } from 'vue';
import type { Ref } from 'vue';
import type { Stone } from '@/types';
import { BOARD_SIZE } from '@/types';

/// Canvas 渲染选项
export interface RenderOptions {
  cellSize: number;
  padding: number;
  bgColor: string;
  lineColor: string;
  blackColor: string;
  whiteColor: string;
  starColor: string;
  lastMoveColor: string;
  hintColor: string;
}

/// 默认科技暗色主题
export const DARK_THEME: RenderOptions = {
  cellSize: 36,
  padding: 24,
  bgColor: '#1a1a2e',
  lineColor: '#4a4a7a',
  blackColor: '#0a0a1a',
  whiteColor: '#e8e8f0',
  starColor: '#7ec8e3',
  lastMoveColor: '#ff6b6b',
  hintColor: '#ffd93d',
};

/// Canvas 渲染器
export function useCanvasRenderer(
  canvasRef: HTMLCanvasElement | null | Ref<HTMLCanvasElement | null>,
  options: RenderOptions = DARK_THEME,
) {
  const ctx = ref<CanvasRenderingContext2D | null>(null);
  const canvasWidth = ref(0);
  const canvasHeight = ref(0);

  const getCanvas = () => unref(canvasRef);

  // 初始化
  function init() {
    const canvas = getCanvas();
    if (!canvas) return;
    const c = canvas.getContext('2d');
    if (!c) return;
    ctx.value = c;
    const px = options.padding * 2 + options.cellSize * (BOARD_SIZE - 1);
    canvas.width = px;
    canvas.height = px;
    canvasWidth.value = px;
    canvasHeight.value = px;
  }

  // 绘制棋盘
  function render(
    board: Stone[][],
    lastMove?: { r: number; c: number },
    hint?: { r: number; c: number },
    moveHistory?: { r: number; c: number; stone: Stone; moveNo: number }[],
    showStepNumbers: boolean = false,
  ) {
    if (!ctx.value || !getCanvas()) return;
    const c = ctx.value;

    // 背景
    c.fillStyle = options.bgColor;
    c.fillRect(0, 0, canvasWidth.value, canvasHeight.value);

    // 网格线
    c.strokeStyle = options.lineColor;
    c.lineWidth = 1;
    for (let i = 0; i < BOARD_SIZE; i++) {
      const x = options.padding + i * options.cellSize;
      const y = options.padding + i * options.cellSize;
      c.beginPath();
      c.moveTo(x, options.padding);
      c.lineTo(x, options.padding + (BOARD_SIZE - 1) * options.cellSize);
      c.stroke();
      c.beginPath();
      c.moveTo(options.padding, y);
      c.lineTo(options.padding + (BOARD_SIZE - 1) * options.cellSize, y);
      c.stroke();
    }

    // 星位标记（天元 + 四角）
    const starPoints = [
      [7, 7], [3, 3], [3, 11], [11, 3], [11, 11],
    ];
    c.fillStyle = options.starColor;
    for (const [row, col] of starPoints) {
      const x = options.padding + col * options.cellSize;
      const y = options.padding + row * options.cellSize;
      c.beginPath();
      c.arc(x, y, 3, 0, Math.PI * 2);
      c.fill();
    }

    // 棋子
    for (let r = 0; r < BOARD_SIZE; r++) {
      for (let c = 0; c < BOARD_SIZE; c++) {
        const stone = board[r][c];
        if (stone === 0) continue;

        let stepNo: number | undefined = undefined;
        if (showStepNumbers && moveHistory) {
          const record = moveHistory.find((m) => m.r === r && m.c === c);
          if (record) {
            stepNo = record.moveNo;
          }
        }

        drawStone(r, c, stone, stepNo);
      }
    }

    // 最后一步标记
    if (lastMove) {
      const x = options.padding + lastMove.c * options.cellSize;
      const y = options.padding + lastMove.r * options.cellSize;
      c.fillStyle = options.lastMoveColor;
      c.beginPath();
      c.arc(x, y, 5, 0, Math.PI * 2);
      c.fill();
    }

    // AI 提示
    if (hint) {
      const x = options.padding + hint.c * options.cellSize;
      const y = options.padding + hint.r * options.cellSize;
      c.strokeStyle = options.hintColor;
      c.lineWidth = 3;
      c.beginPath();
      c.arc(x, y, options.cellSize / 2 - 2, 0, Math.PI * 2);
      c.stroke();
    }
  }

  // 绘制单个棋子
  function drawStone(r: number, c: number, stone: Stone, stepNo?: number) {
    const ctxt = ctx.value!;
    const x = options.padding + c * options.cellSize;
    const y = options.padding + r * options.cellSize;
    const radius = options.cellSize / 2 - 2;

    // 发光效果
    ctxt.save();
    ctxt.beginPath();
    ctxt.arc(x, y, radius, 0, Math.PI * 2);

    if (stone === 1) {
      // 黑子：渐变
      const grad = ctxt.createRadialGradient(x - 4, y - 4, 2, x, y, radius);
      grad.addColorStop(0, '#3a3a5a');
      grad.addColorStop(1, options.blackColor);
      ctxt.fillStyle = grad;
    } else {
      // 白子：渐变
      const grad = ctxt.createRadialGradient(x - 4, y - 4, 2, x, y, radius);
      grad.addColorStop(0, '#ffffff');
      grad.addColorStop(1, options.whiteColor);
      ctxt.fillStyle = grad;
      ctxt.strokeStyle = '#6a6a8a';
      ctxt.lineWidth = 1;
      ctxt.stroke();
    }

    ctxt.fill();

    // 绘制步数数字
    if (stepNo !== undefined) {
      ctxt.fillStyle = stone === 1 ? '#e8e8f0' : '#0a0a1a';
      ctxt.font = `bold ${Math.max(9, Math.floor(options.cellSize * 0.38))}px sans-serif`;
      ctxt.textAlign = 'center';
      ctxt.textBaseline = 'middle';
      ctxt.fillText(stepNo.toString(), x, y);
    }

    ctxt.restore();
  }

  // 将像素坐标转换为棋盘位置
  function pixelToBoard(px: number, py: number): { r: number; c: number } | null {
    const canvas = getCanvas();
    if (!canvas) return null;
    const rect = canvas.getBoundingClientRect();
    const scaleX = canvasWidth.value / rect.width;
    const scaleY = canvasHeight.value / rect.height;

    const x = (px - rect.left) * scaleX;
    const y = (py - rect.top) * scaleY;

    const c = Math.round((x - options.padding) / options.cellSize);
    const r = Math.round((y - options.padding) / options.cellSize);

    if (r < 0 || r >= BOARD_SIZE || c < 0 || c >= BOARD_SIZE) return null;
    return { r, c };
  }

  return {
    ctx, init, render, drawStone, pixelToBoard,
  };
}
