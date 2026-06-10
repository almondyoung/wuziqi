# 五子棋 / Gomoku

一个功能完整的五子棋游戏，包含 Rust 后端（WebSocket 服务 + AI 引擎）和 Vue 3 前端（Canvas 棋盘）。

## 目录结构

```
wuziqi/
├── backend/                          # Rust 后端
│   ├── src/
│   │   ├── main.rs                   # 入口：启动 HTTP + WebSocket 服务
│   │   ├── lib.rs                    # 库根
│   │   ├── config.rs                 # 配置（端口、DB 地址等）
│   │   ├── game/                     # 游戏核心逻辑
│   │   │   ├── mod.rs
│   │   │   ├── board.rs              # 棋盘数据结构（15×15）
│   │   │   ├── stone.rs              # 棋子类型枚举
│   │   │   ├── pattern.rs            # 棋型库：冲四、活三、眠三等评分
│   │   │   ├── rules.rs              # 规则引擎：五连判定、禁手检测
│   │   │   └── game_state.rs         # 游戏状态管理：落子、悔棋、快照
│   │   ├── ai/                       # AI 引擎
│   │   │   ├── mod.rs
│   │   │   ├── ai_engine.rs          # AI 入口：按难度调度 VCF + Minimax
│   │   │   ├── minimax.rs            # Minimax + Alpha-Beta 搜索
│   │   │   ├── candidates.rs         # 候选点生成（基于棋型评分）
│   │   │   ├── evaluate.rs           # 棋盘评估函数
│   │   │   ├── vcf.rs                # VCF（Victory Continuous Fast）搜索
│   │   │   └── tt.rs                 # 置换表（Transposition Table）
│   │   ├── ws/                       # WebSocket 层
│   │   │   ├── mod.rs
│   │   │   ├── protocol.rs           # 消息协议定义（ClientMessage / ServerMessage）
│   │   │   ├── room.rs               # 房间管理（创建、加入、广播）
│   │   │   └── handler.rs            # 消息处理分发
│   │   ├── api/                      # REST API
│   │   │   ├── mod.rs
│   │   │   ├── puzzle.rs             # 习题 API
│   │   │   ├── learning.rs           # 学习进度 API
│   │   │   ├── replay.rs             # 复盘查询 API
│   │   │   └── user.rs               # 用户 API
│   │   ├── db/                       # 数据库层
│   │   │   ├── mod.rs
│   │   │   ├── user.rs
│   │   │   ├── progress.rs
│   │   │   └── replay.rs
│   │   └── middleware/               # 中间件
│   │       ├── mod.rs
│   │       ├── auth.rs
│   │       └── logging.rs
│   ├── tests/                        # 单元测试
│   │   ├── ai.rs
│   │   ├── ai/mod.rs
│   │   ├── ai/test_ai.rs
│   │   ├── game.rs
│   │   ├── game/mod.rs
│   │   ├── game/test_board.rs
│   │   ├── game/test_rules.rs
│   │   └── ws/mod.rs
│   └── benches/
│       └── ai_bench.rs               # AI 引擎基准测试
│
├── frontend/                         # Vue 3 前端
│   ├── index.html                    # 入口 HTML
│   ├── package.json
│   ├── vite.config.ts                # Vite 配置（含 proxy）
│   ├── tsconfig.json
│   └── src/
│       ├── main.ts                   # Vue 应用挂载
│       ├── App.vue                   # 根组件：对战模式 + 学习模式
│       ├── types/index.ts            # TypeScript 类型定义
│       ├── services/websocket.ts     # WebSocket 客户端（自动重连）
│       ├── stores/
│       │   ├── game.ts               # 游戏状态 Pinia store
│       │   └── learning.ts           # 学习模式 Pinia store
│       ├── components/
│       │   ├── board/
│       │   │   ├── GameBoard.vue     # Canvas 棋盘组件
│       │   │   └── ControlPanel.vue  # 控制面板组件
│       │   └── learning/
│       │       └── LearningPanel.vue # 学习面板组件
│       ├── composables/
│       │   └── useCanvasRenderer.ts  # Canvas 绘制逻辑
│       └── data/
│           └── learning.ts           # 学习章节数据 + 习题数据
│
├── .kiro/                            # 设计文档（Kiro 规范）
│   └── specs/
│       ├── wuziqi/
│       └── wuziqi-frontend-backend/
│
├── index.html                        # 旧版纯前端 JS 版本（存档）
├── package.json                      # 旧版测试脚本
└── wuziqi.test.js                    # 旧版 Vitest 测试
```

## 快速启动

### 后端

```bash
cd backend
cargo run
```

默认监听 `0.0.0.0:3000`，可通过环境变量覆盖：

| 变量 | 默认值 | 说明 |
|------|--------|------|
| `HOST` | `0.0.0.0` | 监听地址 |
| `PORT` | `3000` | 监听端口 |
| `ALLOWED_ORIGINS` | `*` | CORS 允许来源，多个来源用逗号分隔 |
| `REPLAY_STORE_PATH` | `data/replays.json` | 服务端权威复盘持久化文件 |
| `DATABASE_URL` | `postgres://localhost/wuziqi` | PostgreSQL 连接串（当前非必需） |
| `JWT_SECRET` | 开发默认值 | JWT 密钥，生产环境必须覆盖 |

可复制 `backend/.env.example` 作为本地配置参考。

### 前端

```bash
cd frontend
npm install
npm run dev
```

Vite 配置了 proxy，开发时 `/api` 和 `/ws` 请求自动转发到 `localhost:3000`。

如果前后端分开部署，可通过 `frontend/.env.example` 中的 `VITE_WS_URL` 指定 WebSocket 地址。

### 一键验证

```bash
npm run verify
```

该命令会依次运行：

1. 旧版核心逻辑测试：`vitest --run wuziqi.test.js`
2. 后端测试：`cargo test --offline`
3. 后端 Clippy：`cargo clippy --offline --all-targets -- -D warnings`
4. 前端 ESLint：`npm --prefix frontend run lint`
5. 前端类型检查：`npm --prefix frontend run typecheck`
6. 前端生产构建：`npm --prefix frontend run build`
7. 后端 release 构建：`cargo build --release --offline`

---

## WebSocket 消息协议

所有消息通过 JSON 序列化，通过 `type` 字段区分消息类型。

### 客户端 → 服务器 (ClientMessage)

| 类型 | 字段 | 说明 |
|------|------|------|
| `CreateRoom` | `ai_enabled`, `difficulty` | 创建房间，`difficulty`: 1=简单, 2=中等, 3=困难 |
| `JoinRoom` | `room_id` | 加入已有房间 |
| `PlaceStone` | `r`, `c` | 落子，行列 0-14 |
| `Undo` | — | 请求悔棋 |
| `Surrender` | — | 认输 |
| `RequestHint` | — | 请求 AI 提示 |
| `SetDifficulty` | `level` | 设置 AI 难度 |
| `Chat` | `text` | 发送聊天消息 |
| `GetProgress` | — | 获取学习进度 |
| `GetReplay` | `replay_id` | 获取复盘数据 |
| `Ping` | — | 心跳 |

### 服务器 → 客户端 (ServerMessage)

| 类型 | 说明 |
|------|------|
| `RoomJoined` | 成功加入房间，返回 `room_id`, `player_id`, `player_index`, `rules` |
| `GameStart` | 游戏开始，返回分配的 `stone` 和 `rules` |
| `MoveConfirmed` | 落子确认，含 `r`, `c`, `stone`, `move_no` |
| `MoveRejected` | 落子被拒（禁手触发） |
| `GameOver` | 游戏结束，含 `winner`, `reason`, `moves` |
| `UndoApplied` | 悔棋成功，返回 `snapshot` |
| `HintResult` | 提示结果，含 `r`, `c`, `reason` |
| `OpponentJoined` | 对手加入房间 |
| `ChatMessage` | 聊天消息 |
| `Error` | 错误消息，含 `code`, `message` |

---

## REST API

| 端点 | 方法 | 说明 |
|------|------|------|
| `/health` | GET | JSON 健康检查，返回版本、房间数、复盘数 |
| `/api/puzzles` | GET | 获取所有习题 |
| `/api/puzzles/<id>` | GET | 获取单个习题 |
| `/api/progress` | GET/POST | 学习进度查询/保存 |
| `/api/replays` | GET | 获取服务端复盘摘要列表 |
| `/api/replays/{id}` | GET | 获取指定服务端复盘 |
| `/api/replays/{id}` | DELETE | 删除指定服务端复盘 |
| `/api/user/register` | POST | 用户注册 |
| `/api/user/login` | POST | 用户登录 |

---

## AI 引擎

三层难度：

| 难度 | 说明 |
|------|------|
| **Easy** (1) | Minimax 深度 2，快速响应 |
| **Medium** (2) | Minimax 深度 3 + VCF 搜索深度 2 |
| **Hard** (3) | Minimax 深度 4 + VCF 搜索深度 4，带置换表 |

核心模块：
- **`candidates.rs`** — 基于棋型评分的候选点生成，只评估有潜力的位置
- **`minimax.rs`** — Alpha-Beta 剪枝搜索，带历史启发和杀手启发
- **`vcf.rs`** — VCF（连续冲四）搜索，用于发现必杀路径
- **`evaluate.rs`** — 棋盘评估：进攻分（己方棋型）+ 防守分（对方棋型）
- **`tt.rs`** — Zobrist Hash 置换表，缓存已评估局面
- **`pattern.rs`** — 棋型库：活四、冲四、活三、眠三、活二等评分标准

---

## 学习模式

内置 10 章教学内容 + 配套习题：

1. **基础规则** — 棋盘、胜负、禁手
2. **基本棋型** — 活四、冲四、活三、眠三
3. **进攻策略** — 连攻、做棋、VCF
4. **防守策略** — 挡四、挡三、防守时机
5. **组合战术** — 弃子、双线、全局意识
6. **开局布局** — 天元、星位、均衡展开
7. **中盘攻防** — 先手、转换、反击
8. **终盘计算** — 胜负读秒、连续威胁
9. **禁手专题** — 双三、双四、长连辨析
10. **实战复盘** — 从历史对局中回看关键点

每章包含若干习题（Puzzle），用户在缩小棋盘上完成特定局面。

---

## 设计规范

- **后端**: Rust + Tokio + Axum + WebSocket，无 unsafe
- **前端**: Vue 3 + TypeScript + Canvas 2D + Pinia
- **AI**: Minimax + Alpha-Beta + VCF + TT + 候选点剪枝
- **通信**: WebSocket JSON 二进制协议
- **存储**: PostgreSQL（可选，暂未强制依赖）
