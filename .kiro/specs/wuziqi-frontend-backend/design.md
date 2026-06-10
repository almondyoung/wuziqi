# 设计文档：wuziqi-frontend-backend

## 概述

将现有五子棋单页应用（`wuziqi/index.html`）重构为前后端分离架构。核心动机是将 AI 的 Minimax + Alpha-Beta 搜索（depth 2–4）从浏览器主线程迁移到 Node.js 后端，彻底解决 AI 计算阻塞 UI 导致页面卡死的问题。前端保留所有 UI 渲染与用户交互逻辑，后端负责 AI 计算和游戏规则验证，两者通过 WebSocket 实时通信。

重构后前端仍为纯 HTML/CSS/JS（无框架），后端为 Node.js + `ws` 库，整体依赖极简，部署简单。现有功能（PVP/PVE、AI 难度、悔棋、禁手规则、学习模式）全部保留。


## 系统架构

```mermaid
graph TD
    subgraph Browser["浏览器（前端）"]
        UI["UI 渲染层\n(Canvas + DOM)"]
        GS["GameState\n(本地状态镜像)"]
        WSC["WebSocket Client\n(wsClient.js)"]
        UI --> GS
        GS --> WSC
    end

    subgraph Server["Node.js 后端"]
        WSS["WebSocket Server\n(server.js)"]
        SM["SessionManager\n(每连接一个会话)"]
        RE["RuleEngine\n(规则验证)"]
        AI["AIEngine\n(Minimax + Alpha-Beta)"]
        WSS --> SM
        SM --> RE
        SM --> AI
    end

    WSC <-->|"WebSocket\n(JSON 消息)"| WSS
```

### 职责划分

| 职责 | 前端 | 后端 |
|------|------|------|
| Canvas 棋盘渲染 | ✅ | ❌ |
| 用户点击/交互 | ✅ | ❌ |
| 本地棋盘状态镜像 | ✅ | ❌ |
| 游戏规则验证（落子合法性、禁手） | ❌ | ✅ |
| 胜负/平局判断 | ❌ | ✅ |
| AI 计算（Minimax + VCF） | ❌ | ✅ |
| 悔棋状态管理 | ❌ | ✅ |
| 学习模式内容 | ✅ | ❌ |
| 国际化（i18n） | ✅ | ❌ |


## 通信协议（WebSocket 消息格式）

所有消息均为 JSON，通过 WebSocket 双向传输。

### 消息结构约定

```typescript
// 客户端 → 服务端
interface ClientMessage {
  type: ClientMsgType;
  payload: object;
}

// 服务端 → 客户端
interface ServerMessage {
  type: ServerMsgType;
  payload: object;
}
```

### 客户端 → 服务端消息

```typescript
// 1. 新游戏 / 重置
{ type: "GAME_START", payload: { mode: "pvp" | "pve", difficulty: "easy" | "medium" | "hard", forbiddenRule: boolean } }

// 2. 玩家落子
{ type: "PLACE_STONE", payload: { r: number, c: number } }

// 3. 悔棋请求
{ type: "UNDO_REQUEST", payload: {} }

// 4. 请求 AI 提示（学习模式 hint）
{ type: "HINT_REQUEST", payload: { board: number[][], stone: 1 | 2, difficulty: string } }
```

### 服务端 → 客户端消息

```typescript
// 1. 游戏状态更新（落子成功后）
{
  type: "GAME_STATE",
  payload: {
    board: number[][],          // 15×15 棋盘
    lastMove: { r: number, c: number, stone: 1 | 2 } | null,
    currentTurn: 1 | 2,         // STONE.BLACK=1, STONE.WHITE=2
    status: "playing" | "black_win" | "white_win" | "draw",
    forbiddenMove: string | null, // "double_three" | "double_four" | "overline" | null
    aiReason: string | null,    // PVE 模式下 AI 落子说明
    undoAvailable: boolean,
    moveCount: number
  }
}

// 2. 错误响应
{ type: "ERROR", payload: { code: string, message: string } }

// 3. AI 提示响应
{ type: "HINT_RESPONSE", payload: { r: number, c: number, reason: string } }

// 4. 悔棋结果
{ type: "UNDO_RESULT", payload: { success: boolean, board: number[][], currentTurn: 1 | 2, moveCount: number } }
```

### 错误码

| code | 含义 |
|------|------|
| `INVALID_MOVE` | 落子位置非法（越界或已有棋子） |
| `FORBIDDEN_MOVE` | 黑方禁手 |
| `NOT_YOUR_TURN` | 非当前玩家回合 |
| `UNDO_UNAVAILABLE` | 无可悔棋步骤 |
| `GAME_OVER` | 游戏已结束，无法落子 |


## 序列图：核心交互流程

### PVE 模式落子流程

```mermaid
sequenceDiagram
    participant U as 用户（浏览器）
    participant F as 前端 wsClient
    participant S as 后端 SessionManager
    participant AI as AIEngine

    U->>F: 点击棋盘 (r, c)
    F->>S: PLACE_STONE {r, c}
    S->>S: RuleEngine.checkForbidden()
    alt 禁手
        S-->>F: ERROR {code: "FORBIDDEN_MOVE"}
        F-->>U: 显示禁手提示
    else 合法落子
        S->>S: 更新棋盘状态
        S->>S: RuleEngine.checkWin()
        alt 玩家获胜
            S-->>F: GAME_STATE {status: "black_win"}
            F-->>U: 渲染胜利画面
        else 游戏继续
            S-->>F: GAME_STATE {status: "playing", currentTurn: 2}
            F-->>U: 渲染落子 + 显示"AI思考中"
            S->>AI: getBestMove(board, WHITE, difficulty)
            Note over AI: 在 Node.js 线程中计算<br/>不阻塞浏览器
            AI-->>S: {r, c}
            S->>S: 更新棋盘 + checkWin
            S-->>F: GAME_STATE {lastMove, aiReason, ...}
            F-->>U: 渲染 AI 落子 + 显示思路
        end
    end
```

### 悔棋流程

```mermaid
sequenceDiagram
    participant U as 用户
    participant F as 前端
    participant S as 后端 SessionManager

    U->>F: 点击"悔棋"
    F->>S: UNDO_REQUEST {}
    S->>S: UndoManager.pop() × 2（PVE撤销玩家+AI各一步）
    alt 栈为空
        S-->>F: ERROR {code: "UNDO_UNAVAILABLE"}
    else 成功
        S-->>F: UNDO_RESULT {board, currentTurn, moveCount}
        F-->>U: 重新渲染棋盘
    end
```


## 数据模型

### 服务端会话状态

```typescript
interface GameSession {
  id: string;                          // WebSocket 连接 ID
  board: number[][];                   // 15×15，0=空 1=黑 2=白
  currentTurn: 1 | 2;
  mode: "pvp" | "pve";
  difficulty: "easy" | "medium" | "hard";
  forbiddenRule: boolean;
  status: "playing" | "black_win" | "white_win" | "draw";
  undoStack: BoardSnapshot[];          // 悔棋快照栈
  moveCount: number;
  aiStone: 2;                          // PVE 模式下 AI 执白
}

interface BoardSnapshot {
  board: number[][];
  currentTurn: 1 | 2;
  lastMove: { r: number; c: number; stone: 1 | 2 };
}
```

### 前端本地状态（镜像）

```typescript
interface FrontendState {
  board: number[][];          // 与服务端同步的棋盘镜像
  currentTurn: 1 | 2;
  status: GameStatus;
  lastMove: MoveInfo | null;
  isAiThinking: boolean;      // 控制 UI loading 状态
  undoAvailable: boolean;
  mode: GameMode;
  difficulty: Difficulty;
  lang: "zh" | "en";
}
```


## 目录结构

```
wuziqi/
├── server/
│   ├── server.js          # WebSocket 服务器入口（ws 库）
│   ├── sessionManager.js  # 会话管理，处理消息路由
│   ├── gameLogic/
│   │   ├── board.js       # Board 模块（从 index.html 提取）
│   │   ├── ruleEngine.js  # RuleEngine 模块
│   │   ├── patternLib.js  # PatternLib + SCORE_TABLE
│   │   ├── aiEngine.js    # AIEngine（Minimax + VCF）
│   │   └── undoManager.js # UndoManager 模块
│   └── package.json       # { "ws": "^8.x" }
├── client/
│   ├── index.html         # 重构后的前端（仅 UI + wsClient）
│   ├── wsClient.js        # WebSocket 客户端封装
│   └── renderer.js        # Canvas 渲染逻辑（从 index.html 提取）
└── package.json           # 根级（可选，用于统一脚本）
```

> 学习模式内容（章节文本、练习题）保留在前端，不需要后端支持。

## 关键模块接口

### server/server.js

```javascript
// 启动 WebSocket 服务器
function startServer(port = 8080): WebSocketServer

// 消息处理入口（每个连接）
function handleConnection(ws: WebSocket): void
```

### server/sessionManager.js

```javascript
class SessionManager {
  // 创建新会话
  createSession(ws, config): GameSession

  // 处理客户端消息，返回响应消息
  handleMessage(sessionId, message): ServerMessage | ServerMessage[]

  // 处理 PLACE_STONE
  _handlePlaceStone(session, r, c): ServerMessage

  // 处理 UNDO_REQUEST
  _handleUndo(session): ServerMessage

  // 处理 GAME_START
  _handleGameStart(session, config): ServerMessage

  // PVE 模式：触发 AI 计算并发送结果
  _triggerAI(session, ws): void
}
```

### server/gameLogic/aiEngine.js

```javascript
// 同步接口（供服务端直接调用，Node.js 不阻塞浏览器）
function getBestMoveSync(board, aiStone, difficulty): { r: number, c: number } | null

// 生成 AI 落子说明文本
function getAiReason(boardAfterMove, move, aiStone): string
```

### client/wsClient.js

```javascript
class WsClient {
  constructor(url: string)

  // 连接并注册消息处理器
  connect(onMessage: (msg: ServerMessage) => void): void

  // 发送消息
  send(msg: ClientMessage): void

  // 断线重连（指数退避，最多 5 次）
  _reconnect(): void

  onOpen: () => void
  onClose: () => void
  onError: (err: Event) => void
}
```

### client/renderer.js

```javascript
// 渲染完整棋盘（棋盘线 + 所有棋子）
function renderBoard(ctx, board, lastMove): void

// 渲染单个棋子（带落子动画）
function renderStone(ctx, r, c, stone, animate): void

// 高亮最后落子位置
function highlightLastMove(ctx, r, c): void

// 显示禁手标记
function markForbidden(ctx, r, c): void
```


## 关键函数形式化规约

### SessionManager._handlePlaceStone(session, r, c)

**前置条件：**
- `session.status === "playing"`
- `0 <= r < 15` 且 `0 <= c < 15`
- `session.board[r][c] === STONE.EMPTY`
- `session.currentTurn` 与落子方一致

**后置条件：**
- 若禁手：返回 `ERROR {code: "FORBIDDEN_MOVE"}`，棋盘不变
- 若合法：`session.board[r][c] === stone`，`session.moveCount` 加 1
- 若获胜：`session.status` 更新为对应胜利状态
- 若平局：`session.status === "draw"`
- 快照压入 `session.undoStack`

**循环不变量：** N/A（无循环）

### AIEngine.getBestMoveSync(board, aiStone, difficulty)

**前置条件：**
- `board` 为合法 15×15 棋盘（值域 {0,1,2}）
- `aiStone ∈ {1, 2}`
- `difficulty ∈ {"easy", "medium", "hard"}`

**后置条件：**
- 返回 `{r, c}` 使得 `board[r][c] === 0`
- 若棋盘无空格，返回 `null`
- 优先级：立即获胜 > 阻止对手获胜 > VCF > Minimax

**Minimax 循环不变量：**
- 每次递归调用时，`alpha <= beta`（剪枝条件）
- 置换表中缓存的值对应的棋盘状态与键严格对应

### UndoManager（服务端）

```pascal
PROCEDURE handleUndo(session)
  INPUT: session (GameSession)
  OUTPUT: ServerMessage

  IF session.mode = "pve" THEN
    // PVE 模式：同时撤销 AI 和玩家各一步
    result1 ← UndoManager.pop(session.undoStack)
    IF result1 = null THEN RETURN ERROR("UNDO_UNAVAILABLE") END IF
    result2 ← UndoManager.pop(result1.manager)
    IF result2 = null THEN
      // 只有一步（开局第一步），只撤销一步
      session.board ← result1.snapshot.board
      session.currentTurn ← result1.snapshot.currentTurn
    ELSE
      session.board ← result2.snapshot.board
      session.currentTurn ← result2.snapshot.currentTurn
      session.undoStack ← result2.manager
    END IF
  ELSE
    // PVP 模式：撤销一步
    result ← UndoManager.pop(session.undoStack)
    IF result = null THEN RETURN ERROR("UNDO_UNAVAILABLE") END IF
    session.board ← result.snapshot.board
    session.currentTurn ← result.snapshot.currentTurn
    session.undoStack ← result.manager
  END IF

  RETURN UNDO_RESULT { board, currentTurn, moveCount }
END PROCEDURE
```


## 错误处理

### 场景 1：WebSocket 断线

**条件：** 网络中断或服务端重启  
**前端响应：** `wsClient._reconnect()` 指数退避重连（1s, 2s, 4s, 8s, 16s），UI 显示"连接中断，重连中…"  
**恢复：** 重连成功后发送 `GAME_START` 重置游戏（会话状态不持久化，重连即重开）

### 场景 2：AI 计算超时

**条件：** `getBestMoveSync` 超过 5 秒未返回（极端情况）  
**后端响应：** 服务端设置 5s 超时，超时后返回候选点中启发式分数最高的位置作为 fallback  
**前端响应：** 超时前显示"AI 思考中…"，收到响应后正常渲染

### 场景 3：非法消息

**条件：** 客户端发送格式错误的 JSON 或未知 `type`  
**后端响应：** 返回 `ERROR {code: "INVALID_MESSAGE", message: "..."}`，会话状态不变

### 场景 4：并发落子（PVP 模式）

**条件：** 两个客户端同时落子（未来多人扩展场景，当前单连接不涉及）  
**设计决策：** 当前每个 WebSocket 连接对应独立会话，无并发问题

## 性能考量

- **AI 计算不阻塞浏览器**：迁移到 Node.js 后，Minimax 在服务端同步执行，浏览器主线程完全空闲
- **置换表大小**：服务端内存充裕，`_ttableMaxSize` 可从 200,000 提升至 500,000
- **连接数**：单机 Node.js 可轻松支持数百并发 WebSocket 连接（每局独立会话）
- **棋盘传输大小**：15×15 = 225 个整数，JSON 序列化约 500 字节，网络开销可忽略

## 安全考量

- **输入验证**：服务端对所有 `r, c` 坐标做边界检查，拒绝越界请求
- **会话隔离**：每个 WebSocket 连接有独立 `sessionId`，无法操作他人会话
- **DoS 防护**：可在 `server.js` 中限制单 IP 连接数（可选，生产环境建议添加）
- **无持久化**：游戏状态仅存内存，无数据库，无 SQL 注入风险

## 依赖

| 依赖 | 版本 | 用途 |
|------|------|------|
| `ws` | ^8.x | Node.js WebSocket 服务器 |
| Node.js | >=18 | 服务端运行时 |
| 浏览器原生 WebSocket API | — | 前端通信 |

> 前端零依赖，无需打包工具。后端仅需 `ws` 一个 npm 包。

## 迁移策略

1. **提取游戏逻辑**：将 `index.html` 中的 `Board`、`RuleEngine`、`PatternLib`、`AIEngine`、`UndoManager` 模块原样复制到 `server/gameLogic/`，改为 CommonJS `module.exports`
2. **重构前端**：`index.html` 删除所有游戏逻辑，保留 UI/Canvas/I18n/学习模式，新增 `wsClient.js` 替代直接调用
3. **现有测试**：`wuziqi.test.js` 中的单元测试直接复用，只需调整 `import` 路径指向 `server/gameLogic/`
4. **渐进验证**：先跑通 PVE 单局流程，再验证悔棋、禁手、PVP 模式


---

## 正确性属性

*属性（Property）是在系统所有合法执行路径上都应成立的行为特征——即对"系统应该做什么"的形式化陈述，是人类可读规约与机器可验证正确性保证之间的桥梁。*

### 属性 1：指数退避重连

*对于任意* 断线事件序列，WsClient 的重连间隔应严格遵循 1s、2s、4s、8s、16s 的指数退避序列，且总重试次数不超过 5 次。

**验证需求：需求 1.3**

---

### 属性 2：非法消息不改变会话状态

*对于任意* 格式错误的 JSON 字符串或包含未知 `type` 字段的消息，后端应返回 `ERROR {code: "INVALID_MESSAGE"}`，且对应 `GameSession` 的所有字段（`board`、`currentTurn`、`status`、`moveCount`）均保持不变。

**验证需求：需求 1.6、需求 9.6、需求 10.3**

---

### 属性 3：游戏初始化后棋盘为空

*对于任意* 合法的 `GAME_START` 配置（任意 `mode`、`difficulty`、`forbiddenRule` 组合），后端返回的 `GAME_STATE` 中 `board` 应为全零的 15×15 矩阵，`currentTurn` 应为 1，`status` 应为 `"playing"`。

**验证需求：需求 2.1、需求 2.5**

---

### 属性 4：会话隔离

*对于任意* 两个并发 WebSocket 连接 A 和 B，连接 A 的任意操作（落子、悔棋、新游戏）不应改变连接 B 的 `GameSession` 状态。

**验证需求：需求 2.6、需求 10.2**

---

### 属性 5：坐标越界或重复落子被拒绝

*对于任意* `PLACE_STONE` 消息，若 `r` 或 `c` 不在 `[0, 14]` 范围内，或 `board[r][c] !== 0`，则后端应返回 `ERROR {code: "INVALID_MOVE"}` 且棋盘状态不变。

**验证需求：需求 3.1、需求 3.2、需求 10.1**

---

### 属性 6：非当前玩家落子被拒绝

*对于任意* 游戏会话，若落子方与 `session.currentTurn` 不一致，则后端应返回 `ERROR {code: "NOT_YOUR_TURN"}` 且棋盘状态不变。

**验证需求：需求 3.3**

---

### 属性 7：游戏结束后落子被拒绝

*对于任意* `status !== "playing"` 的游戏会话，任意 `PLACE_STONE` 请求应返回 `ERROR {code: "GAME_OVER"}` 且棋盘状态不变。

**验证需求：需求 3.4**

---

### 属性 8：合法落子后状态一致性

*对于任意* 合法落子（坐标在范围内、目标位置为空、轮到当前玩家、游戏进行中），落子后 `session.board[r][c]` 应等于当前玩家棋子值，`session.moveCount` 应恰好加 1，`session.undoStack` 长度应恰好加 1。

**验证需求：需求 3.5、需求 3.6**

---

### 属性 9：胜负判断正确性

*对于任意* 棋盘局面，若某玩家在某方向上形成连续五子，则下一次合法落子完成该五连后，后端返回的 `status` 应为对应玩家的胜利状态（`"black_win"` 或 `"white_win"`），且后续落子应被 `GAME_OVER` 错误拒绝。

**验证需求：需求 3.7、需求 5.9**

---

### 属性 10：禁手规则正确拒绝非法落子

*对于任意* 启用禁手规则（`forbiddenRule = true`）的游戏会话，若黑方（`stone = 1`）尝试在构成双三、双四或长连的位置落子，则后端应返回对应的 `FORBIDDEN_MOVE` 错误且棋盘不变；若白方在相同位置落子，则应被允许（不受禁手约束）。

**验证需求：需求 4.2、需求 4.3、需求 4.4、需求 4.6**

---

### 属性 11：禁手规则关闭时黑方可在任意空位落子

*对于任意* 禁手规则关闭（`forbiddenRule = false`）的游戏会话，黑方在任意空位落子均不应因禁手原因被拒绝。

**验证需求：需求 4.5**

---

### 属性 12：PVE 模式下 AI 自动落子并返回原因

*对于任意* PVE 模式下的合法玩家落子（游戏继续），后端在返回玩家落子的 `GAME_STATE` 后，应再次返回包含 AI 落子的 `GAME_STATE`，且该消息的 `aiReason` 字段为非空字符串，AI 落子位置 `board[r][c]` 应为 2（白子）。

**验证需求：需求 5.1、需求 5.3**

---

### 属性 13：AI 优先选择立即获胜

*对于任意* 棋盘局面，若存在使 AI 立即获胜的落子位置，则 `AIEngine.getBestMoveSync` 应返回该位置，而非其他位置。

**验证需求：需求 5.4**

---

### 属性 14：悔棋 round-trip

*对于任意* 游戏序列（N 步合法落子），执行悔棋后棋盘状态应与第 N-1 步（PVP）或第 N-2 步（PVE）落子后的棋盘状态完全一致。

**验证需求：需求 6.1**

---

### 属性 15：悔棋步数与模式一致

*对于任意* 有记录的游戏会话，PVP 模式下悔棋后 `moveCount` 应恰好减少 1；PVE 模式下（有两步以上记录时）悔棋后 `moveCount` 应恰好减少 2。

**验证需求：需求 6.2、需求 6.3**

---

### 属性 16：前端状态与服务端消息同步

*对于任意* 收到的 `GAME_STATE` 消息，前端本地 `FrontendState.board` 应与消息中的 `board` 字段完全一致，`currentTurn`、`status`、`undoAvailable` 等字段同理。

**验证需求：需求 7.1**

---

### 属性 17：游戏结束状态触发正确 UI

*对于任意* `status` 为 `"black_win"`、`"white_win"` 或 `"draw"` 的 `GAME_STATE` 消息，前端应显示对应的游戏结束界面，且不同结束状态对应不同的显示内容。

**验证需求：需求 7.3**

---

### 属性 18：提示落子位置合法

*对于任意* 合法棋盘局面的 `HINT_REQUEST`，后端返回的 `HINT_RESPONSE` 中 `{r, c}` 应满足 `board[r][c] === 0`（目标位置为空）。

**验证需求：需求 8.1**

---

### 属性 19：消息序列化 round-trip

*对于任意* 合法的 `ClientMessage` 或 `ServerMessage` 对象，将其序列化为 JSON 字符串后再反序列化，应得到与原对象等价的对象（所有字段值相同）。

**验证需求：需求 9.1、需求 9.2**

---

### 属性 20：GAME_STATE 中 board 始终为 15×15

*对于任意* 触发 `GAME_STATE` 响应的操作（落子、悔棋、新游戏），响应中的 `board` 字段应始终为恰好 15 行、每行恰好 15 个整数的二维数组，且所有值属于 `{0, 1, 2}`。

**验证需求：需求 9.5**
