'use strict';

const { Board, STONE } = require('./board');
const { PatternLib, SCORE_TABLE } = require('./patternLib');
const { RuleEngine } = require('./ruleEngine');

const DIFFICULTY = { EASY: 'easy', MEDIUM: 'medium', HARD: 'hard' };
const DEPTH_MAP = { easy: 2, medium: 3, hard: 4 };

const AIEngine = {
  // 置换表（Transposition Table）：缓存已计算局面
  _ttable: new Map(),
  _ttableMaxSize: 500000,

  // 清空置换表（每次 getBestMoveSync 调用前清空）
  _clearTT() {
    AIEngine._ttable.clear();
  },

  // 生成棋盘哈希键（Zobrist-lite：用棋子位置字符串）
  _boardKey(board) {
    let key = '';
    for (let r = 0; r < Board.SIZE; r++) {
      for (let c = 0; c < Board.SIZE; c++) {
        const v = board[r][c];
        if (v !== 0) key += r * 15 + c + ':' + v + ',';
      }
    }
    return key;
  },

  // 生成候选落子点：已有棋子周围 2 格范围内的空格（去重）
  // 若棋盘为空，返回中心点 {r:7, c:7}
  _getCandidates(board) {
    const candidates = new Set();
    let hasStone = false;

    for (let r = 0; r < Board.SIZE; r++) {
      for (let c = 0; c < Board.SIZE; c++) {
        if (Board.get(board, r, c) !== STONE.EMPTY) {
          hasStone = true;
          for (let dr = -2; dr <= 2; dr++) {
            for (let dc = -2; dc <= 2; dc++) {
              if (dr === 0 && dc === 0) continue;
              const nr = r + dr;
              const nc = c + dc;
              if (Board.isInBounds(nr, nc) && Board.isEmpty(board, nr, nc)) {
                candidates.add(nr * Board.SIZE + nc);
              }
            }
          }
        }
      }
    }

    if (!hasStone) return [{ r: 7, c: 7 }];

    return Array.from(candidates).map(key => ({
      r: Math.floor(key / Board.SIZE),
      c: key % Board.SIZE,
    }));
  },

  // 移动排序：按启发式分数降序排列候选点
  _sortCandidates(board, candidates, stone) {
    const scored = candidates.map(({ r, c }) => ({
      r, c,
      score: PatternLib.scoreMove(board, r, c, stone),
    }));
    scored.sort((a, b) => b.score - a.score);
    return scored;
  },

  // 棋盘评估函数：AI方得分 - 对手方得分（防守权重略高于进攻）
  _evaluate(board, aiStone) {
    const opponentStone = aiStone === STONE.BLACK ? STONE.WHITE : STONE.BLACK;
    return PatternLib.evaluateBoard(board, aiStone) - PatternLib.evaluateBoard(board, opponentStone) * 1.1;
  },

  // VCF（Victory by Continuous Fours）必胜搜索
  // 搜索是否存在连续冲四/活四序列直接获胜
  // maxDepth: 最大搜索层数（每层=一次冲四+对手防守）
  _vcfSearch(board, stone, maxDepth) {
    if (maxDepth <= 0) return null;
    const opp = stone === STONE.BLACK ? STONE.WHITE : STONE.BLACK;
    const candidates = AIEngine._getCandidates(board);
    const dirs = [[0,1],[1,0],[1,1],[1,-1]];

    for (const { r, c } of candidates) {
      const nb = Board.set(board, r, c, stone);
      // 直接五连
      if (RuleEngine.checkWin(nb, r, c, stone)) return { r, c };

      // 检查是否形成冲四或活四
      let isFour = false;
      for (const [dr, dc] of dirs) {
        const pt = PatternLib.identify(nb, r, c, stone, dr, dc);
        if (pt === PatternLib.PATTERNS.OPEN_FOUR || pt === PatternLib.PATTERNS.FOUR ||
            pt === PatternLib.PATTERNS.JUMP_FOUR) {
          isFour = true;
          break;
        }
      }
      if (!isFour) continue;

      // 对手必须防守（找所有能阻止五连的位置）
      const defMoves = AIEngine._getDefenseMoves(nb, stone);
      if (defMoves.length === 0) return { r, c }; // 对手无法防守

      // 对手每个防守位置都递归检查
      let allWin = true;
      for (const def of defMoves) {
        const nb2 = Board.set(nb, def.r, def.c, opp);
        const cont = AIEngine._vcfSearch(nb2, stone, maxDepth - 1);
        if (!cont) { allWin = false; break; }
      }
      if (allWin) return { r, c };
    }
    return null;
  },

  // 获取对手必须防守的位置（阻止 stone 方五连）
  _getDefenseMoves(board, stone) {
    const candidates = AIEngine._getCandidates(board);
    const defMoves = [];
    for (const { r, c } of candidates) {
      const nb = Board.set(board, r, c, stone);
      if (RuleEngine.checkWin(nb, r, c, stone)) {
        defMoves.push({ r, c });
      }
    }
    return defMoves;
  },

  // Minimax + Alpha-Beta 剪枝 + 置换表
  _minimax(board, depth, alpha, beta, isMaximizing, aiStone) {
    const opponentStone = aiStone === STONE.BLACK ? STONE.WHITE : STONE.BLACK;
    const currentStone = isMaximizing ? aiStone : opponentStone;

    // 置换表查询
    const ttKey = AIEngine._boardKey(board) + ':' + depth + ':' + (isMaximizing ? 1 : 0);
    const cached = AIEngine._ttable.get(ttKey);
    if (cached !== undefined) return cached;

    if (depth === 0) {
      const val = AIEngine._evaluate(board, aiStone);
      if (AIEngine._ttable.size < AIEngine._ttableMaxSize) AIEngine._ttable.set(ttKey, val);
      return val;
    }

    const candidates = AIEngine._getCandidates(board);
    if (candidates.length === 0) {
      const val = AIEngine._evaluate(board, aiStone);
      if (AIEngine._ttable.size < AIEngine._ttableMaxSize) AIEngine._ttable.set(ttKey, val);
      return val;
    }

    // 移动排序
    const sorted = AIEngine._sortCandidates(board, candidates, currentStone);

    let result;
    if (isMaximizing) {
      let maxVal = -Infinity;
      for (const { r, c } of sorted) {
        const newBoard = Board.set(board, r, c, currentStone);
        if (RuleEngine.checkWin(newBoard, r, c, currentStone)) {
          result = SCORE_TABLE.five + depth * 10; // 越快赢分越高
          if (AIEngine._ttable.size < AIEngine._ttableMaxSize) AIEngine._ttable.set(ttKey, result);
          return result;
        }
        const val = AIEngine._minimax(newBoard, depth - 1, alpha, beta, false, aiStone);
        maxVal = Math.max(maxVal, val);
        alpha = Math.max(alpha, val);
        if (beta <= alpha) break;
      }
      result = maxVal;
    } else {
      let minVal = Infinity;
      for (const { r, c } of sorted) {
        const newBoard = Board.set(board, r, c, currentStone);
        if (RuleEngine.checkWin(newBoard, r, c, currentStone)) {
          result = -(SCORE_TABLE.five + depth * 10);
          if (AIEngine._ttable.size < AIEngine._ttableMaxSize) AIEngine._ttable.set(ttKey, result);
          return result;
        }
        const val = AIEngine._minimax(newBoard, depth - 1, alpha, beta, true, aiStone);
        minVal = Math.min(minVal, val);
        beta = Math.min(beta, val);
        if (beta <= alpha) break;
      }
      result = minVal;
    }

    if (AIEngine._ttable.size < AIEngine._ttableMaxSize) AIEngine._ttable.set(ttKey, result);
    return result;
  },

  // 获取最佳落子位置（同步）
  getBestMoveSync(board, aiStone, difficulty) {
    const depth = DEPTH_MAP[difficulty] ?? DEPTH_MAP.medium;
    const candidates = AIEngine._getCandidates(board);
    const opponentStone = aiStone === STONE.BLACK ? STONE.WHITE : STONE.BLACK;

    if (candidates.length === 0) return null;

    AIEngine._clearTT();

    // 1. 优先：AI 立即获胜
    for (const { r, c } of candidates) {
      const newBoard = Board.set(board, r, c, aiStone);
      if (RuleEngine.checkWin(newBoard, r, c, aiStone)) {
        return { r, c };
      }
    }

    // 2. 紧急：阻止对手立即获胜
    for (const { r, c } of candidates) {
      const newBoard = Board.set(board, r, c, opponentStone);
      if (RuleEngine.checkWin(newBoard, r, c, opponentStone)) {
        return { r, c };
      }
    }

    // 3. VCF 必胜搜索（困难模式搜4层，中等搜2层）
    if (difficulty === DIFFICULTY.HARD || difficulty === DIFFICULTY.MEDIUM) {
      const vcfDepth = difficulty === DIFFICULTY.HARD ? 4 : 2;
      const vcfMove = AIEngine._vcfSearch(board, aiStone, vcfDepth);
      if (vcfMove) return vcfMove;
    }

    // 4. Minimax 搜索（带移动排序 + 置换表）
    let bestMove = null;
    let bestVal = -Infinity;
    const sorted = AIEngine._sortCandidates(board, candidates, aiStone);

    for (const { r, c } of sorted) {
      const newBoard = Board.set(board, r, c, aiStone);
      const val = AIEngine._minimax(newBoard, depth - 1, -Infinity, Infinity, false, aiStone);
      if (val > bestVal) {
        bestVal = val;
        bestMove = { r, c };
      }
    }

    return bestMove;
  },

  // 生成悔棋提示文本
  getUndoHint(board, undoneMove, lang) {
    if (!undoneMove) {
      return lang === 'en'
        ? 'Consider your next move carefully.'
        : '请仔细考虑下一步落子。';
    }

    const { r, c, stone } = undoneMove;
    const opponentStone = stone === STONE.BLACK ? STONE.WHITE : STONE.BLACK;
    const directions = [[0,1],[1,0],[1,1],[1,-1]];

    let maxThreat = null;
    let maxScore = 0;

    const testBoard = Board.set(board, r, c, opponentStone);
    for (const [dr, dc] of directions) {
      const pt = PatternLib.identify(testBoard, r, c, opponentStone, dr, dc);
      if (pt) {
        const s = PatternLib.score(pt);
        if (s > maxScore) { maxScore = s; maxThreat = pt; }
      }
    }

    for (let dr = -1; dr <= 1; dr++) {
      for (let dc = -1; dc <= 1; dc++) {
        if (dr === 0 && dc === 0) continue;
        const nr = r + dr, nc = c + dc;
        if (!Board.isInBounds(nr, nc) || !Board.isEmpty(board, nr, nc)) continue;
        const testBoard2 = Board.set(board, nr, nc, opponentStone);
        for (const [ddr, ddc] of directions) {
          const pt = PatternLib.identify(testBoard2, nr, nc, opponentStone, ddr, ddc);
          if (pt) {
            const s = PatternLib.score(pt);
            if (s > maxScore) { maxScore = s; maxThreat = pt; }
          }
        }
      }
    }

    if (lang === 'en') {
      if (!maxThreat || maxScore < PatternLib.score(PatternLib.PATTERNS.THREE)) {
        return 'This move left the position open. Consider building a stronger threat or blocking the opponent.';
      }
      const threatNames = {
        five: 'five in a row', open_four: 'open four', four: 'four',
        open_three: 'open three', three: 'three',
        double_four: 'double four', double_three: 'double three', two: 'two',
        jump_four: 'jump four', jump_three: 'jump three',
      };
      return `After this move, the opponent can form a ${threatNames[maxThreat] || maxThreat} threat nearby. Consider defending first.`;
    } else {
      if (!maxThreat || maxScore < PatternLib.score(PatternLib.PATTERNS.THREE)) {
        return '此步落子后局面较为开放，建议构建更强的进攻威胁或及时封堵对手。';
      }
      const threatNames = {
        five: '五连', open_four: '活四', four: '冲四',
        open_three: '活三', three: '眠三',
        double_four: '双四', double_three: '双三', two: '活二',
        jump_four: '跳冲四', jump_three: '跳活三',
      };
      return `此步落子后，对手可在附近形成${threatNames[maxThreat] || maxThreat}威胁，建议优先防守。`;
    }
  },

  // 生成 AI 落子思路说明
  getAiReason(boardAfterMove, move, aiStone) {
    const { r, c } = move;
    const opponentStone = aiStone === STONE.BLACK ? STONE.WHITE : STONE.BLACK;
    const directions = [[0,1],[1,0],[1,1],[1,-1]];

    if (RuleEngine.checkWin(boardAfterMove, r, c, aiStone)) {
      return '🏆 AI 发现必胜手，直接落子获胜！';
    }

    const testOpp = Board.set(boardAfterMove, r, c, opponentStone);
    if (RuleEngine.checkWin(testOpp, r, c, opponentStone)) {
      return '🛡️ 你已形成四连，AI 紧急封堵，阻止你获胜。';
    }

    let bestPattern = null;
    let bestScore = 0;
    for (const [dr, dc] of directions) {
      const pt = PatternLib.identify(boardAfterMove, r, c, aiStone, dr, dc);
      if (pt) {
        const s = PatternLib.score(pt);
        if (s > bestScore) { bestScore = s; bestPattern = pt; }
      }
    }

    let oppBestPattern = null;
    let oppBestScore = 0;
    const boardBefore = Board.set(boardAfterMove, r, c, STONE.EMPTY);
    for (let nr = 0; nr < Board.SIZE; nr++) {
      for (let nc = 0; nc < Board.SIZE; nc++) {
        if (Board.get(boardBefore, nr, nc) === opponentStone) {
          for (const [dr, dc] of directions) {
            const pt = PatternLib.identify(boardBefore, nr, nc, opponentStone, dr, dc);
            if (pt) {
              const s = PatternLib.score(pt);
              if (s > oppBestScore) { oppBestScore = s; oppBestPattern = pt; }
            }
          }
        }
      }
    }

    const patternNames = {
      five: '五连', open_four: '活四', four: '冲四',
      open_three: '活三', three: '眠三',
      double_four: '双四', double_three: '双三', two: '活二',
      jump_four: '跳冲四', jump_three: '跳活三',
    };

    if (oppBestScore >= PatternLib.score('open_three') && oppBestScore > bestScore * 0.8) {
      const name = patternNames[oppBestPattern] || oppBestPattern;
      return `🛡️ 你有${name}威胁，AI 选择防守，同时保持自身进攻节奏。`;
    }

    if (bestPattern === 'open_four' || bestPattern === 'double_four') {
      return `⚔️ AI 形成${patternNames[bestPattern]}！你必须立即防守，否则下一步 AI 获胜。`;
    }
    if (bestPattern === 'jump_four') {
      return `⚔️ AI 构建跳冲四！隐蔽的四连威胁，需要立即防守。`;
    }
    if (bestPattern === 'double_three') {
      return `⚔️ AI 构建双三！两个方向同时威胁，你只能堵住一个。`;
    }
    if (bestPattern === 'four') {
      return `⚔️ AI 形成冲四，迫使你防守，同时为下一步活四做准备。`;
    }
    if (bestPattern === 'jump_three') {
      return `📈 AI 构建跳活三，灵活的三连威胁，逐步扩大优势。`;
    }
    if (bestPattern === 'open_three') {
      return `📈 AI 构建活三，下一步可发展为活四，逐步扩大优势。`;
    }

    const distToCenter = Math.abs(r - 7) + Math.abs(c - 7);
    if (distToCenter <= 3) {
      return `🎯 AI 占据中心要点，控制更多方向，为后续进攻布局。`;
    }

    return `🤔 AI 综合评估局面，选择当前最优位置，平衡进攻与防守。`;
  },
};

module.exports = { AIEngine, DEPTH_MAP, DIFFICULTY };
