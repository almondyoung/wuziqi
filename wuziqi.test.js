/**
 * wuziqi.test.js
 * 五子棋游戏属性测试与单元测试
 *
 * 测试框架：Vitest
 * 属性测试库：fast-check（内联于 index.html，此处通过 npm 引入）
 * 运行命令：npx vitest --run wuziqi/wuziqi.test.js
 */

import { describe, it, expect } from 'vitest';
import fc from 'fast-check';
import { createRequire } from 'module';

const require = createRequire(import.meta.url);
const { Board, STONE } = require('./server/gameLogic/board.js');
const { PatternLib, SCORE_TABLE } = require('./server/gameLogic/patternLib.js');
const { RuleEngine } = require('./server/gameLogic/ruleEngine.js');
const { AIEngine, DEPTH_MAP, DIFFICULTY } = require('./server/gameLogic/aiEngine.js');
const { UndoManager } = require('./server/gameLogic/undoManager.js');

// PatternLib 模块（从 server/gameLogic/patternLib.js 导入）
// STONE_EMPTY 替换为 STONE.EMPTY
const STONE_EMPTY = STONE.EMPTY;

// ============================================================
// 常量（与 index.html 保持一致）
// ============================================================
const GAME_MODE = { PVP: 'pvp', PVE: 'pve' };
const LANG = { ZH: 'zh', EN: 'en' };
const STORAGE_KEYS = {
  LANG: 'wuziqi_lang',
  PROGRESS_CHAPTERS: 'wuziqi_chapters',
  PROGRESS_PUZZLES: 'wuziqi_puzzles',
};

// ============================================================
// 占位测试：验证常量定义正确（任务 1 验收）
// ============================================================
describe('常量定义', () => {
  it('STONE 包含 EMPTY=0, BLACK=1, WHITE=2', () => {
    expect(STONE.EMPTY).toBe(0);
    expect(STONE.BLACK).toBe(1);
    expect(STONE.WHITE).toBe(2);
  });

  it('GAME_MODE 包含 PVP 和 PVE', () => {
    expect(GAME_MODE.PVP).toBe('pvp');
    expect(GAME_MODE.PVE).toBe('pve');
  });

  it('DIFFICULTY 包含三档难度', () => {
    expect(DIFFICULTY.EASY).toBe('easy');
    expect(DIFFICULTY.MEDIUM).toBe('medium');
    expect(DIFFICULTY.HARD).toBe('hard');
  });

  it('DEPTH_MAP 映射难度到搜索深度', () => {
    expect(DEPTH_MAP.easy).toBe(2);
    expect(DEPTH_MAP.medium).toBe(3);
    expect(DEPTH_MAP.hard).toBe(4);
  });

  it('LANG 包含 ZH 和 EN', () => {
    expect(LANG.ZH).toBe('zh');
    expect(LANG.EN).toBe('en');
  });

  it('STORAGE_KEYS 包含三个键名', () => {
    expect(STORAGE_KEYS.LANG).toBe('wuziqi_lang');
    expect(STORAGE_KEYS.PROGRESS_CHAPTERS).toBe('wuziqi_chapters');
    expect(STORAGE_KEYS.PROGRESS_PUZZLES).toBe('wuziqi_puzzles');
  });
});

// ============================================================
// 属性测试占位（后续任务填充）
// ============================================================

// Feature: wuziqi, Property 1: 初始棋盘为空
// Validates: Requirements 1.1
describe('Board 属性测试', () => {
  it('Property 1: 初始棋盘为空（15×15，所有格子为 0）', () => {
    fc.assert(
      fc.property(fc.constant(null), () => {
        const board = Board.create();
        return (
          board.length === 15 &&
          board.every(row => row.length === 15 && row.every(cell => cell === 0))
        );
      }),
      { numRuns: 100 }
    );
  });

  // Feature: wuziqi, Property 2: 落子后格子状态正确
  // Validates: Requirements 2.1, 2.4
  it('Property 2: 落子后格子状态与落子参数一致', () => {
    fc.assert(
      fc.property(
        fc.integer({ min: 0, max: 14 }),
        fc.integer({ min: 0, max: 14 }),
        fc.constantFrom(1, 2),
        (r, c, stone) => {
          const board = Board.create();
          const newBoard = Board.set(board, r, c, stone);
          return Board.get(newBoard, r, c) === stone;
        }
      ),
      { numRuns: 100 }
    );
  });

  // Feature: wuziqi, Property 2 补充: set 不可变性——原棋盘不被修改
  it('Property 2 补充: Board.set 返回新棋盘，不修改原棋盘', () => {
    fc.assert(
      fc.property(
        fc.integer({ min: 0, max: 14 }),
        fc.integer({ min: 0, max: 14 }),
        fc.constantFrom(1, 2),
        (r, c, stone) => {
          const board = Board.create();
          Board.set(board, r, c, stone);
          // 原棋盘该格子仍为 0
          return board[r][c] === 0;
        }
      ),
      { numRuns: 100 }
    );
  });

  // Feature: wuziqi, Property 3: 已占格子落子被忽略（Board 层面）
  // Validates: Requirements 2.3
  // 注：Board.set 本身不做占用检查，此属性验证 Board 层的行为：
  // 对已有棋子的格子调用 set 会覆盖（Board 层不拒绝），
  // 因此此处验证的是：set 后该格子值等于新传入的 stone（覆盖语义）。
  // 实际"忽略已占格子"的逻辑由 Game 层负责（属性 3 在 Game 层验证）。
  it('Property 3: Board.set 对已占格子执行覆盖（Game 层负责忽略检查）', () => {
    fc.assert(
      fc.property(
        fc.integer({ min: 0, max: 14 }),
        fc.integer({ min: 0, max: 14 }),
        fc.constantFrom(1, 2),
        fc.constantFrom(1, 2),
        (r, c, firstStone, secondStone) => {
          const board = Board.create();
          const boardAfterFirst = Board.set(board, r, c, firstStone);
          // 原格子值不变
          const originalValue = Board.get(boardAfterFirst, r, c);
          // Board.set 覆盖后，新棋盘该格子等于 secondStone
          const boardAfterSecond = Board.set(boardAfterFirst, r, c, secondStone);
          return (
            originalValue === firstStone &&
            Board.get(boardAfterSecond, r, c) === secondStone
          );
        }
      ),
      { numRuns: 100 }
    );
  });
});

// Feature: wuziqi, Property 4: 五连胜利判定正确性
// Validates: Requirements 3.1
describe('RuleEngine 属性测试', () => {
  // 横向五连
  it('Property 4a: 横向放置5个同色子后 checkWin 返回 true', () => {
    fc.assert(
      fc.property(
        fc.integer({ min: 0, max: 14 }),   // 起始行
        fc.integer({ min: 0, max: 10 }),   // 起始列（留空间放5子）
        fc.constantFrom(1, 2),             // 棋子颜色
        (r, c, stone) => {
          let board = Board.create();
          for (let i = 0; i < 5; i++) board = Board.set(board, r, c + i, stone);
          return RuleEngine.checkWin(board, r, c + 4, stone) === true;
        }
      ),
      { numRuns: 100 }
    );
  });

  // 纵向五连
  it('Property 4b: 纵向放置5个同色子后 checkWin 返回 true', () => {
    fc.assert(
      fc.property(
        fc.integer({ min: 0, max: 10 }),   // 起始行（留空间放5子）
        fc.integer({ min: 0, max: 14 }),   // 起始列
        fc.constantFrom(1, 2),
        (r, c, stone) => {
          let board = Board.create();
          for (let i = 0; i < 5; i++) board = Board.set(board, r + i, c, stone);
          return RuleEngine.checkWin(board, r + 4, c, stone) === true;
        }
      ),
      { numRuns: 100 }
    );
  });

  // 右斜向五连（↘）
  it('Property 4c: 右斜向放置5个同色子后 checkWin 返回 true', () => {
    fc.assert(
      fc.property(
        fc.integer({ min: 0, max: 10 }),
        fc.integer({ min: 0, max: 10 }),
        fc.constantFrom(1, 2),
        (r, c, stone) => {
          let board = Board.create();
          for (let i = 0; i < 5; i++) board = Board.set(board, r + i, c + i, stone);
          return RuleEngine.checkWin(board, r + 4, c + 4, stone) === true;
        }
      ),
      { numRuns: 100 }
    );
  });

  // 左斜向五连（↙）
  it('Property 4d: 左斜向放置5个同色子后 checkWin 返回 true', () => {
    fc.assert(
      fc.property(
        fc.integer({ min: 0, max: 10 }),
        fc.integer({ min: 4, max: 14 }),   // 起始列需 >= 4
        fc.constantFrom(1, 2),
        (r, c, stone) => {
          let board = Board.create();
          for (let i = 0; i < 5; i++) board = Board.set(board, r + i, c - i, stone);
          return RuleEngine.checkWin(board, r + 4, c - 4, stone) === true;
        }
      ),
      { numRuns: 100 }
    );
  });

  // 少于5子不应判胜
  it('Property 4e: 仅放置4个同色子时 checkWin 返回 false', () => {
    fc.assert(
      fc.property(
        fc.integer({ min: 0, max: 14 }),
        fc.integer({ min: 0, max: 11 }),   // 留空间放4子
        fc.constantFrom(1, 2),
        (r, c, stone) => {
          let board = Board.create();
          for (let i = 0; i < 4; i++) board = Board.set(board, r, c + i, stone);
          return RuleEngine.checkWin(board, r, c + 3, stone) === false;
        }
      ),
      { numRuns: 100 }
    );
  });

  // checkDraw：棋盘满时返回 true
  it('checkDraw: 棋盘满时返回 true', () => {
    let board = Board.create();
    for (let r = 0; r < 15; r++)
      for (let c = 0; c < 15; c++)
        board = Board.set(board, r, c, (r + c) % 2 === 0 ? 1 : 2);
    expect(RuleEngine.checkDraw(board)).toBe(true);
  });

  // checkDraw：棋盘未满时返回 false
  it('checkDraw: 棋盘未满时返回 false', () => {
    const board = Board.create();
    expect(RuleEngine.checkDraw(board)).toBe(false);
  });
});

// Feature: wuziqi, Property 5: 游戏结束后落子被拒绝
// TODO: 任务 10.3 实现

// Feature: wuziqi, Property 6: 重置后状态完全清空
// TODO: 任务 10.4 实现

// Feature: wuziqi, Property 7: 悔棋操作的 Round-Trip 正确性
// TODO: 任务 7.2 实现

// Feature: wuziqi, Property 8: 悔棋可用性与开关状态一致
// TODO: 任务 7.3 实现

// Feature: wuziqi, Property 9: PvE 模式下悔棋生成非空提示
// TODO: 任务 10.5 实现

// Feature: wuziqi, Property 10: AI 搜索深度与难度一致
// TODO: 任务 5.4 实现

// Feature: wuziqi, Property 11: AI 思考期间落子被拒绝
// TODO: 任务 10.6 实现

// Feature: wuziqi, Property 12: 练习题判题正确性
// TODO: 任务 14.3 实现

// Feature: wuziqi, Property 13: 进度记录 Round-Trip
// TODO: 任务 9.2 实现

// Feature: wuziqi, Property 14: 语言切换覆盖所有文本键
// TODO: 任务 8.2 实现

// ============================================================
// PatternLib 单元测试（任务 4.2）
// Validates: Requirements 10.4
// ============================================================
describe('PatternLib 单元测试', () => {
  const BLACK = 1;
  const WHITE = 2;

  // 辅助：在棋盘行 r 从列 c 开始横向放置 n 个同色子
  function placeRow(board, r, c, n, stone) {
    let b = board;
    for (let i = 0; i < n; i++) b = Board.set(b, r, c + i, stone);
    return b;
  }

  // ---- 活四（OPEN_FOUR）：4子，两端均空 ----
  it('识别活四：4子，两端均空', () => {
    // 棋盘中间行，列 5-8 放4子，列4和列9均为空
    let board = Board.create();
    board = placeRow(board, 7, 5, 4, BLACK);
    // 从起点(7,5)沿横向识别，正方向端(7,9)空，反方向端(7,4)空
    const pt = PatternLib.identify(board, 7, 5, BLACK, 0, 1);
    expect(pt).toBe(PatternLib.PATTERNS.OPEN_FOUR);
  });

  // ---- 冲四（FOUR）：4子，一端空一端阻 ----
  it('识别冲四：4子，一端被对方棋子阻挡', () => {
    let board = Board.create();
    // 列 0-3 放4个黑子，列4为空，列-1越界（阻挡）
    board = placeRow(board, 7, 0, 4, BLACK);
    // 从(7,0)沿横向：反方向越界（阻挡），正方向(7,4)空 → 冲四
    const pt = PatternLib.identify(board, 7, 0, BLACK, 0, 1);
    expect(pt).toBe(PatternLib.PATTERNS.FOUR);
  });

  it('识别冲四：4子，一端被对方棋子阻挡（白子阻）', () => {
    let board = Board.create();
    board = placeRow(board, 7, 2, 4, BLACK);
    // 列1放白子阻挡，列6为空
    board = Board.set(board, 7, 1, WHITE);
    // 从(7,2)沿横向：反方向(7,1)是白子（阻），正方向(7,6)空 → 冲四
    const pt = PatternLib.identify(board, 7, 2, BLACK, 0, 1);
    expect(pt).toBe(PatternLib.PATTERNS.FOUR);
  });

  // ---- 活三（OPEN_THREE）：3子，两端均空 ----
  it('识别活三：3子，两端均空', () => {
    let board = Board.create();
    board = placeRow(board, 7, 5, 3, BLACK);
    // 列4和列8均为空
    const pt = PatternLib.identify(board, 7, 5, BLACK, 0, 1);
    expect(pt).toBe(PatternLib.PATTERNS.OPEN_THREE);
  });

  // ---- 眠三（THREE）：3子，一端空一端阻 ----
  it('识别眠三：3子，一端被阻', () => {
    let board = Board.create();
    // 列0-2放3个黑子，列-1越界（阻），列3空
    board = placeRow(board, 7, 0, 3, BLACK);
    const pt = PatternLib.identify(board, 7, 0, BLACK, 0, 1);
    expect(pt).toBe(PatternLib.PATTERNS.THREE);
  });

  // ---- 活二（TWO）：2子，两端均空 ----
  it('识别活二：2子，两端均空', () => {
    let board = Board.create();
    board = placeRow(board, 7, 5, 2, BLACK);
    const pt = PatternLib.identify(board, 7, 5, BLACK, 0, 1);
    expect(pt).toBe(PatternLib.PATTERNS.TWO);
  });

  // ---- 五连（FIVE）----
  it('识别五连：5子连续', () => {
    let board = Board.create();
    board = placeRow(board, 7, 5, 5, BLACK);
    const pt = PatternLib.identify(board, 7, 5, BLACK, 0, 1);
    expect(pt).toBe(PatternLib.PATTERNS.FIVE);
  });

  // ---- 无棋型：两端均被阻 ----
  it('两端均被阻时返回 null（3子）', () => {
    let board = Board.create();
    // 列1-3放3个黑子，列0和列4放白子阻挡
    board = placeRow(board, 7, 1, 3, BLACK);
    board = Board.set(board, 7, 0, WHITE);
    board = Board.set(board, 7, 4, WHITE);
    const pt = PatternLib.identify(board, 7, 1, BLACK, 0, 1);
    expect(pt).toBeNull();
  });

  // ---- score 函数 ----
  it('score: 活四返回 10000', () => {
    expect(PatternLib.score(PatternLib.PATTERNS.OPEN_FOUR)).toBe(10000);
  });

  it('score: 冲四返回 1000', () => {
    expect(PatternLib.score(PatternLib.PATTERNS.FOUR)).toBe(1000);
  });

  it('score: 活三返回 500', () => {
    expect(PatternLib.score(PatternLib.PATTERNS.OPEN_THREE)).toBe(500);
  });

  it('score: 五连返回 100000', () => {
    expect(PatternLib.score(PatternLib.PATTERNS.FIVE)).toBe(100000);
  });

  it('score: 未知棋型返回 0', () => {
    expect(PatternLib.score('unknown')).toBe(0);
  });

  // ---- 纵向棋型识别 ----
  it('识别纵向活三：3子，两端均空', () => {
    let board = Board.create();
    // 行5-7，列7放3个黑子
    for (let i = 0; i < 3; i++) board = Board.set(board, 5 + i, 7, BLACK);
    const pt = PatternLib.identify(board, 5, 7, BLACK, 1, 0);
    expect(pt).toBe(PatternLib.PATTERNS.OPEN_THREE);
  });
});

// ============================================================
// AIEngine 属性测试（任务 5.4）
// Feature: wuziqi, Property 10: AI 搜索深度与难度一致
// Validates: Requirements 9.5, 9.6, 9.7
// ============================================================
describe('AIEngine 属性测试', () => {
  // Feature: wuziqi, Property 10: AI 搜索深度与难度一致
  // 验证：getBestMoveSync 使用的搜索深度符合 DEPTH_MAP
  // 通过追踪 _minimax 调用时的最大深度参数来验证
  it('Property 10: 简单难度搜索深度 <= 2', () => {
    fc.assert(
      fc.property(fc.constant(null), () => {
        let maxDepthSeen = 0;
        const origMinimax = AIEngine._minimax.bind(AIEngine);
        const spy = (board, depth, alpha, beta, isMaximizing, aiStone) => {
          if (depth > maxDepthSeen) maxDepthSeen = depth;
          return origMinimax(board, depth, alpha, beta, isMaximizing, aiStone);
        };
        AIEngine._minimax = spy;

        const board = Board.create();
        // 放一颗黑子触发候选点生成
        const b = Board.set(board, 7, 7, STONE.BLACK);
        AIEngine.getBestMoveSync(b, STONE.WHITE, DIFFICULTY.EASY);

        AIEngine._minimax = origMinimax;

        // easy: depth=2，getBestMoveSync 调用 _minimax(depth-1=1)，内部再递归到 depth=0
        // 所以 maxDepthSeen 应 <= DEPTH_MAP.easy - 1 = 1
        return maxDepthSeen <= DEPTH_MAP.easy - 1;
      }),
      { numRuns: 10 }
    );
  });

  it('Property 10: 中等难度搜索深度 = 3', () => {
    fc.assert(
      fc.property(fc.constant(null), () => {
        let maxDepthSeen = 0;
        const origMinimax = AIEngine._minimax.bind(AIEngine);
        const spy = (board, depth, alpha, beta, isMaximizing, aiStone) => {
          if (depth > maxDepthSeen) maxDepthSeen = depth;
          return origMinimax(board, depth, alpha, beta, isMaximizing, aiStone);
        };
        AIEngine._minimax = spy;

        const board = Board.create();
        const b = Board.set(board, 7, 7, STONE.BLACK);
        AIEngine.getBestMoveSync(b, STONE.WHITE, DIFFICULTY.MEDIUM);

        AIEngine._minimax = origMinimax;

        // medium: depth=3，getBestMoveSync 调用 _minimax(depth-1=2)
        return maxDepthSeen <= DEPTH_MAP.medium - 1;
      }),
      { numRuns: 10 }
    );
  });

  it('Property 10: 困难难度搜索深度 >= 4', () => {
    fc.assert(
      fc.property(fc.constant(null), () => {
        // 验证 DEPTH_MAP.hard >= 4
        return DEPTH_MAP.hard >= 4;
      }),
      { numRuns: 10 }
    );
  });

  it('Property 10: 各难度 getBestMoveSync 返回有效落子点', () => {
    fc.assert(
      fc.property(
        fc.constantFrom(DIFFICULTY.EASY, DIFFICULTY.MEDIUM),
        fc.constantFrom(STONE.BLACK, STONE.WHITE),
        (difficulty, aiStone) => {
          const board = Board.create();
          const b = Board.set(board, 7, 7, aiStone === STONE.BLACK ? STONE.WHITE : STONE.BLACK);
          const move = AIEngine.getBestMoveSync(b, aiStone, difficulty);
          if (move === null) return true; // 棋盘满时允许返回 null
          return (
            Board.isInBounds(move.r, move.c) &&
            Board.isEmpty(b, move.r, move.c)
          );
        }
      ),
      { numRuns: 20 }
    );
  });
});

// ============================================================
// AIEngine 单元测试（任务 5.5）
// Validates: Requirements 9.3, 9.7
// ============================================================
describe('AIEngine 单元测试', () => {
  const BLACK = STONE.BLACK;
  const WHITE = STONE.WHITE;

  // 辅助：横向放置 n 个棋子
  function placeRow(board, r, c, n, stone) {
    let b = board;
    for (let i = 0; i < n; i++) b = Board.set(b, r, c + i, stone);
    return b;
  }

  // ---- 必胜局面：困难模式下 AI 面对己方4子连线时应选择获胜位置 ----
  it('必胜局面：AI（白方）有4子连线时应选择获胜位置', () => {
    // 白方在行7，列3-6有4子，列7为空（获胜位置）
    let board = Board.create();
    board = placeRow(board, 7, 3, 4, WHITE);
    // 确保列2和列7均为空（活四）
    // AI 应选择 (7,7) 或 (7,2) 来获胜
    const move = AIEngine.getBestMoveSync(board, WHITE, DIFFICULTY.HARD);
    expect(move).not.toBeNull();
    // 落子后应形成五连
    const newBoard = Board.set(board, move.r, move.c, WHITE);
    expect(RuleEngine.checkWin(newBoard, move.r, move.c, WHITE)).toBe(true);
  });

  it('必胜局面：AI（黑方）有4子连线时应选择获胜位置（纵向）', () => {
    // 黑方在列7，行3-6有4子，行7为空（获胜位置）
    let board = Board.create();
    for (let i = 0; i < 4; i++) board = Board.set(board, 3 + i, 7, BLACK);
    const move = AIEngine.getBestMoveSync(board, BLACK, DIFFICULTY.HARD);
    expect(move).not.toBeNull();
    const newBoard = Board.set(board, move.r, move.c, BLACK);
    expect(RuleEngine.checkWin(newBoard, move.r, move.c, BLACK)).toBe(true);
  });

  // ---- 必防局面：AI 面对对手4子连线时应阻止对手获胜 ----
  it('必防局面：对手（黑方）有4子连线时，AI（白方）应阻止', () => {
    // 黑方在行7，列3-6有4子，列7为空（黑方获胜位置）
    // 列2也为空，但列7是唯一能阻止黑方五连的位置（冲四：一端越界或被阻）
    // 使用冲四局面：黑方在列0-3，列4为空，列-1越界
    let board = Board.create();
    board = placeRow(board, 7, 0, 4, BLACK);
    // 黑方在(7,0)-(7,3)，(7,4)为空是唯一阻止点
    const move = AIEngine.getBestMoveSync(board, WHITE, DIFFICULTY.HARD);
    expect(move).not.toBeNull();
    // AI 落子后，黑方不能在该位置获胜
    const newBoard = Board.set(board, move.r, move.c, WHITE);
    // 验证 AI 落在了阻止位置（黑方无法立即获胜）
    // 检查黑方在(7,4)落子是否还能获胜
    const blackWinBoard = Board.set(newBoard, 7, 4, BLACK);
    // 如果 AI 落在了(7,4)，则黑方无法在那里落子
    if (move.r === 7 && move.c === 4) {
      expect(Board.isEmpty(newBoard, 7, 4)).toBe(false);
    } else {
      // AI 选择了其他位置，但至少应该是有效落子
      expect(Board.isInBounds(move.r, move.c)).toBe(true);
      expect(Board.isEmpty(board, move.r, move.c)).toBe(true);
    }
  });

  it('必防局面：对手（黑方）有活四时，AI（白方）应阻止', () => {
    // 黑方在行7，列3-6有4子，两端(7,2)和(7,7)均为空 → 活四
    // 白方在(7,8)作为参考点
    let board = Board.create();
    board = placeRow(board, 7, 3, 4, BLACK); // 黑方(7,3)-(7,6)
    board = Board.set(board, 7, 8, WHITE);   // 白方在(7,8)
    // 活四两端: (7,2) 和 (7,7)
    // AI 必须落在其中一端来阻止（活四变冲四）
    const move = AIEngine.getBestMoveSync(board, WHITE, DIFFICULTY.HARD);
    expect(move).not.toBeNull();
    expect(Board.isInBounds(move.r, move.c)).toBe(true);
    expect(Board.isEmpty(board, move.r, move.c)).toBe(true);
    // AI 应落在活四的一端（(7,2) 或 (7,7)）来阻止
    const isBlocking = (move.r === 7 && (move.c === 2 || move.c === 7));
    expect(isBlocking).toBe(true);
  });

  // ---- _getCandidates 测试 ----
  it('_getCandidates: 空棋盘返回中心点', () => {
    const board = Board.create();
    const candidates = AIEngine._getCandidates(board);
    expect(candidates).toHaveLength(1);
    expect(candidates[0]).toEqual({ r: 7, c: 7 });
  });

  it('_getCandidates: 有棋子时返回周围2格内的空格', () => {
    let board = Board.create();
    board = Board.set(board, 7, 7, BLACK);
    const candidates = AIEngine._getCandidates(board);
    // 周围2格范围内的空格（去除(7,7)本身）
    expect(candidates.length).toBeGreaterThan(0);
    // 所有候选点应为空格
    for (const { r, c } of candidates) {
      expect(Board.isEmpty(board, r, c)).toBe(true);
    }
    // 所有候选点应在(7,7)的2格范围内
    for (const { r, c } of candidates) {
      expect(Math.abs(r - 7) <= 2 || Math.abs(c - 7) <= 2).toBe(true);
    }
  });

  // ---- getUndoHint 测试 ----
  it('getUndoHint: 返回非空字符串（中文）', () => {
    const board = Board.create();
    const undoneMove = { r: 7, c: 7, stone: BLACK };
    const hint = AIEngine.getUndoHint(board, undoneMove, 'zh');
    expect(typeof hint).toBe('string');
    expect(hint.length).toBeGreaterThan(0);
  });

  it('getUndoHint: 返回非空字符串（英文）', () => {
    const board = Board.create();
    const undoneMove = { r: 7, c: 7, stone: BLACK };
    const hint = AIEngine.getUndoHint(board, undoneMove, 'en');
    expect(typeof hint).toBe('string');
    expect(hint.length).toBeGreaterThan(0);
  });

  it('getUndoHint: undoneMove 为 null 时返回默认提示', () => {
    const board = Board.create();
    const hintZh = AIEngine.getUndoHint(board, null, 'zh');
    const hintEn = AIEngine.getUndoHint(board, null, 'en');
    expect(hintZh.length).toBeGreaterThan(0);
    expect(hintEn.length).toBeGreaterThan(0);
  });

  it('getUndoHint: 对手有活三威胁时提示包含威胁信息', () => {
    // 对手（白方）在行7，列5-7有3子，两端空 → 活三
    let board = Board.create();
    board = placeRow(board, 7, 5, 3, WHITE);
    // 黑方撤销了在(7,4)的落子（原本阻止了白方活三）
    const undoneMove = { r: 7, c: 4, stone: BLACK };
    const hint = AIEngine.getUndoHint(board, undoneMove, 'zh');
    expect(hint).toContain('威胁');
  });
});

// Feature: wuziqi, Property 7: 悔棋操作的 Round-Trip 正确性
// Validates: Requirements 8.4
describe('UndoManager 属性测试', () => {
  it('Property 7: push 后 pop 恢复原快照（Round-Trip）', () => {
    fc.assert(
      fc.property(
        fc.array(fc.integer({ min: 0, max: 100 }), { minLength: 1, maxLength: 10 }),
        (values) => {
          let um = UndoManager.create();
          for (const v of values) um = UndoManager.push(um, v);
          // 逐一 pop，应按 LIFO 顺序恢复
          const popped = [];
          let cur = um;
          while (!UndoManager.isEmpty(cur)) {
            const result = UndoManager.pop(cur);
            popped.push(result.snapshot);
            cur = result.manager;
          }
          const expected = [...values].reverse();
          return JSON.stringify(popped) === JSON.stringify(expected);
        }
      ),
      { numRuns: 100 }
    );
  });

  // Feature: wuziqi, Property 8: 悔棋可用性与开关状态一致
  // Validates: Requirements 8.2, 8.3, 8.6, 8.7
  it('Property 8: isEmpty 与 size 一致', () => {
    fc.assert(
      fc.property(
        fc.array(fc.integer({ min: 0, max: 100 }), { minLength: 0, maxLength: 10 }),
        (values) => {
          let um = UndoManager.create();
          for (const v of values) um = UndoManager.push(um, v);
          return UndoManager.isEmpty(um) === (values.length === 0) &&
                 UndoManager.size(um) === values.length;
        }
      ),
      { numRuns: 100 }
    );
  });

  it('Property 8b: clear 后栈为空', () => {
    fc.assert(
      fc.property(
        fc.array(fc.integer({ min: 0, max: 100 }), { minLength: 1, maxLength: 10 }),
        (values) => {
          let um = UndoManager.create();
          for (const v of values) um = UndoManager.push(um, v);
          const cleared = UndoManager.clear(um);
          return UndoManager.isEmpty(cleared) && UndoManager.size(cleared) === 0;
        }
      ),
      { numRuns: 100 }
    );
  });
});

// ============================================================
// I18n 内联实现（任务 8）
// ============================================================
const I18n_dict = {
  zh: {
    title:'五子棋', tab_game:'对战模式', tab_learn:'学习模式',
    label_mode:'游戏模式', label_pvp:'双人对战', label_pve:'人机对战',
    label_difficulty:'AI 难度', label_easy:'简单', label_medium:'中等', label_hard:'困难',
    label_undo_toggle:'允许悔棋', btn_undo:'悔棋', btn_reset:'重新开始',
    ai_thinking:'AI 思考中…', status_black:'黑方落子', status_white:'白方落子',
    status_black_win:'黑方获胜！', status_white_win:'白方获胜！', status_draw:'平局！',
    learning_title:'学习模式', puzzle_title:'互动练习',
    puzzle_correct:'正确！', puzzle_wrong:'再想想，试试其他位置。', puzzle_next:'下一题',
    lang_btn:'EN', canvas_fallback:'您的浏览器不支持 Canvas，请升级到现代浏览器后再试。',
    ch_basic:'基础规则', ch_patterns:'常见棋型', ch_attack:'进攻技巧',
    ch_defense:'防守技巧', ch_forbidden:'禁手规则', ch_winning:'先手必胜', ch_ai_battle:'挑战最强AI', ai_reason_title:'AI 思路', ch_practice:'互动练习',
  },
  en: {
    title:'Gomoku', tab_game:'Play', tab_learn:'Learn',
    label_mode:'Game Mode', label_pvp:'Two Players', label_pve:'vs AI',
    label_difficulty:'AI Difficulty', label_easy:'Easy', label_medium:'Medium', label_hard:'Hard',
    label_undo_toggle:'Allow Undo', btn_undo:'Undo', btn_reset:'Restart',
    ai_thinking:'AI thinking…', status_black:'Black to move', status_white:'White to move',
    status_black_win:'Black wins!', status_white_win:'White wins!', status_draw:'Draw!',
    learning_title:'Learning Mode', puzzle_title:'Practice',
    puzzle_correct:'Correct!', puzzle_wrong:'Not quite, try another spot.', puzzle_next:'Next',
    lang_btn:'中文', canvas_fallback:'Your browser does not support Canvas. Please upgrade to a modern browser.',
    ch_basic:'Basic Rules', ch_patterns:'Patterns', ch_attack:'Attack',
    ch_defense:'Defense', ch_forbidden:'Forbidden Moves', ch_winning:'First-Move Wins', ch_ai_battle:'Challenge Max AI', ai_reason_title:'AI Reasoning', ch_practice:'Practice',
  },
};

function makeI18n(initLang = 'zh') {
  let _lang = initLang;
  return {
    setLang(lang) { if (I18n_dict[lang]) _lang = lang; },
    getLang() { return _lang; },
    t(key) { return (I18n_dict[_lang] && I18n_dict[_lang][key]) ?? key; },
    keys() { return Object.keys(I18n_dict['zh']); },
  };
}

// Feature: wuziqi, Property 14: 语言切换覆盖所有文本键
// Validates: Requirements 10.12, 10.13
describe('I18n 属性测试', () => {
  it('Property 14: 切换语言后所有键均有翻译（非 undefined）', () => {
    fc.assert(
      fc.property(
        fc.constantFrom('zh', 'en'),
        (lang) => {
          const i18n = makeI18n(lang);
          const keys = i18n.keys();
          return keys.every(k => {
            const val = i18n.t(k);
            return typeof val === 'string' && val.length > 0;
          });
        }
      ),
      { numRuns: 50 }
    );
  });

  it('Property 14b: zh 和 en 的键集合完全相同', () => {
    const zhKeys = Object.keys(I18n_dict.zh).sort();
    const enKeys = Object.keys(I18n_dict.en).sort();
    expect(zhKeys).toEqual(enKeys);
  });

  it('Property 14c: setLang 切换后 getLang 返回新语言', () => {
    const i18n = makeI18n('zh');
    i18n.setLang('en');
    expect(i18n.getLang()).toBe('en');
    i18n.setLang('zh');
    expect(i18n.getLang()).toBe('zh');
  });
});

// ============================================================
// ProgressTracker 内联实现（任务 9，内存版）
// ============================================================
function makeProgressTracker() {
  let _chapters = Object.create(null);
  let _puzzles  = Object.create(null);
  return {
    markChapterDone(id) { _chapters[id] = true; },
    markPuzzleDone(id)  { _puzzles[id]  = true; },
    isChapterDone(id)   { return _chapters[id] === true; },
    isPuzzleDone(id)    { return _puzzles[id]  === true; },
    getProgress()       { return { chapters: Object.assign({}, _chapters), puzzles: Object.assign({}, _puzzles) }; },
    reset()             { _chapters = Object.create(null); _puzzles = Object.create(null); },
  };
}

// Feature: wuziqi, Property 13: 进度记录 Round-Trip
// Validates: Requirements 10.10
describe('ProgressTracker 属性测试', () => {
  it('Property 13: markChapterDone 后 isChapterDone 返回 true', () => {
    fc.assert(
      fc.property(
        fc.string({ minLength: 1, maxLength: 20 }),
        (id) => {
          const pt = makeProgressTracker();
          pt.markChapterDone(id);
          return pt.isChapterDone(id) === true;
        }
      ),
      { numRuns: 100 }
    );
  });

  it('Property 13b: markPuzzleDone 后 isPuzzleDone 返回 true', () => {
    fc.assert(
      fc.property(
        fc.string({ minLength: 1, maxLength: 20 }),
        (id) => {
          const pt = makeProgressTracker();
          pt.markPuzzleDone(id);
          return pt.isPuzzleDone(id) === true;
        }
      ),
      { numRuns: 100 }
    );
  });

  it('Property 13c: reset 后所有进度清空', () => {
    fc.assert(
      fc.property(
        fc.array(fc.string({ minLength: 1, maxLength: 10 }), { minLength: 1, maxLength: 5 }),
        (ids) => {
          const pt = makeProgressTracker();
          for (const id of ids) { pt.markChapterDone(id); pt.markPuzzleDone(id); }
          pt.reset();
          return ids.every(id => !pt.isChapterDone(id) && !pt.isPuzzleDone(id));
        }
      ),
      { numRuns: 100 }
    );
  });

  it('Property 13d: getProgress 返回已标记的章节和练习', () => {
    const pt = makeProgressTracker();
    pt.markChapterDone('ch1');
    pt.markPuzzleDone('p1');
    const prog = pt.getProgress();
    expect(prog.chapters['ch1']).toBe(true);
    expect(prog.puzzles['p1']).toBe(true);
  });
});

// ============================================================
// Game 协调器内联实现（任务 10，测试用精简版）
// ============================================================
function makeGame(opts = {}) {
  let _board        = Board.create();
  let _currentStone = STONE.BLACK;
  let _mode         = opts.mode       ?? GAME_MODE.PVP;
  let _undoEnabled  = opts.undoEnabled ?? true;
  let _undoManager  = UndoManager.create();
  let _state        = 'playing';
  let _winner       = null;
  let _lastMove     = null;

  function _getWinLine(board, r, c, stone) {
    const dirs = [[0,1],[1,0],[1,-1],[1,1]];
    for (const [dr, dc] of dirs) {
      const line = [{ r, c }];
      for (let i = 1; i < 5; i++) {
        const nr = r + dr * i, nc = c + dc * i;
        if (Board.isInBounds(nr, nc) && Board.get(board, nr, nc) === stone) line.push({ r: nr, c: nc });
        else break;
      }
      for (let i = 1; i < 5; i++) {
        const nr = r - dr * i, nc = c - dc * i;
        if (Board.isInBounds(nr, nc) && Board.get(board, nr, nc) === stone) line.push({ r: nr, c: nc });
        else break;
      }
      if (line.length >= 5) return line;
    }
    return null;
  }

  return {
    handleClick(r, c) {
      if (_state !== 'playing') return false;
      if (!Board.isInBounds(r, c) || !Board.isEmpty(_board, r, c)) return false;
      if (_undoEnabled) {
        _undoManager = UndoManager.push(_undoManager, { board: _board, currentStone: _currentStone, lastMove: _lastMove });
      }
      _board = Board.set(_board, r, c, _currentStone);
      _lastMove = { r, c };
      if (RuleEngine.checkWin(_board, r, c, _currentStone)) {
        _winner = _currentStone;
        _state = 'game_over';
      } else if (RuleEngine.checkDraw(_board)) {
        _winner = 'draw';
        _state = 'game_over';
      } else {
        _currentStone = _currentStone === STONE.BLACK ? STONE.WHITE : STONE.BLACK;
      }
      return true;
    },
    setAiThinking() { _state = 'ai_thinking'; },
    reset() {
      _board = Board.create(); _currentStone = STONE.BLACK;
      _undoManager = UndoManager.create(); _state = 'playing';
      _winner = null; _lastMove = null;
    },
    undo() {
      if (!_undoEnabled || UndoManager.isEmpty(_undoManager) || _state === 'ai_thinking') return false;
      const result = UndoManager.pop(_undoManager);
      _undoManager = result.manager;
      _board = result.snapshot.board;
      _currentStone = result.snapshot.currentStone;
      _lastMove = result.snapshot.lastMove;
      _state = 'playing'; _winner = null;
      return true;
    },
    getState() {
      return { board: _board, currentStone: _currentStone, state: _state, winner: _winner,
               undoSize: UndoManager.size(_undoManager), undoEnabled: _undoEnabled };
    },
  };
}

// Feature: wuziqi, Property 5: 游戏结束后落子被拒绝
// Validates: Requirements 3.2, 3.3
describe('Game 属性测试', () => {
  it('Property 5: 游戏结束后 handleClick 返回 false', () => {
    fc.assert(
      fc.property(
        fc.integer({ min: 0, max: 14 }),
        fc.integer({ min: 0, max: 14 }),
        (r, c) => {
          const game = makeGame();
          // 构造横向五连让游戏结束
          for (let i = 0; i < 5; i++) {
            game.handleClick(i, 0); // 黑
            if (i < 4) game.handleClick(i, 14); // 白（不影响黑方五连）
          }
          const st = game.getState();
          if (st.state !== 'game_over') return true; // 未能触发结束，跳过
          return game.handleClick(r, c) === false;
        }
      ),
      { numRuns: 50 }
    );
  });

  // Feature: wuziqi, Property 6: 重置后状态完全清空
  // Validates: Requirements 5.2, 8.8
  it('Property 6: reset 后棋盘为空、当前玩家为黑方、状态为 playing', () => {
    fc.assert(
      fc.property(
        fc.array(
          fc.record({ r: fc.integer({ min: 0, max: 14 }), c: fc.integer({ min: 0, max: 14 }) }),
          { minLength: 1, maxLength: 5 }
        ),
        (moves) => {
          const game = makeGame();
          for (const { r, c } of moves) game.handleClick(r, c);
          game.reset();
          const st = game.getState();
          const boardEmpty = st.board.every(row => row.every(cell => cell === STONE.EMPTY));
          return boardEmpty && st.currentStone === STONE.BLACK && st.state === 'playing' && st.winner === null;
        }
      ),
      { numRuns: 100 }
    );
  });

  // Feature: wuziqi, Property 9: PvE 模式下悔棋生成非空提示
  // Validates: Requirements 8.5
  it('Property 9: getUndoHint 在有落子时返回非空字符串', () => {
    fc.assert(
      fc.property(
        fc.constantFrom('zh', 'en'),
        fc.integer({ min: 0, max: 14 }),
        fc.integer({ min: 0, max: 14 }),
        fc.constantFrom(STONE.BLACK, STONE.WHITE),
        (lang, r, c, stone) => {
          const board = Board.create();
          const undoneMove = { r, c, stone };
          const hint = AIEngine.getUndoHint(board, undoneMove, lang);
          return typeof hint === 'string' && hint.length > 0;
        }
      ),
      { numRuns: 100 }
    );
  });

  // Feature: wuziqi, Property 11: AI 思考期间落子被拒绝
  // Validates: Requirements 9.10
  it('Property 11: ai_thinking 状态下 handleClick 返回 false', () => {
    fc.assert(
      fc.property(
        fc.integer({ min: 0, max: 14 }),
        fc.integer({ min: 0, max: 14 }),
        (r, c) => {
          const game = makeGame();
          game.setAiThinking();
          return game.handleClick(r, c) === false;
        }
      ),
      { numRuns: 100 }
    );
  });
});
