'use strict';

const { Board, STONE } = require('./board');
const { PatternLib } = require('./patternLib');

const RuleEngine = {
  // 统计从 (r,c) 出发，沿 (dr,dc) 方向连续同色棋子数（不含起点本身）
  countDirection(board, r, c, stone, dr, dc) {
    let count = 0;
    let nr = r + dr;
    let nc = c + dc;
    while (Board.isInBounds(nr, nc) && Board.get(board, nr, nc) === stone) {
      count++;
      nr += dr;
      nc += dc;
    }
    return count;
  },

  // 检查 (r,c) 落子后是否形成五连（横/纵/左斜/右斜四方向）
  checkWin(board, r, c, stone) {
    const directions = [
      [0, 1],   // 横
      [1, 0],   // 纵
      [1, -1],  // 左斜
      [1, 1],   // 右斜
    ];
    for (const [dr, dc] of directions) {
      const count =
        RuleEngine.countDirection(board, r, c, stone, dr, dc) +
        RuleEngine.countDirection(board, r, c, stone, -dr, -dc) +
        1; // 加上起点本身
      if (count >= 5) return true;
    }
    return false;
  },

  // 检查棋盘是否已满（平局条件）
  checkDraw(board) {
    return Board.isFull(board);
  },

  // 禁手检测（仅对黑方）：三三/四四/长连
  // 返回禁手类型字符串或 null
  checkForbidden(board, r, c) {
    // 只对黑方检查禁手
    if (Board.get(board, r, c) !== STONE.BLACK) return null;

    const directions = [[0,1],[1,0],[1,1],[1,-1]];

    // 长连禁手：黑方形成6子或以上连线
    for (const [dr, dc] of directions) {
      const count =
        RuleEngine.countDirection(board, r, c, STONE.BLACK, dr, dc) +
        RuleEngine.countDirection(board, r, c, STONE.BLACK, -dr, -dc) + 1;
      if (count >= 6) return 'overline';
    }

    // 统计活三和四的数量
    let openThreeCount = 0;
    let fourCount = 0; // 冲四 + 活四

    for (const [dr, dc] of directions) {
      const pt = PatternLib.identify(board, r, c, STONE.BLACK, dr, dc);
      if (pt === PatternLib.PATTERNS.OPEN_THREE) openThreeCount++;
      if (pt === PatternLib.PATTERNS.OPEN_FOUR || pt === PatternLib.PATTERNS.FOUR) fourCount++;
      // 五连不算禁手（已经赢了）
    }

    if (fourCount >= 2) return 'double_four';
    if (openThreeCount >= 2) return 'double_three';

    return null;
  },
};

module.exports = { RuleEngine };
