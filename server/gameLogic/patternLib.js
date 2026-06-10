'use strict';

const { Board, STONE } = require('./board');

const SCORE_TABLE = {
  five:         100000,
  open_four:     10000,
  four:           1000,
  open_three:      500,
  three:           100,
  double_four:   50000,
  double_three:   5000,
  two:              10,
  jump_four:       800,
  jump_three:      300,
};

const PatternLib = {
  PATTERNS: {
    FIVE:         'five',
    OPEN_FOUR:    'open_four',
    FOUR:         'four',
    OPEN_THREE:   'open_three',
    THREE:        'three',
    DOUBLE_THREE: 'double_three',
    DOUBLE_FOUR:  'double_four',
    TWO:          'two',
    JUMP_FOUR:    'jump_four',
    JUMP_THREE:   'jump_three',
  },

  // 识别从 (r,c) 出发沿 (dr,dc) 方向的棋型（含跳棋型）
  identify(board, r, c, stone, dr, dc) {
    // 统计正方向连续同色子数（不含起点）
    let fwd = 0;
    let nr = r + dr, nc = c + dc;
    while (Board.isInBounds(nr, nc) && Board.get(board, nr, nc) === stone) {
      fwd++;
      nr += dr;
      nc += dc;
    }
    const fwdOpen = Board.isInBounds(nr, nc) && Board.get(board, nr, nc) === STONE.EMPTY;
    // 正方向跳一格后是否还有同色子
    const fwdJumpR = nr + dr, fwdJumpC = nc + dc;
    const fwdJump = fwdOpen && Board.isInBounds(fwdJumpR, fwdJumpC) && Board.get(board, fwdJumpR, fwdJumpC) === stone;

    // 统计反方向连续同色子数（不含起点）
    let bwd = 0;
    let pr = r - dr, pc = c - dc;
    while (Board.isInBounds(pr, pc) && Board.get(board, pr, pc) === stone) {
      bwd++;
      pr -= dr;
      pc -= dc;
    }
    const bwdOpen = Board.isInBounds(pr, pc) && Board.get(board, pr, pc) === STONE.EMPTY;
    const bwdJumpR = pr - dr, bwdJumpC = pc - dc;
    const bwdJump = bwdOpen && Board.isInBounds(bwdJumpR, bwdJumpC) && Board.get(board, bwdJumpR, bwdJumpC) === stone;

    const total = fwd + bwd + 1;
    const openEnds = (fwdOpen ? 1 : 0) + (bwdOpen ? 1 : 0);

    if (total >= 5) return PatternLib.PATTERNS.FIVE;

    if (total === 4) {
      if (openEnds === 2) return PatternLib.PATTERNS.OPEN_FOUR;
      if (openEnds === 1) return PatternLib.PATTERNS.FOUR;
      return null;
    }

    if (total === 3) {
      // 跳冲四：3连 + 一端空 + 跳一格有同色子 → 实际4子（跳）
      if (fwdJump || bwdJump) return PatternLib.PATTERNS.JUMP_FOUR;
      if (openEnds === 2) return PatternLib.PATTERNS.OPEN_THREE;
      if (openEnds === 1) return PatternLib.PATTERNS.THREE;
      return null;
    }

    if (total === 2) {
      // 跳活三：2连 + 一端空 + 跳一格有同色子
      if (fwdJump || bwdJump) return PatternLib.PATTERNS.JUMP_THREE;
      if (openEnds === 2) return PatternLib.PATTERNS.TWO;
      return null;
    }

    return null;
  },

  // 根据棋型返回分值
  score(patternType) {
    return SCORE_TABLE[patternType] ?? 0;
  },

  // 计算棋盘上某方棋子的总评估分
  evaluateBoard(board, stone) {
    const directions = [[0,1],[1,0],[1,1],[1,-1]];
    let total = 0;
    for (let r = 0; r < Board.SIZE; r++) {
      for (let c = 0; c < Board.SIZE; c++) {
        if (Board.get(board, r, c) === stone) {
          for (const [dr, dc] of directions) {
            const pt = PatternLib.identify(board, r, c, stone, dr, dc);
            if (pt) total += PatternLib.score(pt);
          }
        }
      }
    }
    return total;
  },

  // 快速评估单个落子点的启发式分数（用于移动排序）
  scoreMove(board, r, c, stone) {
    const opp = stone === STONE.BLACK ? STONE.WHITE : STONE.BLACK;
    const dirs = [[0,1],[1,0],[1,1],[1,-1]];
    let s = 0;
    const b = Board.set(board, r, c, stone);
    for (const [dr, dc] of dirs) {
      const pt = PatternLib.identify(b, r, c, stone, dr, dc);
      if (pt) s += PatternLib.score(pt) * 2;
    }
    const bo = Board.set(board, r, c, opp);
    for (const [dr, dc] of dirs) {
      const pt = PatternLib.identify(bo, r, c, opp, dr, dc);
      if (pt) s += PatternLib.score(pt);
    }
    return s;
  },
};

module.exports = { PatternLib, SCORE_TABLE };
