# 实现计划：wuziqi-frontend-backend

## 概述

将现有五子棋单页应用（`wuziqi/index.html`）重构为前后端分离架构。迁移策略：先提取游戏逻辑到 `server/gameLogic/`，再创建 WebSocket 服务器，最后重构前端并更新测试路径。

## 任务

- [x] 1. 提取游戏逻辑模块到 server/gameLogic/
  - [x] 1.1 创建 server/gameLogic/board.js
    - 从 `index.html` 提取 `Board` 类（`createBoard`、`clone`、`isInBounds`、`isEmpty` 等方法）
    - 改为 CommonJS `module.exports = { Board, STONE, BOARD_SIZE }`
    - _需求：3.1、3.2、3.5_

  - [ ]* 1.2 为 Board 模块编写属性测试
    - **属性 5：坐标越界或重复落子被拒绝**
    - **验证：需求 3.1、3.2、10.1**

  - [x] 1.3 创建 server/gameLogic/patternLib.js
    - 从 `index.html` 提取 `PatternLib` 和 `SCORE_TABLE`
    - 改为 CommonJS `module.exports = { PatternLib, SCORE_TABLE }`
    - _需求：4.1、5.4_

  - [x] 1.4 创建 server/gameLogic/ruleEngine.js
    - 从 `index.html` 提取 `RuleEngine`（`checkWin`、`checkForbidden`、`checkDraw`）
    - 改为 CommonJS `module.exports = { RuleEngine }`
    - _需求：3.1、3.7、4.1–4.6_

  - [ ]* 1.5 为 RuleEngine 编写属性测试
    - **属性 9：胜负判断正确性**
    - **验证：需求 3.7、5.9**
    - **属性 10：禁手规则正确拒绝非法落子**
    - **验证：需求 4.2、4.3、4.4、4.6**
    - **属性 11：禁手规则关闭时黑方可在任意空位落子**
    - **验证：需求 4.5**

  - [x] 1.6 创建 server/gameLogic/aiEngine.js
    - 从 `index.html` 提取 `AIEngine`（Minimax + Alpha-Beta + VCF）
    - 暴露 `getBestMoveSync(board, aiStone, difficulty)` 和 `getAiReason(board, move, aiStone)`
    - 将置换表上限从 200,000 提升至 500,000
    - 改为 CommonJS `module.exports = { AIEngine }`
    - _需求：5.1、5.4–5.8_

  - [ ]* 1.7 为 AIEngine 编写属性测试
    - **属性 13：AI 优先选择立即获胜**
    - **验证：需求 5.4**

  - [x] 1.8 创建 server/gameLogic/undoManager.js
    - 从 `index.html` 提取 `UndoManager`（`push`、`pop`、`canUndo`）
    - 改为 CommonJS `module.exports = { UndoManager }`
    - _需求：6.1–6.5_

  - [ ]* 1.9 为 UndoManager 编写属性测试
    - **属性 14：悔棋 round-trip**
    - **验证：需求 6.1**
    - **属性 15：悔棋步数与模式一致**
    - **验证：需求 6.2、6.3**

- [ ] 2. 更新测试路径并验证游戏逻辑
  - [-] 2.1 更新 wuziqi/wuziqi.test.js 中的 import 路径
    - 将所有 import 从 `index.html` 内联逻辑改为指向 `server/gameLogic/` 对应模块
    - 确保现有测试用例全部通过
    - _需求：3.1–3.9、4.1–4.6、5.1–5.9、6.1–6.6_

  - [ ]* 2.2 运行全量测试确认基线
    - 执行 `vitest --run` 确认所有现有测试通过
    - _需求：全部_

- [ ] 3. 检查点 — 确保所有测试通过，如有问题请告知用户

- [ ] 4. 创建 WebSocket 服务器
  - [ ] 4.1 创建 server/package.json
    - 添加 `ws ^8.x` 依赖
    - 添加 `start` 脚本：`node server.js`
    - _需求：1.1、1.2_

  - [ ] 4.2 创建 server/sessionManager.js
    - 实现 `SessionManager` 类：`createSession`、`handleMessage`、`_handleGameStart`、`_handlePlaceStone`、`_handleUndo`、`_triggerAI`
    - `_handlePlaceStone` 按前置/后置条件实现：禁手检查 → 落子 → 胜负判断 → 快照入栈
    - PVE 模式下 `_triggerAI` 在 `setImmediate` 中调用 `getBestMoveSync`，5s 超时 fallback
    - 每个 WebSocket 连接维护独立 `GameSession`（`sessionId` 隔离）
    - _需求：2.1–2.6、3.1–3.9、5.1–5.9、6.1–6.6、10.2_

  - [ ]* 4.3 为 SessionManager 编写属性测试
    - **属性 2：非法消息不改变会话状态**
    - **验证：需求 1.6、9.6、10.3**
    - **属性 3：游戏初始化后棋盘为空**
    - **验证：需求 2.1、2.5**
    - **属性 4：会话隔离**
    - **验证：需求 2.6、10.2**
    - **属性 6：非当前玩家落子被拒绝**
    - **验证：需求 3.3**
    - **属性 7：游戏结束后落子被拒绝**
    - **验证：需求 3.4**
    - **属性 8：合法落子后状态一致性**
    - **验证：需求 3.5、3.6**
    - **属性 12：PVE 模式下 AI 自动落子并返回原因**
    - **验证：需求 5.1、5.3**

  - [ ] 4.4 创建 server/server.js
    - 使用 `ws` 库启动 WebSocket 服务器（默认端口 8080）
    - 每个连接调用 `SessionManager.createSession`，消息路由到 `handleMessage`
    - 连接关闭时清理会话
    - 对非法 JSON 返回 `ERROR {code: "INVALID_MESSAGE"}`
    - _需求：1.1、1.2、1.6、9.3、9.6、10.3_

  - [ ]* 4.5 为消息协议编写属性测试
    - **属性 19：消息序列化 round-trip**
    - **验证：需求 9.1、9.2**
    - **属性 20：GAME_STATE 中 board 始终为 15×15**
    - **验证：需求 9.5**

- [ ] 5. 检查点 — 确保所有测试通过，如有问题请告知用户

- [ ] 6. 重构前端
  - [ ] 6.1 创建 client/wsClient.js
    - 实现 `WsClient` 类：`connect(onMessage)`、`send(msg)`、`_reconnect()`
    - 指数退避重连：1s、2s、4s、8s、16s，最多 5 次
    - 重连期间触发 UI 显示"连接中断，重连中…"
    - 所有消息 JSON 序列化/反序列化
    - _需求：1.1–1.5、9.1、9.4_

  - [ ]* 6.2 为 WsClient 编写属性测试
    - **属性 1：指数退避重连**
    - **验证：需求 1.3**

  - [ ] 6.3 创建 client/renderer.js
    - 从 `index.html` 提取 Canvas 渲染逻辑：`renderBoard`、`renderStone`、`highlightLastMove`、`markForbidden`
    - 接受外部传入的 `FrontendState`，不包含任何游戏逻辑
    - _需求：7.1、7.2、7.4_

  - [ ]* 6.4 为 Renderer 编写属性测试
    - **属性 17：游戏结束状态触发正确 UI**
    - **验证：需求 7.3**

  - [ ] 6.5 创建 client/index.html（重构前端主文件）
    - 删除所有游戏逻辑（Board、RuleEngine、PatternLib、AIEngine、UndoManager）
    - 保留 UI/Canvas/I18n/学习模式章节文本和练习题内容
    - 引入 `wsClient.js` 和 `renderer.js`
    - 实现 `FrontendState` 本地状态镜像，收到 `GAME_STATE` 后同步更新并调用 `renderer.renderBoard`
    - 收到 `UNDO_RESULT` 后更新状态并重新渲染
    - 收到 `HINT_RESPONSE` 后标记建议位置并显示 reason
    - 用户点击棋盘发送 `PLACE_STONE`，点击新游戏发送 `GAME_START`，点击悔棋发送 `UNDO_REQUEST`
    - _需求：7.1–7.6、8.3、8.4_

  - [ ]* 6.6 为前端状态同步编写属性测试
    - **属性 16：前端状态与服务端消息同步**
    - **验证：需求 7.1**

- [ ] 7. 集成与端到端验证
  - [ ] 7.1 更新根级 package.json 测试脚本
    - 确保 `vitest --run` 能覆盖 `server/gameLogic/` 和新增属性测试
    - _需求：全部_

  - [ ]* 7.2 编写集成测试（server/server.test.js）
    - 使用 `ws` 客户端模拟完整 PVE 对局流程：GAME_START → PLACE_STONE → GAME_STATE（含 AI 落子）
    - 测试悔棋流程：UNDO_REQUEST → UNDO_RESULT
    - 测试禁手拒绝流程：PLACE_STONE（禁手位置）→ ERROR FORBIDDEN_MOVE
    - **属性 18：提示落子位置合法**
    - **验证：需求 8.1**
    - _需求：1.6、2.1–2.6、3.1–3.9、4.1–4.6、5.1–5.9、6.1–6.6_

- [ ] 8. 最终检查点 — 确保所有测试通过，如有问题请告知用户

## 备注

- 标有 `*` 的子任务为可选项，可跳过以加快 MVP 进度
- 每个任务均引用具体需求条款以保证可追溯性
- 检查点确保增量验证，避免集成阶段爆发大量问题
- 属性测试使用 `fast-check`（已在 `package.json` 中配置）
- 迁移过程中保持 `wuziqi/index.html` 原文件不变，直到 `client/index.html` 完全可用
