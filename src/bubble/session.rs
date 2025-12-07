//! 游戏会话模块 - 支持前端交互

#![allow(dead_code)]
#![allow(clippy::needless_range_loop)]

use super::card::{card_display, Deck};
use super::game::{BankerPriorityRule, EqualRule, RoundResult, RuleType};
use super::hand::HandResult;
use super::simulation::DEAL_OFFSETS;
use rand::Rng;
use serde::{Deserialize, Serialize};

/// 玩家信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Player {
    pub name: String,
    pub balance: i64,
    pub is_banker: bool,
    pub is_human: bool,
}

/// 一局的详细信息
#[derive(Debug, Clone, Serialize)]
pub struct RoundDetail {
    /// 各玩家的牌 [(card1, card2), ...]
    pub cards: Vec<(String, String)>,
    /// 各玩家的手牌结果
    pub results: Vec<HandResult>,
    /// 各闲家的输赢金额
    pub payouts: Vec<i64>,
    /// 庄家的输赢金额
    pub banker_payout: i64,
}

/// 游戏状态
#[derive(Debug, Clone, Serialize)]
pub struct GameState {
    pub round: u32,
    pub shoe_round: u32, // 当前靴第几局 (1-5)
    pub players: Vec<Player>,
    pub banker_index: usize,
    pub rule_type: RuleType,
    pub last_round: Option<RoundDetail>,
    pub game_over: bool,
    pub message: String,
}

/// 下注信息
#[derive(Debug, Clone, Deserialize)]
pub struct BetInfo {
    pub player_index: usize,
    pub amount: i64,
}

/// 游戏会话
pub struct GameSession {
    deck: Deck,
    players: Vec<Player>,
    banker_index: usize,
    rule_type: RuleType,
    round: u32,
    shoe_round: u32,
    bets: Vec<i64>,
    last_round: Option<RoundDetail>,
    game_over: bool,
}

impl GameSession {
    /// 创建新游戏
    pub fn new(player_names: Vec<String>, banker_index: usize, rule_type: RuleType) -> Self {
        let players: Vec<Player> = player_names
            .into_iter()
            .enumerate()
            .map(|(i, name)| Player {
                name,
                balance: 0,
                is_banker: i == banker_index,
                is_human: i == 0, // 第一个玩家是人类
            })
            .collect();

        let mut deck = Deck::new();
        let mut rng = rand::rng();
        deck.shuffle(&mut rng);

        Self {
            deck,
            players,
            banker_index,
            rule_type,
            round: 0,
            shoe_round: 0,
            bets: vec![0; 3], // 3个闲家的下注
            last_round: None,
            game_over: false,
        }
    }

    /// 获取当前状态
    pub fn get_state(&self) -> GameState {
        GameState {
            round: self.round,
            shoe_round: self.shoe_round,
            players: self.players.clone(),
            banker_index: self.banker_index,
            rule_type: self.rule_type,
            last_round: self.last_round.clone(),
            game_over: self.game_over,
            message: self.get_message(),
        }
    }

    fn get_message(&self) -> String {
        if self.game_over {
            "游戏结束".to_string()
        } else if self.round == 0 {
            "游戏开始，请下注".to_string()
        } else {
            format!("第 {} 局，请下注", self.round + 1)
        }
    }

    /// 设置下注
    pub fn place_bet(&mut self, player_index: usize, amount: i64) -> Result<(), String> {
        if player_index == self.banker_index {
            return Err("庄家不能下注".to_string());
        }
        if !(5..=100).contains(&amount) {
            return Err("下注金额必须在 5-100 之间".to_string());
        }

        // 转换为闲家索引
        let idle_index = if player_index < self.banker_index {
            player_index
        } else {
            player_index - 1
        };

        if idle_index < self.bets.len() {
            self.bets[idle_index] = amount;
            Ok(())
        } else {
            Err("无效的玩家索引".to_string())
        }
    }

    /// AI自动下注
    pub fn auto_bet(&mut self) {
        let mut rng = rand::rng();
        for i in 0..self.players.len() {
            if i != self.banker_index && !self.players[i].is_human {
                let idle_index = if i < self.banker_index { i } else { i - 1 };
                if idle_index < self.bets.len() {
                    // 随机下注 5-30
                    let bet = [5, 10, 15, 20, 30][rng.random_range(0..5)];
                    self.bets[idle_index] = bet;
                }
            }
        }
    }

    /// 发牌并结算
    pub fn deal(&mut self) -> Result<RoundDetail, String> {
        // 检查是否需要重新洗牌
        if !self.deck.can_deal_round() {
            let mut rng = rand::rng();
            self.deck.shuffle(&mut rng);
            self.shoe_round = 0;
        }

        self.round += 1;
        self.shoe_round += 1;

        // 发牌
        let cards = self.deck.cards();
        let pos = (self.shoe_round as usize - 1) * 8;

        let mut all_cards: Vec<(String, String)> = Vec::new();
        let mut results: Vec<HandResult> = Vec::new();

        for player_idx in 0..4 {
            let offsets = &DEAL_OFFSETS[player_idx];
            let c1 = cards[pos + offsets[0]];
            let c2 = cards[pos + offsets[1]];
            all_cards.push((card_display(c1).to_string(), card_display(c2).to_string()));
            results.push(HandResult::from_cards(c1, c2));
        }

        // 计算输赢
        let hands: [HandResult; 4] = [results[0], results[1], results[2], results[3]];
        let round_result = match self.rule_type {
            RuleType::Equal => RoundResult::new(hands, &EqualRule),
            RuleType::BankerPriority => RoundResult::new(hands, &BankerPriorityRule),
        };

        // 结算金额
        let mut payouts: Vec<i64> = Vec::new();
        let mut banker_payout: i64 = 0;

        for (i, &payout_mult) in round_result.payouts.iter().enumerate() {
            let amount = payout_mult as i64 * self.bets[i];
            payouts.push(amount);
            banker_payout -= amount;
        }

        // 更新余额
        let mut idle_idx = 0;
        for i in 0..self.players.len() {
            if i == self.banker_index {
                self.players[i].balance += banker_payout;
            } else {
                if idle_idx < payouts.len() {
                    self.players[i].balance += payouts[idle_idx];
                }
                idle_idx += 1;
            }
        }

        let detail = RoundDetail {
            cards: all_cards,
            results,
            payouts,
            banker_payout,
        };

        self.last_round = Some(detail.clone());

        // 重置下注
        self.bets = vec![0; 3];

        Ok(detail)
    }

    /// 结束游戏
    pub fn end_game(&mut self) {
        self.game_over = true;
    }

    /// 重新开始
    pub fn restart(&mut self) {
        let mut rng = rand::rng();
        self.deck.shuffle(&mut rng);
        for player in &mut self.players {
            player.balance = 0;
        }
        self.round = 0;
        self.shoe_round = 0;
        self.bets = vec![0; 3];
        self.last_round = None;
        self.game_over = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_session() {
        let names = vec![
            "玩家".to_string(),
            "AI-A".to_string(),
            "AI-B".to_string(),
            "AI-C".to_string(),
        ];
        let session = GameSession::new(names, 3, RuleType::BankerPriority);
        assert_eq!(session.players.len(), 4);
        assert!(session.players[3].is_banker);
    }

    #[test]
    fn test_place_bet() {
        let names = vec![
            "玩家".to_string(),
            "AI-A".to_string(),
            "AI-B".to_string(),
            "AI-C".to_string(),
        ];
        let mut session = GameSession::new(names, 3, RuleType::BankerPriority);
        assert!(session.place_bet(0, 10).is_ok());
        assert!(session.place_bet(3, 10).is_err()); // 庄家不能下注
    }
}
