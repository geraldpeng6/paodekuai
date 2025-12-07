# 跑得快游戏 (Pao De Kuai)

基于 Rust + Axum 的跑得快卡牌游戏，支持单人对战机器人和多人联机。

## 功能特性

- **单人模式**：与 AI 机器人对战
- **多人联机**：WebSocket 实时同步的房间系统
- **多种策略**：标准型、激进型、贪婪型、策略型
- **丰富动画**：出牌动画、炸弹特效、胜利动画
- **快捷键**：空格出牌、P不出、H提示、C清除

## 快速开始

```bash
# 启动 Web 服务器
make web
# 或
cargo run --release -- web

# 访问 http://localhost:3000
# 访问码: 666paodekuai
```

## 开发命令

```bash
make build     # 编译
make lint      # Clippy 检查
make fmt       # 代码格式化
make test      # 运行测试
make fix       # 自动修复 lint + 格式化
make ci        # 完整 CI 检查
```

## 项目结构

```text
src/
├── main.rs           # 入口
├── web_server.rs     # Web API
├── room.rs           # 多人房间系统
├── paodekuai/        # 跑得快核心逻辑
│   ├── card.rs       # 牌组定义
│   ├── game.rs       # 游戏状态
│   ├── play.rs       # 出牌策略
│   └── simulation.rs # 模拟器
└── bubble/           # Bubble 游戏模块

static/
├── index.html        # 前端页面
├── style.css         # 样式
└── app.js            # 前端逻辑
```

## 代码规范

- **Rust**: 使用 `cargo fmt` + `cargo clippy`
- **行宽**: 100 字符
- **注释**: 使用中文注释，说明"为什么"而非"是什么"

## 快捷键

| 按键 | 功能 |
|------|------|
| 空格/Enter | 出牌 |
| P/ESC | 不出 |
| H | 提示 |
| C | 清除选择 |
