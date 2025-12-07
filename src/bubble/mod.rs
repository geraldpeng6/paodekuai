//! Bubble 卡牌游戏模块
//!
//! 包含:
//! - card: 牌组
//! - hand: 手牌结果
//! - game: 游戏规则
//! - simulation: 蒙特卡洛模拟
//! - session: 游戏会话（支持前端交互）
//! - web: Web API 服务
//! - cli: 命令行模拟

pub mod card;
pub mod cli;
pub mod game;
pub mod hand;
pub mod session;
pub mod simulation;
pub mod web;

// Re-exports for convenience
pub use game::{BankerPriorityRule, EqualRule, GameRule};
pub use hand::HandResult;
pub use simulation::{
    BankrollSimulator, FourPlayerSimulator, FourPlayerStats, ReshuffleStrategy, SingleDealSimulator,
};
