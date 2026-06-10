# 需求文档

## 简介

将现有五子棋单页应用重构为前后端分离架构。前端（纯 HTML/CSS/JS）负责 UI 渲染与用户交互，后端（Node.js + ws）负责游戏规则验证、胜负判断和 AI 计算（Minimax + Alpha-Beta）。两者通过 WebSocket 实时通信。核心目标是将 AI 计算从浏览器主线程迁移到 Node.js，彻底解决 AI 搜索阻塞 UI 的问题，同时完整保留现有功能（PVP/PVE、AI 难度、悔棋、禁手规则、学习模式）。

## 词汇表

- **Frontend（前端）**: 运行在浏览器中的 HTML/CSS/JS 应用，负责 UI 渲染和用户交互
- **Backend（后端）**: 运行在 Node.js 上的 WebSocket 服务器，负责游戏逻辑和 AI 计算
- **WsClient**: 前端 WebSocket 客户端封装模块（`wsClient.js`）
- **SessionManager**: 后端会话管理模块，每个 WebSocket 连接对应一个独立会话
- **RuleEngine**: 后端规则验证模块，负责落子合法性检查、禁手判断、胜负判断
- **AIEngine**: 后端 AI 计算模块，实现 Minimax + Alpha-Beta 剪枝搜索
- **UndoManager**: 后端悔棋管理模块，维护棋盘快照栈
- **Renderer**: 前端 Canvas 渲染模块（`renderer.js`）
- **GameSession**: 后端单局游戏会话状态对象
- **BoardSnapshot**: 悔棋快照，记录某一时刻的棋盘状态
- **STONE**: 棋子枚举，EMPTY=0，BLACK=1，WHITE=2
- **PVP**: 双人对战模式（Player vs Player）
- **PVE**: 人机对战模式（Player vs Engine），玩家执黑，AI 执白
- **ClientMessage**: 客户端发往服务端的 JSON 消息
- **ServerMessage**: 服务端发往客户端的 JSON 消息

---

## 需求

### 需求 1：WebSocket 连接管理

**用户故事：** 作为玩家，我希望前端能自动建立并维护与后端的 WebSocket 连接，以便游戏交互实时响应。

#### 验收标准

1. WHEN 前端页面加载完成，THE WsClient SHALL 自动向后端发起 WebSocket 连接
2. WHEN WebSocket 连接成功建立，THE WsClient SHALL 触发 `onOpen` 回调并准备发送消息
3. IF WebSocket 连接断开，THEN THE WsClient SHALL 按指数退避策略（1s、2s、4s、8s、16s）最多重试 5 次重新连接
4. WHILE 重连尝试进行中，THE Frontend SHALL 在界面上显示"连接中断，重连中…"提示
5. IF 5 次重连均失败，THEN THE WsClient SHALL 停止重连并通知用户连接失败
6. WHEN 收到格式错误的 JSON 或未知 `type` 的消息，THE Backend SHALL 返回 `ERROR {code: "INVALID_MESSAGE"}` 且会话状态不变

---

### 需求 2：游戏初始化

**用户故事：** 作为玩家，我希望能选择游戏模式、AI 难度和禁手规则后开始新游戏，以便按自己的偏好对局。

#### 验收标准

1. WHEN 前端发送 `GAME_START` 消息，THE SessionManager SHALL 创建新的 `GameSession` 并初始化 15×15 空棋盘
2. WHEN `GAME_START` 消息中 `mode` 为 `"pvp"`，THE SessionManager SHALL 将会话模式设置为 PVP
3. WHEN `GAME_START` 消息中 `mode` 为 `"pve"`，THE SessionManager SHALL 将会话模式设置为 PVE 且 AI 执白（`aiStone = 2`）
4. WHEN `GAME_START` 消息中 `forbiddenRule` 为 `true`，THE RuleEngine SHALL 在后续落子中启用黑方禁手检查
5. WHEN 新游戏初始化完成，THE Backend SHALL 返回 `GAME_STATE` 消息，其中 `currentTurn = 1`（黑方先行）、`status = "playing"`、`board` 为全零矩阵
6. THE SessionManager SHALL 为每个 WebSocket 连接维护独立的 `GameSession`，不同连接的会话状态互不影响

---

### 需求 3：落子与规则验证

**用户故事：** 作为玩家，我希望点击棋盘后后端验证落子合法性并更新游戏状态，以便保证对局规则正确执行。

#### 验收标准

1. WHEN 前端发送 `PLACE_STONE {r, c}`，THE RuleEngine SHALL 验证坐标 `r` 和 `c` 均在 `[0, 14]` 范围内
2. IF 坐标越界或目标位置已有棋子，THEN THE Backend SHALL 返回 `ERROR {code: "INVALID_MOVE"}` 且棋盘状态不变
3. IF 当前不是该玩家的回合，THEN THE Backend SHALL 返回 `ERROR {code: "NOT_YOUR_TURN"}` 且棋盘状态不变
4. IF 游戏已结束（`status != "playing"`），THEN THE Backend SHALL 返回 `ERROR {code: "GAME_OVER"}` 且棋盘状态不变
5. WHEN 落子合法，THE SessionManager SHALL 将 `session.board[r][c]` 设置为当前玩家棋子值，并将 `session.moveCount` 加 1
6. WHEN 落子合法，THE SessionManager SHALL 将当前棋盘快照压入 `session.undoStack`
7. WHEN 落子后 RuleEngine 判定获胜，THE Backend SHALL 返回 `GAME_STATE`，其中 `status` 为 `"black_win"` 或 `"white_win"`
8. WHEN 棋盘落满且无获胜方，THE Backend SHALL 返回 `GAME_STATE`，其中 `status = "draw"`
9. WHEN 落子合法且游戏继续，THE Backend SHALL 返回 `GAME_STATE`，其中包含更新后的 `board`、`lastMove`、`currentTurn`、`undoAvailable`

---

### 需求 4：禁手规则

**用户故事：** 作为玩家，我希望在启用禁手规则时黑方的禁手落子被拒绝，以便保证对局公平性。

#### 验收标准

1. WHILE `session.forbiddenRule = true` 且当前落子方为黑方（`stone = 1`），THE RuleEngine SHALL 在落子前检查该位置是否构成禁手
2. IF 落子位置构成双三禁手，THEN THE Backend SHALL 返回 `ERROR {code: "FORBIDDEN_MOVE", payload: {forbiddenMove: "double_three"}}` 且棋盘不变
3. IF 落子位置构成双四禁手，THEN THE Backend SHALL 返回 `ERROR {code: "FORBIDDEN_MOVE", payload: {forbiddenMove: "double_four"}}` 且棋盘不变
4. IF 落子位置构成长连禁手（超过五子），THEN THE Backend SHALL 返回 `ERROR {code: "FORBIDDEN_MOVE", payload: {forbiddenMove: "overline"}}` 且棋盘不变
5. WHEN `session.forbiddenRule = false`，THE RuleEngine SHALL 跳过禁手检查，允许黑方在任意空位落子
6. WHEN 白方（`stone = 2`）落子，THE RuleEngine SHALL 跳过禁手检查，不受禁手规则约束

---

### 需求 5：PVE 模式 AI 计算

**用户故事：** 作为玩家，我希望在 PVE 模式下 AI 在服务端计算落子位置，以便 AI 思考时浏览器界面不卡顿。

#### 验收标准

1. WHEN PVE 模式下玩家合法落子且游戏继续，THE SessionManager SHALL 在服务端异步触发 AIEngine 计算最佳落子位置
2. WHILE AIEngine 计算进行中，THE Frontend SHALL 显示"AI 思考中…"加载状态，且界面保持可交互
3. WHEN AIEngine 计算完成，THE Backend SHALL 将 AI 落子应用到棋盘并返回包含 `aiReason` 字段的 `GAME_STATE` 消息
4. THE AIEngine SHALL 按优先级顺序选择落子：立即获胜 > 阻止对手获胜 > VCF > Minimax 评估
5. WHEN `difficulty = "easy"`，THE AIEngine SHALL 使用较浅的搜索深度（depth 2）
6. WHEN `difficulty = "medium"`，THE AIEngine SHALL 使用中等搜索深度（depth 3）
7. WHEN `difficulty = "hard"`，THE AIEngine SHALL 使用较深的搜索深度（depth 4）
8. IF AIEngine 计算超过 5 秒，THEN THE Backend SHALL 返回候选点中启发式分数最高的位置作为 fallback 落子
9. WHEN AIEngine 落子后判定 AI 获胜，THE Backend SHALL 返回 `GAME_STATE {status: "white_win"}`

---

### 需求 6：悔棋

**用户故事：** 作为玩家，我希望能撤销上一步落子，以便纠正失误或重新思考策略。

#### 验收标准

1. WHEN 前端发送 `UNDO_REQUEST`，THE UndoManager SHALL 从 `session.undoStack` 弹出快照并恢复棋盘状态
2. WHEN PVE 模式下执行悔棋，THE UndoManager SHALL 同时撤销 AI 和玩家各一步（共弹出两个快照）
3. WHEN PVP 模式下执行悔棋，THE UndoManager SHALL 撤销最近一步（弹出一个快照）
4. IF `session.undoStack` 为空，THEN THE Backend SHALL 返回 `ERROR {code: "UNDO_UNAVAILABLE"}`
5. WHEN PVE 模式下仅有一步记录（开局第一步），THE UndoManager SHALL 只撤销该一步
6. WHEN 悔棋成功，THE Backend SHALL 返回 `UNDO_RESULT {success: true, board, currentTurn, moveCount}`
7. WHEN 悔棋成功，THE Frontend SHALL 重新渲染棋盘以反映撤销后的状态

---

### 需求 7：前端渲染与状态同步

**用户故事：** 作为玩家，我希望前端界面实时反映服务端的游戏状态，以便获得流畅的对局体验。

#### 验收标准

1. WHEN 前端收到 `GAME_STATE` 消息，THE Frontend SHALL 用消息中的 `board` 数据更新本地状态镜像并重新渲染 Canvas 棋盘
2. WHEN 前端收到 `GAME_STATE` 消息且 `lastMove` 不为 null，THE Renderer SHALL 高亮显示最后落子位置
3. WHEN 前端收到 `GAME_STATE` 且 `status` 为 `"black_win"` 或 `"white_win"` 或 `"draw"`，THE Frontend SHALL 显示对应的游戏结束界面
4. WHEN 前端收到 `ERROR {code: "FORBIDDEN_MOVE"}`，THE Renderer SHALL 在对应位置显示禁手标记并提示玩家
5. WHEN 前端收到 `UNDO_RESULT`，THE Frontend SHALL 用返回的 `board` 和 `currentTurn` 更新本地状态并重新渲染
6. THE Frontend SHALL 在本地维护与服务端同步的棋盘状态镜像（`FrontendState.board`），不在前端独立计算游戏逻辑

---

### 需求 8：学习模式与 AI 提示

**用户故事：** 作为玩家，我希望在学习模式下获得 AI 的落子建议，以便提升棋艺。

#### 验收标准

1. WHEN 前端发送 `HINT_REQUEST {board, stone, difficulty}`，THE AIEngine SHALL 计算并返回当前局面下的最佳落子建议
2. WHEN AIEngine 计算完成，THE Backend SHALL 返回 `HINT_RESPONSE {r, c, reason}`，其中 `reason` 为落子理由说明
3. THE Frontend SHALL 在学习模式的章节文本和练习题内容中保留所有现有内容，不依赖后端提供
4. WHEN 学习模式下收到 `HINT_RESPONSE`，THE Frontend SHALL 在棋盘上标记建议落子位置并显示 `reason` 文本

---

### 需求 9：消息协议与序列化

**用户故事：** 作为开发者，我希望前后端通过结构化的 JSON 消息通信，以便协议清晰、易于调试和扩展。

#### 验收标准

1. THE WsClient SHALL 将所有 ClientMessage 序列化为 JSON 字符串后通过 WebSocket 发送
2. THE Backend SHALL 将所有 ServerMessage 序列化为 JSON 字符串后通过 WebSocket 发送
3. WHEN 后端收到消息，THE SessionManager SHALL 将 JSON 字符串反序列化为 ClientMessage 对象后处理
4. WHEN 前端收到消息，THE WsClient SHALL 将 JSON 字符串反序列化为 ServerMessage 对象后分发给对应处理器
5. THE Backend SHALL 确保 `GAME_STATE` 消息中的 `board` 字段始终为完整的 15×15 二维数组（225 个整数）
6. IF 反序列化失败（非法 JSON），THEN THE Backend SHALL 返回 `ERROR {code: "INVALID_MESSAGE"}` 且会话状态不变

---

### 需求 10：安全与输入验证

**用户故事：** 作为系统管理员，我希望后端对所有客户端输入进行验证，以便防止非法操作破坏游戏状态。

#### 验收标准

1. THE RuleEngine SHALL 对所有 `PLACE_STONE` 消息中的 `r` 和 `c` 坐标执行边界检查（`0 <= r, c <= 14`）
2. THE SessionManager SHALL 确保每个 WebSocket 连接只能操作其自身对应的 `GameSession`
3. IF 客户端发送的消息缺少必要字段，THEN THE Backend SHALL 返回 `ERROR {code: "INVALID_MESSAGE"}` 且会话状态不变
4. THE Backend SHALL 在内存中维护游戏状态，不持久化到数据库，以消除 SQL 注入等持久化层安全风险
