# 技术设计文档：五子棋 H5 游戏

## 概述

本项目是一个纯前端五子棋游戏，以单个 HTML 文件交付，所有 CSS 和 JavaScript 内联其中。游戏支持双人对战（PvP）和人机对战（PvE），提供悔棋功能、三档 AI 难度、学习模式（含互动练习题）以及中英文界面切换。

核心设计原则：
- 零依赖：不引用任何外部资源，支持 `file://` 和 HTTP/HTTPS 协议
- 单文件：所有逻辑、样式、内容内联在一个 HTML 文件中
- 模块化：通过 JavaScript 模块模式（IIFE + 闭包）实现关注点分离
- 可测试：核心逻辑（规则引擎、AI 引擎、悔棋管理器）与 DOM 解耦，便于单元测试和属性测试

---

## 架构

### 整体架构

游戏采用分层架构，分为三层：

```
┌─────────────────────────────────────────────────────┐
│                    UI Layer（视图层）                  │
│  Renderer  │  EventHandler  │  LearningModeUI        │
├─────────────────────────────────────────────────────┤
│                  Game Layer（游戏层）                  │
│  Game  │  UndoManager  │  I18n  │  ProgressTracker   │
├─────────────────────────────────────────────────────┤
│                 Engine Layer（引擎层）                 │
│  Board  │  RuleEngine  │  AIEngine  │  PatternLib    │
└─────────────────────────────────────────────────────┘
```

- Engine Layer：纯函数/数据结构，无 DOM 依赖，可独立测试
- Game Layer：协调引擎层与视图层，管理游戏状态机
- UI Layer：负责 Canvas 渲染和 DOM 事件处理

### 状态机

游戏主状态机：

```mermaid
stateDiagram-v2
    [*] --> IDLE : 页面加载
    IDLE --> PLAYING : 开始游戏
    PLAYING --> PLAYING : 落子（切换玩家）
    PLAYING --> AI_THINKING : AI 回合（PvE 模式）
    AI_THINKING --> PLAYING : AI 落子完成
    PLAYING --> GAME_OVER : 胜负判定
    GAME_OVER --> IDLE : 重置游戏
    PLAYING --> LEARNING : 切换学习模式
    LEARNING --> IDLE : 切换对战模式
```

### 模块依赖图

```mermaid
graph TD
    EventHandler --> Game
    Game --> Board
    Game --> RuleEngine
    Game --> UndoManager
    Game --> AIEngine
    Game --> Renderer
    Game --> I18n
    AIEngine --> Board
    AIEngine --> RuleEngine
    AIEngine --> PatternLib
    RuleEngine --> Board
    LearningModeUI --> I18n
    LearningModeUI --> Renderer
    ProgressTracker --> LearningModeUI
```

---

## 组件与接口

### Board（棋盘）

棋盘是 15×15 的二维数组，每个格子存储 `0`（空）、`1`（黑子）、`2`（白子）。

```javascript
// Board 接口
const Board = {
  SIZE: 15,
  create()          // → number[][]  创建空棋盘
  clone(board)      // → number[][]  深拷贝棋盘
  get(board, r, c)  // → 0|1|2       获取格子状态
  set(board, r, c, stone) // → number[][]  返回新棋盘（不可变）
  isEmpty(board, r, c)    // → boolean
  isFull(board)           // → boolean
  isInBounds(r, c)        // → boolean
}
```

设计决策：Board 操作返回新棋盘（不可变），便于 UndoManager 保存历史快照，也便于 AIEngine 在搜索树中模拟落子。

### RuleEngine（规则引擎）

```javascript
const RuleEngine = {
  // 检查 (r,c) 落子后是否形成五连
  checkWin(board, r, c, stone) // → boolean
  // 检查棋盘是否已满（平局）
  checkDraw(board)             // → boolean
  // 统计某方向上连续同色子数
  countDirection(board, r, c, stone, dr, dc) // → number
}
```

### AIEngine（AI 引擎）

```javascript
const AIEngine = {
  // 根据当前棋盘和难度返回最佳落子位置
  getBestMove(board, aiStone, difficulty) // → {r, c}
  // 生成悔棋提示文本
  getUndoHint(board, undoneMove, lang)   // → string
  // Minimax + Alpha-Beta 核心（内部）
  _minimax(board, depth, alpha, beta, isMaximizing, aiStone) // → number
  // 棋盘评估函数（内部）
  _evaluate(board, aiStone) // → number
  // 候选落子点生成（内部，只考虑已有子周围的空格）
  _getCandidates(board)     // → {r,c}[]
}
```

难度与搜索深度映射：
- 简单：depth = 2
- 中等：depth = 3
- 困难：depth = 4（配合 Alpha-Beta 剪枝）

### PatternLib（棋型库）

```javascript
const PatternLib = {
  // 识别棋盘上某点某方向的棋型
  identify(board, r, c, stone, dr, dc) // → PatternType | null
  // 计算棋型得分（用于评估函数）
  score(patternType) // → number
  // 棋型枚举
  PATTERNS: {
    FIVE: 'five',           // 五连
    OPEN_FOUR: 'open_four', // 活四
    FOUR: 'four',           // 冲四
    OPEN_THREE: 'open_three', // 活三
    THREE: 'three',         // 眠三
    DOUBLE_THREE: 'double_three', // 双三
    DOUBLE_FOUR: 'double_four',   // 双四
  }
}
```

### UndoManager（悔棋管理器）

```javascript
const UndoManager = {
  create()                    // → UndoState
  push(state, move)           // → UndoState  压栈（不可变）
  pop(state)                  // → {move, state} | null  弹栈
  peek(state)                 // → Move | null  查看栈顶
  isEmpty(state)              // → boolean
  clear(state)                // → UndoState  清空
  size(state)                 // → number
}
```

### Renderer（渲染器）

```javascript
const Renderer = {
  init(canvas)                // 初始化 Canvas 上下文
  drawBoard(board)            // 绘制棋盘网格、坐标、星位
  drawStone(r, c, stone)      // 绘制单个棋子
  drawLastMoveMarker(r, c)    // 绘制最后落子标记
  drawWinLine(cells)          // 绘制胜利连线高亮
  clear()                     // 清空 Canvas
  // 坐标转换
  cellToPixel(r, c)           // → {x, y}
  pixelToCell(x, y)           // → {r, c} | null
}
```

### I18n（国际化）

```javascript
const I18n = {
  currentLang: 'zh',          // 'zh' | 'en'
  setLang(lang)               // 切换语言
  t(key)                      // → string  翻译文本
  // 所有文本存储在内联字典中
  _dict: { zh: {...}, en: {...} }
}
```

### Game（游戏协调器）

```javascript
const Game = {
  state: GameState,           // 当前游戏状态
  init()                      // 初始化游戏
  reset()                     // 重置游戏
  handleClick(r, c)           // 处理玩家落子
  undo()                      // 执行悔棋
  setMode(mode)               // 切换 PvP/PvE
  setDifficulty(diff)         // 设置 AI 难度
  setUndoEnabled(enabled)     // 切换悔棋开关
  setLang(lang)               // 切换界面语言
}
```

### LearningModeUI（学习模式 UI）

```javascript
const LearningModeUI = {
  show()                      // 显示学习模式面板
  hide()                      // 隐藏学习模式面板
  renderChapter(chapterId)    // 渲染指定章节内容
  renderPuzzle(puzzleId)      // 渲染练习题
  handlePuzzleClick(r, c)     // 处理练习题落子
  updateProgress()            // 更新进度显示
}
```

### ProgressTracker（进度追踪器）

```javascript
const ProgressTracker = {
  // 使用 localStorage 持久化进度（降级：内存存储）
  markChapterDone(chapterId)  // 标记章节完成
  markPuzzleDone(puzzleId)    // 标记练习题完成
  isChapterDone(chapterId)    // → boolean
  isPuzzleDone(puzzleId)      // → boolean
  getProgress()               // → {chapters: Set, puzzles: Set}
  reset()                     // 清除进度
}
```

---

## 数据模型

### 核心类型

```javascript
// 棋子颜色
const STONE = { EMPTY: 0, BLACK: 1, WHITE: 2 }

// 游戏模式
const GAME_MODE = { PVP: 'pvp', PVE: 'pve' }

// AI 难度
const DIFFICULTY = { EASY: 'easy', MEDIUM: 'medium', HARD: 'hard' }

// 难度 → 搜索深度映射
const DEPTH_MAP = { easy: 2, medium: 3, hard: 4 }

// 界面语言
const LANG = { ZH: 'zh', EN: 'en' }

// 一次落子
// Move: { r: number, c: number, stone: 1|2 }

// 游戏状态
// GameState: {
//   board: number[][],       // 15×15 棋盘
//   currentStone: 1|2,       // 当前落子方
//   mode: 'pvp'|'pve',       // 游戏模式
//   difficulty: 'easy'|'medium'|'hard',
//   undoEnabled: boolean,    // 悔棋开关
//   undoStack: Move[],       // 悔棋历史栈
//   status: 'idle'|'playing'|'ai_thinking'|'game_over',
//   winner: 0|1|2,           // 0=无/平局, 1=黑, 2=白
//   lastMove: Move | null,   // 最后落子
//   undoHint: string | null, // 悔棋提示文本
// }

// 学习模式状态
// LearningState: {
//   activeChapter: string,   // 当前章节 ID
//   activePuzzle: number,    // 当前练习题索引
//   completedChapters: Set<string>,
//   completedPuzzles: Set<number>,
// }
```

### 学习模式内容结构

```javascript
// Chapter（章节）
// {
//   id: string,
//   title: { zh: string, en: string },
//   sections: Section[]
// }

// Section（小节）
// {
//   type: 'text' | 'pattern_demo' | 'tip',
//   content: { zh: string, en: string },
//   board?: number[][],   // 棋型示意图（可选）
// }

// Practice_Puzzle（练习题）
// {
//   id: number,
//   board: number[][],    // 预设棋盘局面
//   correctMoves: {r,c}[], // 正确落子点（可能多个）
//   explanation: { zh: string, en: string },
// }
```

### AI 评估分值表

```javascript
const SCORE_TABLE = {
  five:         100000,  // 五连（必胜）
  open_four:     10000,  // 活四
  four:           1000,  // 冲四
  open_three:      500,  // 活三
  three:           100,  // 眠三
  double_four:   50000,  // 双四
  double_three:   5000,  // 双三
  two:              10,  // 活二
}
```

### localStorage 键名

```javascript
const STORAGE_KEYS = {
  LANG: 'wuziqi_lang',
  PROGRESS_CHAPTERS: 'wuziqi_chapters',
  PROGRESS_PUZZLES: 'wuziqi_puzzles',
}
```

---

## 正确性属性

*属性（Property）是在系统所有合法执行路径上都应成立的特征或行为——本质上是对系统应做什么的形式化陈述。属性是人类可读规范与机器可验证正确性保证之间的桥梁。*

### 属性 1：初始棋盘为空

*对于任意* 新创建的 Board，所有 225 个格子的状态均应为 EMPTY（0），且棋盘尺寸为 15×15。

**验证需求：1.1**

---

### 属性 2：落子后格子状态与玩家切换

*对于任意* 棋盘状态和任意空格子 (r, c)，当前玩家（stone）落子后：(1) 该格子状态等于 stone；(2) 当前玩家切换为对方玩家。

**验证需求：2.1, 2.4**

---

### 属性 3：已占格子落子被忽略

*对于任意* 棋盘状态和任意已有棋子的格子 (r, c)，再次落子后棋盘状态不变，当前玩家不切换。

**验证需求：2.3**

---

### 属性 4：五连胜利判定正确性

*对于任意* 棋盘状态，在任意位置 (r, c) 落下 stone 后，RuleEngine.checkWin 返回 true 当且仅当该位置在横、纵、左斜、右斜四个方向中至少一个方向上存在连续 5 个同色棋子。

**验证需求：3.1**

---

### 属性 5：游戏结束后落子被拒绝

*对于任意* 已处于 GAME_OVER 状态的游戏，任何落子操作都不应改变棋盘状态，winner 字段保持不变。

**验证需求：3.2, 3.3**

---

### 属性 6：重置后状态完全清空

*对于任意* 游戏状态（包括进行中、已结束、有悔棋历史的状态），执行 reset() 后：棋盘所有格子为空、当前玩家为黑方（stone=1）、winner 为 0、undoStack 为空。

**验证需求：5.2, 8.8**

---

### 属性 7：悔棋操作的 Round-Trip 正确性

*对于任意* 落子序列 [m1, m2, ..., mn]（n ≥ 1），依次落子后执行一次悔棋，棋盘状态应等于执行 [m1, ..., m(n-1)] 后的棋盘状态，当前玩家应回到执行 mn 的玩家。

**验证需求：8.4**

---

### 属性 8：悔棋可用性与开关状态一致

*对于任意* 游戏状态，悔棋操作可执行当且仅当：undoEnabled 为 true 且 undoStack 非空。当 undoEnabled 为 false 或 undoStack 为空时，悔棋操作应被拒绝且不改变任何状态。

**验证需求：8.2, 8.3, 8.6, 8.7**

---

### 属性 9：PvE 模式下悔棋生成非空提示

*对于任意* PvE 模式下的游戏状态（undoStack 非空），执行悔棋后，undoHint 字段应为非空字符串。

**验证需求：8.5**

---

### 属性 10：AI 搜索深度与难度一致

*对于任意* AI 难度设置，AIEngine 实际使用的搜索深度应满足：简单 ≤ 2，中等 = 3，困难 ≥ 4。

**验证需求：9.5, 9.6, 9.7**

---

### 属性 11：AI 思考期间落子被拒绝

*对于任意* 处于 AI_THINKING 状态的游戏，玩家的落子操作应被拒绝，棋盘状态不变。

**验证需求：9.10**

---

### 属性 12：练习题判题正确性

*对于任意* 练习题，点击 correctMoves 中的任意位置应返回"正确"状态；点击不在 correctMoves 中的任意空格子应返回"错误"状态。

**验证需求：10.8, 10.9**

---

### 属性 13：进度记录 Round-Trip

*对于任意* 章节 ID 或练习题 ID，调用 markChapterDone/markPuzzleDone 后，isChapterDone/isPuzzleDone 应返回 true。

**验证需求：10.10**

---

### 属性 14：语言切换覆盖所有文本键

*对于任意* 语言（zh/en），I18n 字典中所有键在该语言下均应存在对应的非空翻译字符串。切换语言后，t(key) 对所有已知键均应返回非空字符串。

**验证需求：10.12, 10.13**

---

## 错误处理

### 边界条件

| 场景 | 处理方式 |
|------|----------|
| 点击棋盘外区域 | pixelToCell 返回 null，Game 忽略该事件 |
| 点击已有棋子的格子 | Game 忽略，棋盘状态不变（属性 3） |
| 游戏结束后点击棋盘 | Game 忽略，棋盘状态不变（属性 5） |
| AI 思考期间点击棋盘 | Game 忽略，棋盘状态不变（属性 11） |
| 空历史栈时点击悔棋 | Game 忽略，不改变状态（属性 8） |
| 禁止悔棋时点击悔棋 | Game 忽略，不改变状态（属性 8） |
| localStorage 不可用 | ProgressTracker 降级为内存存储，游戏正常运行 |
| Canvas 不支持 | 显示降级提示文本，建议用户升级浏览器 |

### AI 引擎错误处理

- 若 AIEngine 在搜索过程中未找到任何候选落子点（极端情况：棋盘已满），返回 null，Game 层检测到 null 后触发平局判定
- AIEngine 使用 setTimeout 异步执行，避免阻塞 UI 线程；若计算超时（> 3s），使用当前最佳结果或随机候选点兜底

### 学习模式错误处理

- 若 localStorage 读取失败，进度从零开始，不影响学习功能
- 练习题落子点验证：仅接受棋盘范围内的空格子点击，越界或已占格子点击被忽略

---

## 测试策略

### 双轨测试方法

本项目采用单元测试 + 属性测试的双轨方法：
- 单元测试：验证具体示例、边界条件和错误场景
- 属性测试：验证对所有输入均成立的普遍性质

两者互补：单元测试捕获具体 bug，属性测试验证通用正确性。

### 属性测试配置

- 属性测试库：[fast-check](https://github.com/dubzzz/fast-check)（JavaScript，无需构建工具，可内联）
- 每个属性测试最少运行 100 次迭代
- 每个属性测试必须通过注释引用设计文档中的属性编号
- 标签格式：`// Feature: wuziqi, Property N: <属性描述>`

### 属性测试实现要点

每个正确性属性对应一个属性测试：

```javascript
// Feature: wuziqi, Property 1: 初始棋盘为空
fc.assert(fc.property(fc.constant(null), () => {
  const board = Board.create();
  return board.length === 15 &&
    board.every(row => row.length === 15 && row.every(cell => cell === 0));
}), { numRuns: 100 });

// Feature: wuziqi, Property 4: 五连胜利判定正确性
fc.assert(fc.property(
  fc.integer({ min: 0, max: 14 }),  // 起始行
  fc.integer({ min: 0, max: 10 }),  // 起始列（留空间放5子）
  fc.constantFrom(1, 2),            // 棋子颜色
  (r, c, stone) => {
    let board = Board.create();
    // 在横向放置5个同色子
    for (let i = 0; i < 5; i++) board = Board.set(board, r, c + i, stone);
    return RuleEngine.checkWin(board, r, c + 4, stone) === true;
  }
), { numRuns: 100 });
```

### 单元测试覆盖范围

| 模块 | 测试重点 |
|------|----------|
| Board | create、clone、get/set、isInBounds、isFull |
| RuleEngine | 四方向五连检测、平局检测、边界格子 |
| UndoManager | push/pop/peek、空栈操作、clear |
| AIEngine | 各难度搜索深度、必胜局面识别、必防局面识别 |
| PatternLib | 六种棋型识别、评分计算 |
| I18n | 所有键在 zh/en 下均有翻译、语言切换 |
| ProgressTracker | 标记/查询进度、localStorage 降级 |
| LearningModeUI | 练习题判题逻辑（正确/错误答案） |

### 集成测试场景

1. 完整 PvP 对局：落子 → 胜负判定 → 重置
2. 完整 PvE 对局：玩家落子 → AI 响应 → 悔棋 → 提示生成
3. 学习模式流程：进入 → 阅读章节 → 完成练习题 → 进度记录
4. 语言切换：中文 → 英文 → 验证所有文本更新

### 测试文件结构

由于项目为单 HTML 文件，测试代码组织如下：
- 核心逻辑模块（Board、RuleEngine、AIEngine 等）提取为可独立测试的纯函数
- 测试文件：`wuziqi.test.js`（使用 Vitest 或直接在浏览器中运行 fast-check）
- 运行命令：`npx vitest --run wuziqi.test.js`
