# 需求文档

## 简介

本项目是一个纯 H5 五子棋游戏，所有代码由单个 HTML 文件（或少量静态文件）组成，用户既可通过浏览器直接打开本地文件（`file://` 协议）游玩，也可将文件部署到任意 HTTP 静态服务器后通过 HTTP 地址访问。游戏支持双人本地对战与人机对战，提供悔棋功能（可开关）、AI 难度选择，以及面向新手的学习模式。

## 词汇表

- **Game**：五子棋游戏整体，负责协调棋盘、玩家和规则。
- **Board**：棋盘，15×15 的网格，记录每个交叉点的落子状态。
- **Cell**：棋盘上的单个交叉点，可处于空、黑子或白子三种状态之一。
- **Stone**：棋子，分为黑子（Black）和白子（White）。
- **Player**：玩家，分为玩家一（执黑）和玩家二（执白）。
- **Move**：一次落子操作，包含落子位置（行、列）和棋子颜色。
- **Win_Condition**：胜利条件，同色棋子在横、竖、斜任意方向连续达到 5 个。
- **Renderer**：渲染器，负责将棋盘状态绘制到 HTML Canvas 上。
- **Rule_Engine**：规则引擎，负责判断落子合法性和胜负。
- **AI_Engine**：AI 引擎，纯前端实现，基于 Minimax + Alpha-Beta 剪枝算法为人机对战模式生成落子决策。
- **Undo_Manager**：悔棋管理器，维护落子历史栈，支持撤销最近一步操作。
- **Game_Mode**：游戏模式，分为"双人对战（PvP）"和"人机对战（PvE）"两种。
- **Undo_Mode**：悔棋模式，分为"允许悔棋"和"禁止悔棋"两种，通过开关控制。
- **AI_Difficulty**：AI 难度，分为"简单"、"中等"和"困难"三档，影响 AI_Engine 的搜索深度。
- **Undo_Hint**：悔棋提示，AI 对战中悔棋时由 AI_Engine 分析当前局面并给出教学性文字说明，解释上一步的问题及更优选择。
- **UI_Language**：界面语言，支持中文（默认）和英文两种，可由玩家在设置中切换。
- **Learning_Mode**：学习模式，提供规则讲解、棋型介绍、技巧说明及互动练习，支持中英文双语内容。
- **Pattern**：棋型，指棋盘上具有特定战略意义的棋子组合，如活四、冲四、活三、眠三、双三、双四等。
- **Practice_Puzzle**：互动练习题，给出预设棋盘局面，要求玩家找出最佳落子点。

## 需求

### 需求 1：棋盘初始化与渲染

**用户故事：** 作为玩家，我希望打开页面后看到一个标准五子棋棋盘，以便开始游戏。

#### 验收标准

1. THE **Game** SHALL 在页面加载完成后自动初始化一个 15×15 的 **Board**。
2. THE **Renderer** SHALL 将 **Board** 绘制为带有网格线的棋盘，网格线交叉点数量为 15×15。
3. THE **Renderer** SHALL 在棋盘边缘显示行列坐标标识（A-O 列，1-15 行）。
4. THE **Renderer** SHALL 在棋盘中心交叉点（天元）及四个星位绘制实心圆点标记。

---

### 需求 2：落子操作

**用户故事：** 作为玩家，我希望点击棋盘交叉点来落子，以便进行对弈。

#### 验收标准

1. WHEN 玩家点击棋盘上某个 **Cell**，THE **Game** SHALL 在该 **Cell** 落下当前 **Player** 的 **Stone**。
2. WHEN 玩家点击棋盘上某个 **Cell**，THE **Renderer** SHALL 将新落下的 **Stone** 绘制在对应交叉点上，黑子为黑色实心圆，白子为白色实心圆（带黑色边框）。
3. IF 玩家点击的 **Cell** 已有 **Stone**，THEN THE **Game** SHALL 忽略该点击操作，不改变棋盘状态。
4. WHEN 落子成功，THE **Game** SHALL 将当前 **Player** 切换为另一位 **Player**。
5. THE **Renderer** SHALL 在最后落下的 **Stone** 上显示一个小标记，以区分最新落子位置。

---

### 需求 3：胜负判断

**用户故事：** 作为玩家，我希望游戏能自动判断胜负，以便知道比赛结果。

#### 验收标准

1. WHEN 一枚 **Stone** 落下后，THE **Rule_Engine** SHALL 检查该 **Stone** 在横向、纵向、左斜向、右斜向四个方向上是否形成连续 5 个同色 **Stone**。
2. WHEN **Rule_Engine** 判定某 **Player** 获胜，THE **Game** SHALL 在页面上显示获胜方信息（"黑方获胜"或"白方获胜"）。
3. WHEN **Rule_Engine** 判定某 **Player** 获胜，THE **Game** SHALL 禁止后续任何落子操作，直到游戏重置。
4. WHEN **Board** 上所有 225 个 **Cell** 均已落子且无 **Player** 获胜，THE **Game** SHALL 显示平局信息。

---

### 需求 4：游戏状态显示

**用户故事：** 作为玩家，我希望随时看到当前轮到哪方落子，以便掌握游戏进度。

#### 验收标准

1. THE **Renderer** SHALL 在棋盘外区域持续显示当前轮到落子的 **Player** 信息（"黑方落子"或"白方落子"）。
2. WHILE 游戏进行中，THE **Renderer** SHALL 实时更新当前 **Player** 的显示，与每次落子切换保持同步。

---

### 需求 5：游戏重置

**用户故事：** 作为玩家，我希望能随时重新开始一局游戏，以便再次对弈。

#### 验收标准

1. THE **Game** SHALL 在页面上提供一个"重新开始"按钮。
2. WHEN 玩家点击"重新开始"按钮，THE **Game** SHALL 清空 **Board** 上所有 **Stone**，将当前 **Player** 重置为玩家一（黑方），并清除胜负信息。
3. WHEN 玩家点击"重新开始"按钮，THE **Renderer** SHALL 重新绘制空白 **Board**。

---

### 需求 6：无服务器运行

**用户故事：** 作为玩家，我希望只用浏览器打开本地文件就能游玩，无需安装任何软件或启动服务器。

#### 验收标准

1. THE **Game** SHALL 以单个独立 HTML 文件的形式交付，所有 CSS 和 JavaScript 内联在该文件中。
2. THE **Game** SHALL 不依赖任何外部网络请求（CDN、API、字体服务等）。
3. WHEN 用户通过浏览器的"打开文件"功能（`file://` 协议）加载该 HTML 文件，THE **Game** SHALL 正常初始化并可完整游玩。

---

### 需求 7：HTTP 服务器支持

**用户故事：** 作为开发者或运营者，我希望将游戏部署到 HTTP 静态服务器后用户仍可正常访问，以便通过网址分享游戏。

#### 验收标准

1. THE **Game** SHALL 不使用任何仅在 `file://` 协议下有效的浏览器 API（如未经授权的本地文件读取）。
2. WHEN 用户通过 HTTP 或 HTTPS 地址访问游戏页面，THE **Game** SHALL 正常初始化并可完整游玩，与 `file://` 协议下行为一致。
3. THE **Game** SHALL 不依赖服务器端动态能力（如 SSR、API 接口），所有逻辑在客户端运行。

---

### 需求 8：悔棋功能（可开关）

**用户故事：** 作为玩家，我希望能选择是否允许悔棋，并在允许悔棋时撤销最近一步落子，以便灵活控制对局规则；在 AI 对战中悔棋时，我还希望获得教学提示，帮助我理解为何要悔棋以及更好的选择。

#### 验收标准

1. THE **Game** SHALL 在页面上提供一个悔棋模式开关（Toggle），默认状态为"允许悔棋"。
2. WHEN 玩家切换悔棋模式开关，THE **Game** SHALL 立即更新 **Undo_Mode** 并同步悔棋按钮的可用状态。
3. WHILE **Undo_Mode** 为"允许悔棋"且 **Undo_Manager** 中存在历史落子记录，THE **Game** SHALL 提供可点击的悔棋按钮。
4. WHEN 玩家点击悔棋按钮，THE **Undo_Manager** SHALL 从历史栈中移除最近一步 **Move**，THE **Board** SHALL 恢复至该步落子前的状态，THE **Game** SHALL 将当前 **Player** 切换回执行该步的 **Player**。
5. WHEN **Game_Mode** 为"人机对战"且玩家点击悔棋按钮，THE **AI_Engine** SHALL 分析被撤销的 **Move** 及当前局面，生成一条 **Undo_Hint** 并在棋盘旁显示，说明该步的问题（如"此步落子后对手可形成活四"）及推荐的替代方向。
6. WHILE **Undo_Mode** 为"禁止悔棋"，THE **Game** SHALL 禁用悔棋按钮（置灰或隐藏）。
7. IF **Undo_Manager** 中无历史落子记录，THEN THE **Game** SHALL 禁用悔棋按钮。
8. WHEN 游戏重置，THE **Undo_Manager** SHALL 清空历史落子栈。

---

### 需求 9：AI 对战功能

**用户故事：** 作为玩家，我希望能与 AI 对战，并可选择 AI 难度，以便在无对手时练习或挑战自我。

#### 验收标准

1. THE **Game** SHALL 提供游戏模式选择，支持"双人对战（PvP）"和"人机对战（PvE）"两种 **Game_Mode**。
2. WHEN **Game_Mode** 为"人机对战"，THE **Game** SHALL 指定玩家执黑先行，**AI_Engine** 执白后行。
3. WHEN **Game_Mode** 为"人机对战"且轮到 **AI_Engine** 落子，THE **AI_Engine** SHALL 在 3 秒内完成计算并自动落子。
4. THE **Game** SHALL 提供 **AI_Difficulty** 选择，包含"简单"、"中等"和"困难"三档。
5. WHILE **AI_Difficulty** 为"简单"，THE **AI_Engine** SHALL 使用不超过 2 层的搜索深度生成落子决策。
6. WHILE **AI_Difficulty** 为"中等"，THE **AI_Engine** SHALL 使用 3 层搜索深度生成落子决策。
7. WHILE **AI_Difficulty** 为"困难"，THE **AI_Engine** SHALL 使用不低于 4 层搜索深度配合 Alpha-Beta 剪枝生成落子决策。
8. THE **AI_Engine** SHALL 完全在客户端（浏览器）运行，不发起任何网络请求。
9. WHEN **Game_Mode** 切换，THE **Game** SHALL 自动重置当前对局。
10. IF **Game_Mode** 为"人机对战"，THEN THE **Game** SHALL 在 **AI_Engine** 计算期间禁止玩家落子，并显示"AI 思考中"提示。

---

### 需求 10：学习模式（教学功能）

**用户故事：** 作为新手玩家，我希望通过学习模式了解五子棋规则、常见棋型和对战技巧，并通过互动练习加深理解，以便快速提升棋力；同时希望界面语言可在中英文之间切换，以适应不同语言背景的玩家。

#### 验收标准

1. THE **Game** SHALL 提供"对战模式"与"学习模式"的切换入口，两种模式可随时切换。
2. WHEN 进入 **Learning_Mode**，THE **Game** SHALL 展示包含以下章节的学习路径：基础规则、常见棋型、进攻技巧、防守技巧、互动练习。
3. THE **Learning_Mode** SHALL 包含基础规则讲解，内容涵盖棋盘介绍、落子规则及胜利条件。
4. THE **Learning_Mode** SHALL 介绍以下 **Pattern**：活四、冲四、活三、眠三、双三、双四，每种棋型附有棋盘示意图和文字说明。
5. THE **Learning_Mode** SHALL 包含进攻技巧说明，内容涵盖如何构建连续威胁和多方向进攻。
6. THE **Learning_Mode** SHALL 包含防守技巧说明，内容涵盖如何识别对手威胁并及时封堵。
7. THE **Learning_Mode** SHALL 提供至少 5 道 **Practice_Puzzle**，每道题给出预设棋盘局面并要求玩家点击最佳落子点。
8. WHEN 玩家在 **Practice_Puzzle** 中点击正确落子点，THE **Learning_Mode** SHALL 显示正确提示并说明原因。
9. IF 玩家在 **Practice_Puzzle** 中点击错误落子点，THEN THE **Learning_Mode** SHALL 显示错误提示并引导玩家重试或查看答案。
10. THE **Learning_Mode** SHALL 记录玩家已完成的章节和练习题，在学习路径中以视觉方式标记进度。
11. THE **Game** SHALL 提供 **UI_Language** 切换控件，默认显示中文，玩家可切换为英文。
12. WHEN 玩家切换 **UI_Language**，THE **Learning_Mode** SHALL 将所有教学文本（章节标题、规则说明、棋型描述、练习提示）切换为对应语言，棋盘示意图保持不变。
13. WHILE **UI_Language** 为英文，THE **Learning_Mode** SHALL 以英文显示所有界面文本；WHILE **UI_Language** 为中文，THE **Learning_Mode** SHALL 以中文显示所有界面文本。
