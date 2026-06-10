# 实现计划：五子棋 H5 游戏

## 概述

按三层架构（Engine → Game → UI）逐步实现，每层完成后集成到单个 `index.html` 文件。测试代码写入 `wuziqi.test.js`，使用 fast-check 进行属性测试。

## 任务

- [x] 1. 搭建项目骨架与核心数据类型
  - 创建 `wuziqi/index.html`，内联 `<style>` 和 `<script>` 占位块
  - 定义常量：`STONE`、`GAME_MODE`、`DIFFICULTY`、`DEPTH_MAP`、`LANG`、`STORAGE_KEYS`
  - 创建 `wuziqi/wuziqi.test.js`，引入 fast-check，导出待测模块
  - _需求：6.1, 6.2, 7.3_

- [x] 2. 实现 Engine Layer：Board 模块
  - [x] 2.1 实现 `Board` 模块（`create`、`clone`、`get`、`set`、`isEmpty`、`isFull`、`isInBounds`）
    - 棋盘为 15×15 二维数组，`set` 返回新棋盘（不可变）
    - _需求：1.1, 2.1, 2.3_

  - [x]* 2.2 为 Board 编写属性测试
    - **属性 1：初始棋盘为空**
    - **验证需求：1.1**

  - [x]* 2.3 为 Board 编写属性测试
    - **属性 2：落子后格子状态与玩家切换**
    - **验证需求：2.1, 2.4**

  - [x]* 2.4 为 Board 编写属性测试
    - **属性 3：已占格子落子被忽略**
    - **验证需求：2.3**

- [ ] 3. 实现 Engine Layer：RuleEngine 模块
  - [x] 3.1 实现 `RuleEngine`（`countDirection`、`checkWin`、`checkDraw`）
    - 检查横、纵、左斜、右斜四方向五连；棋盘满且无胜者为平局
    - _需求：3.1, 3.4_

  - [x]* 3.2 为 RuleEngine 编写属性测试
    - **属性 4：五连胜利判定正确性**
    - **验证需求：3.1**

- [x] 4. 实现 Engine Layer：PatternLib 模块
  - [x] 4.1 实现 `PatternLib`（`PATTERNS` 枚举、`identify`、`score`）
    - 识别活四、冲四、活三、眠三、双三、双四六种棋型，返回对应分值
    - _需求：10.4_

  - [x]* 4.2 为 PatternLib 编写单元测试
    - 测试六种棋型的识别与评分
    - _需求：10.4_

- [ ] 5. 实现 Engine Layer：AIEngine 模块
  - [x] 5.1 实现 `AIEngine._getCandidates`、`_evaluate`、`_minimax`（含 Alpha-Beta 剪枝）
    - 评估函数使用 `SCORE_TABLE` 和 `PatternLib.score`
    - _需求：9.3, 9.5, 9.6, 9.7_

  - [x] 5.2 实现 `AIEngine.getBestMove`，按 `DEPTH_MAP` 映射难度到搜索深度
    - 使用 `setTimeout` 异步执行，超时兜底随机候选点
    - _需求：9.3, 9.5, 9.6, 9.7, 9.8_

  - [x] 5.3 实现 `AIEngine.getUndoHint`，分析被撤销落子并生成中英文提示文本
    - _需求：8.5_

  - [x]* 5.4 为 AIEngine 编写属性测试
    - **属性 10：AI 搜索深度与难度一致**
    - **验证需求：9.5, 9.6, 9.7**

  - [x]* 5.5 为 AIEngine 编写单元测试
    - 测试必胜局面识别（困难模式应选择获胜位置）
    - 测试必防局面识别（应阻止对手五连）
    - _需求：9.3, 9.7_

- [x] 6. 检查点 —— Engine Layer 完成
  - 确保所有测试通过，向用户确认 Engine Layer 实现无误后继续。

- [x] 7. 实现 Game Layer：UndoManager 模块
  - [x] 7.1 实现 `UndoManager`（`create`、`push`、`pop`、`peek`、`isEmpty`、`clear`、`size`）
    - 操作返回新状态（不可变），便于快照管理
    - _需求：8.4, 8.7, 8.8_

  - [x]* 7.2 为 UndoManager 编写属性测试
    - **属性 7：悔棋操作的 Round-Trip 正确性**
    - **验证需求：8.4**

  - [x]* 7.3 为 UndoManager 编写属性测试
    - **属性 8：悔棋可用性与开关状态一致**
    - **验证需求：8.2, 8.3, 8.6, 8.7**

- [x] 8. 实现 Game Layer：I18n 模块
  - [x] 8.1 实现 `I18n`（`_dict` 内联中英文字典、`setLang`、`t`）
    - 字典覆盖所有 UI 文本键（游戏状态、按钮、学习模式章节标题等）
    - _需求：10.11, 10.12, 10.13_

  - [x]* 8.2 为 I18n 编写属性测试
    - **属性 14：语言切换覆盖所有文本键**
    - **验证需求：10.12, 10.13**

- [x] 9. 实现 Game Layer：ProgressTracker 模块
  - [x] 9.1 实现 `ProgressTracker`（`markChapterDone`、`markPuzzleDone`、`isChapterDone`、`isPuzzleDone`、`getProgress`、`reset`）
    - 优先使用 `localStorage`，不可用时降级为内存存储
    - _需求：10.10_

  - [x]* 9.2 为 ProgressTracker 编写属性测试
    - **属性 13：进度记录 Round-Trip**
    - **验证需求：10.10**

- [x] 10. 实现 Game Layer：Game 协调器
  - [x] 10.1 实现 `Game` 状态机（`init`、`reset`、`handleClick`、`setMode`、`setDifficulty`、`setUndoEnabled`、`setLang`）
    - 状态：`idle → playing → ai_thinking → game_over`
    - `handleClick` 在 `game_over` 或 `ai_thinking` 状态下拒绝落子
    - _需求：2.1, 2.3, 2.4, 3.2, 3.3, 5.2, 9.9, 9.10_

  - [x] 10.2 实现 `Game.undo`，集成 `UndoManager`、`AIEngine.getUndoHint`（PvE 模式）
    - _需求：8.2, 8.3, 8.4, 8.5, 8.6, 8.7_

  - [x]* 10.3 为 Game 编写属性测试
    - **属性 5：游戏结束后落子被拒绝**
    - **验证需求：3.2, 3.3**

  - [x]* 10.4 为 Game 编写属性测试
    - **属性 6：重置后状态完全清空**
    - **验证需求：5.2, 8.8**

  - [x]* 10.5 为 Game 编写属性测试
    - **属性 9：PvE 模式下悔棋生成非空提示**
    - **验证需求：8.5**

  - [x]* 10.6 为 Game 编写属性测试
    - **属性 11：AI 思考期间落子被拒绝**
    - **验证需求：9.10**

- [x] 11. 检查点 —— Game Layer 完成
  - 确保所有测试通过，向用户确认 Game Layer 实现无误后继续。

- [x] 12. 实现 UI Layer：Renderer 模块
  - [x] 12.1 实现 `Renderer`（`init`、`drawBoard`、`drawStone`、`drawLastMoveMarker`、`drawWinLine`、`clear`、`cellToPixel`、`pixelToCell`）
    - Canvas 绘制：网格线、A-O 列标、1-15 行标、天元与星位实心点
    - 黑子：黑色实心圆；白子：白色实心圆 + 黑色边框；最后落子标记
    - _需求：1.2, 1.3, 1.4, 2.2, 2.5_

  - [ ]* 12.2 为 Renderer 编写单元测试
    - 测试 `cellToPixel` / `pixelToCell` 坐标转换的互逆性
    - 测试越界坐标返回 null
    - _需求：1.2_

- [x] 13. 实现 UI Layer：EventHandler 与主界面布局
  - [x] 13.1 在 `index.html` 中实现主界面 HTML 结构与 CSS 样式
    - 布局：Canvas 棋盘 + 侧边控制面板（模式选择、难度选择、悔棋开关、悔棋按钮、重新开始按钮、语言切换、当前玩家显示、AI 思考提示）
    - _需求：4.1, 5.1, 8.1, 9.1, 9.4, 9.10, 10.11_

  - [x] 13.2 实现 `EventHandler`，绑定 Canvas 点击、按钮事件到 `Game` 方法
    - Canvas 点击 → `Renderer.pixelToCell` → `Game.handleClick`
    - 悔棋按钮状态与 `undoEnabled` 和 `undoStack` 同步（需求 8.2, 8.3, 8.6, 8.7）
    - _需求：2.1, 4.2, 5.1, 8.2, 8.3, 9.1_

- [x] 14. 实现 UI Layer：LearningModeUI 模块
  - [x] 14.1 定义学习模式内容数据（5 个章节 + 至少 5 道练习题），中英双语
    - 章节：基础规则、常见棋型（含棋盘示意图）、进攻技巧、防守技巧、互动练习
    - _需求：10.2, 10.3, 10.4, 10.5, 10.6, 10.7_

  - [x] 14.2 实现 `LearningModeUI`（`show`、`hide`、`renderChapter`、`renderPuzzle`、`handlePuzzleClick`、`updateProgress`）
    - 练习题判题：点击 `correctMoves` 中的位置显示正确提示，否则显示错误提示
    - 进度通过 `ProgressTracker` 持久化，学习路径中视觉标记已完成章节/练习题
    - _需求：10.1, 10.7, 10.8, 10.9, 10.10_

  - [ ]* 14.3 为 LearningModeUI 编写属性测试
    - **属性 12：练习题判题正确性**
    - **验证需求：10.8, 10.9**

- [x] 15. 集成：将所有模块串联到 index.html
  - [x] 15.1 将所有模块（Board、RuleEngine、PatternLib、AIEngine、UndoManager、I18n、ProgressTracker、Game、Renderer、EventHandler、LearningModeUI）按依赖顺序内联到 `<script>` 块
    - 确保无外部依赖，支持 `file://` 和 HTTP/HTTPS 协议
    - _需求：6.1, 6.2, 6.3, 7.1, 7.2, 7.3_

  - [x] 15.2 实现对战模式与学习模式的切换入口，连接 `LearningModeUI.show/hide` 与主界面
    - _需求：10.1_

  - [x] 15.3 添加 Canvas 不支持时的降级提示文本
    - _需求：错误处理_

- [x] 16. 最终检查点 —— 确保所有测试通过
  - 运行 `npx vitest --run wuziqi/wuziqi.test.js`，确保所有属性测试和单元测试通过，向用户确认后完成。

## 备注

- 标记 `*` 的子任务为可选测试任务，可跳过以加快 MVP 交付
- 每个任务引用具体需求条款以保证可追溯性
- 属性测试注释格式：`// Feature: wuziqi, Property N: <属性描述>`
- 运行测试命令：`npx vitest --run wuziqi/wuziqi.test.js`
