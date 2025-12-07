//! 跑得快游戏逻辑

#![allow(dead_code)]

use super::card::Deck;
use super::play::{Hand, PlayType};
use rand::Rng;
use serde::Serialize;

/// 游戏状态（用于前端展示）
#[derive(Debug, Clone, Serialize)]
pub struct GameState {
    pub player_count: usize,
    pub hands: Vec<Hand>, // 实际开发中应该隐藏其他玩家的手牌，这里为了演示方便全发
    pub current_player: usize,
    pub last_play: Option<PlayType>,
    pub last_player: usize,
    pub pass_count: usize,
    pub bomb_count: u32,
    pub game_over: bool,
    pub result: Option<GameResult>,
    pub banker: usize,
}

/// 游戏结果
#[derive(Debug, Clone, Serialize)]
pub struct GameResult {
    /// 获胜玩家 (None 表示平局)
    pub winner: Option<usize>,
    /// 各玩家剩余手牌数
    pub remaining_cards: Vec<usize>,
    /// 本局出现的炸弹数
    pub bomb_count: u32,
    /// 各玩家实际输赢金额（考虑炸弹翻倍和沉默者惩罚）
    pub player_payoffs: Vec<i32>,
}

/// 玩家类型（策略）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Hash)]
pub enum PlayerType {
    /// 普通：平衡策略（基准）
    Standard,
    /// 激进：能管就管，不惜代价
    Aggressive,
    /// 贪婪：优先凑炸弹，不愿拆牌
    BombLover,
    /// 策略家：基于手牌手数最小化搜索
    Strategist,
}

/// 跑得快游戏
pub struct Game {
    /// 玩家数量
    player_count: usize,
    /// 各玩家手牌
    hands: Vec<Hand>,
    /// 牌堆
    deck: Deck,
    /// 当前庄家
    #[allow(dead_code)]
    banker: usize,
    /// 当前出牌者
    current_player: usize,
    /// 上一次出牌类型
    last_play: Option<PlayType>,
    /// 上一次出牌者
    last_player: usize,
    /// 连续 pass 计数
    pass_count: usize,
    /// 本局炸弹数
    bomb_count: u32,
    /// 各玩家类型
    player_types: Vec<PlayerType>,
    /// 保守玩家的保守概率
    conservative_prob: f64,
}

impl Game {
    /// 创建新游戏（所有玩家为普通玩家）
    pub fn new<R: Rng>(rng: &mut R, player_count: usize, banker: usize) -> Self {
        let player_types = vec![PlayerType::Standard; player_count];
        Self::new_with_types(rng, player_count, banker, player_types, 0.0)
    }

    /// 创建指定策略的游戏（指定玩家使用特定策略）
    pub fn new_with_strategy<R: Rng>(
        rng: &mut R,
        player_count: usize,
        banker: usize,
        target_player: usize,
        strategy: PlayerType,
    ) -> Self {
        let mut player_types = vec![PlayerType::Standard; player_count];
        player_types[target_player] = strategy;
        Self::new_with_types(rng, player_count, banker, player_types, 0.0)
    }

    /// 创建指定玩家类型的游戏
    pub fn new_with_types<R: Rng>(
        rng: &mut R,
        player_count: usize,
        banker: usize,
        player_types: Vec<PlayerType>,
        conservative_prob: f64,
    ) -> Self {
        assert!((3..=8).contains(&player_count), "玩家数量必须在 3-8 之间");
        assert!(banker < player_count, "庄家编号无效");
        assert_eq!(player_types.len(), player_count, "玩家类型数量不匹配");

        let mut deck = Deck::new();
        deck.shuffle(rng);

        // 发牌：庄家 6 张，其他人 5 张
        let mut hands = Vec::with_capacity(player_count);
        for i in 0..player_count {
            let card_count = if i == banker { 6 } else { 5 };
            let cards = deck.draw_many(card_count);
            hands.push(Hand::new(cards));
        }

        Game {
            player_count,
            hands,
            deck,
            banker,
            current_player: banker, // 庄家先出
            last_play: None,
            last_player: banker,
            pass_count: 0,
            bomb_count: 0,
            player_types,
            conservative_prob,
        }
    }

    /// 运行一局游戏
    pub fn run<R: Rng>(&mut self, _rng: &mut R) -> GameResult {
        loop {
            // 检查当前玩家是否已出完
            if self.hands[self.current_player].is_empty() {
                self.current_player = self.next_player(self.current_player);
                continue;
            }

            // 检查是否轮回一圈没人要
            if self.pass_count >= self.player_count - 1 && self.current_player == self.last_player {
                // 抓一张牌，自由出牌
                if let Some(card) = self.deck.draw() {
                    self.hands[self.current_player].add(card);
                }
                self.last_play = None;
                self.pass_count = 0;

                // 检查牌堆是否空
                if self.deck.is_empty() && self.all_players_have_cards() {
                    return self.make_result(None);
                }
            }

            // 根据玩家类型选择出牌策略
            let is_banker = self.current_player == self.banker;
            let play = match self.player_types[self.current_player] {
                PlayerType::Standard => {
                    if is_banker {
                        self.hands[self.current_player].find_play_banker(self.last_play.as_ref())
                    } else {
                        self.hands[self.current_player].find_play(self.last_play.as_ref())
                    }
                }
                PlayerType::Aggressive => {
                    self.hands[self.current_player].find_play_aggressive(self.last_play.as_ref())
                }
                PlayerType::BombLover => {
                    self.hands[self.current_player].find_play_bomb_lover(self.last_play.as_ref())
                }
                PlayerType::Strategist => {
                    self.hands[self.current_player].find_play_strategist(
                        self.last_play.as_ref(),
                        is_banker,
                        self.hands.iter().map(|h| h.len()).collect(), // 需要传入各家剩余手牌数
                    )
                }
            };

            if let Some((play_type, cards)) = play {
                // 记录炸弹
                if matches!(play_type, PlayType::Bomb(_, _)) {
                    self.bomb_count += 1;
                }

                // 出牌
                self.hands[self.current_player].play(&cards);
                self.last_play = Some(play_type);
                self.last_player = self.current_player;
                self.pass_count = 0;

                // 检查是否出完
                if self.hands[self.current_player].is_empty() {
                    return self.make_result(Some(self.current_player));
                }
            } else {
                // 要不起
                self.pass_count += 1;
            }

            // 下一个玩家
            self.current_player = self.next_player(self.current_player);

            // 防止无限循环（牌堆空且没人能出）
            if self.deck.is_empty() && self.pass_count >= self.player_count {
                return self.make_result(None);
            }
        }
    }

    /// 下一个玩家
    fn next_player(&self, current: usize) -> usize {
        (current + 1) % self.player_count
    }

    /// 检查是否所有玩家都还有牌
    fn all_players_have_cards(&self) -> bool {
        self.hands.iter().all(|h| !h.is_empty())
    }

    /// 生成游戏结果（包含炸弹翻倍和沉默者惩罚）
    fn make_result(&self, winner: Option<usize>) -> GameResult {
        let remaining_cards: Vec<usize> = self.hands.iter().map(|h| h.len()).collect();

        // 计算各玩家输赢
        let mut player_payoffs = vec![0i32; self.player_count];

        if let Some(winner_idx) = winner {
            // 炸弹翻倍：2^bomb_count
            let bomb_multiplier = 1i32 << self.bomb_count; // 2^bomb_count

            let mut winner_income = 0i32;

            for (i, &cards) in remaining_cards.iter().enumerate() {
                if i == winner_idx {
                    continue;
                }

                // 基础金额 = 手牌数 × 炸弹倍数
                let mut loss = (cards as i32) * bomb_multiplier;

                // 沉默者惩罚：手牌为5张的玩家额外翻倍
                if cards == 5 {
                    loss *= 2;
                }

                player_payoffs[i] = -loss;
                winner_income += loss;
            }

            player_payoffs[winner_idx] = winner_income;
        }
        // 平局时所有人输赢都是0

        GameResult {
            winner,
            remaining_cards,
            bomb_count: self.bomb_count,
            player_payoffs,
        }
    }

    /// 获取当前游戏状态
    pub fn get_state(&self) -> GameState {
        let game_over = self.hands.iter().any(|h| h.is_empty())
            || (self.deck.is_empty()
                && self.all_players_have_cards()
                && self.pass_count >= self.player_count);

        let result = if game_over {
            if let Some(winner) = self.hands.iter().position(|h| h.is_empty()) {
                Some(self.make_result(Some(winner)))
            } else {
                Some(self.make_result(None))
            }
        } else {
            None
        };

        GameState {
            player_count: self.player_count,
            hands: self.hands.clone(),
            current_player: self.current_player,
            last_play: self.last_play.clone(),
            last_player: self.last_player,
            pass_count: self.pass_count,
            bomb_count: self.bomb_count,
            game_over,
            result,
            banker: self.banker,
        }
    }

    /// 玩家出牌 (Human)
    pub fn play_turn_human(
        &mut self,
        player_idx: usize,
        card_indices: Vec<usize>,
    ) -> Result<GameState, String> {
        if self.hands.iter().any(|h| h.is_empty()) {
            return Ok(self.get_state()); // Game over
        }
        if self.current_player != player_idx {
            return Err("Not your turn".to_string());
        }

        // Handle Pass
        if card_indices.is_empty() {
            if self.last_play.is_none() {
                return Err("Cannot pass on free play".to_string());
            }
            // Pass
            self.pass_count += 1;
            self.end_turn();
            return Ok(self.get_state());
        }

        let hand = &self.hands[player_idx];
        // Validate indices
        if card_indices.iter().any(|&i| i >= hand.cards.len()) {
            return Err("Invalid card index".to_string());
        }

        // Get cards
        let played_cards: Vec<_> = card_indices.iter().map(|&i| hand.cards[i]).collect();

        // Identify PlayType
        let play_type = match PlayType::from_cards(&played_cards) {
            Some(pt) => pt,
            None => return Err("Invalid card combination".to_string()),
        };

        // Check rule
        if let Some(prev) = &self.last_play {
            if !play_type.can_beat(prev) {
                return Err("Cannot beat previous play".to_string());
            }
        }

        // Execute play
        if matches!(play_type, PlayType::Bomb(_, _)) {
            self.bomb_count += 1;
        }

        self.hands[self.current_player].play(&played_cards);
        self.last_play = Some(play_type);
        self.last_player = self.current_player;
        self.pass_count = 0;

        self.end_turn();
        Ok(self.get_state())
    }

    /// 机器人出牌
    pub fn play_turn_bot<R: Rng>(&mut self, _rng: &mut R) -> GameState {
        if self.hands.iter().any(|h| h.is_empty()) {
            return self.get_state();
        }

        // Logic copied from run()
        let is_banker = self.current_player == self.banker;
        let play = match self.player_types[self.current_player] {
            PlayerType::Standard => {
                if is_banker {
                    self.hands[self.current_player].find_play_banker(self.last_play.as_ref())
                } else {
                    self.hands[self.current_player].find_play(self.last_play.as_ref())
                }
            }
            PlayerType::Aggressive => {
                self.hands[self.current_player].find_play_aggressive(self.last_play.as_ref())
            }
            PlayerType::BombLover => {
                self.hands[self.current_player].find_play_bomb_lover(self.last_play.as_ref())
            }
            PlayerType::Strategist => self.hands[self.current_player].find_play_strategist(
                self.last_play.as_ref(),
                is_banker,
                self.hands.iter().map(|h| h.len()).collect(),
            ),
        };

        if let Some((play_type, cards)) = play {
            if matches!(play_type, PlayType::Bomb(_, _)) {
                self.bomb_count += 1;
            }
            self.hands[self.current_player].play(&cards);
            self.last_play = Some(play_type);
            self.last_player = self.current_player;
            self.pass_count = 0;
        } else {
            self.pass_count += 1;
        }

        self.end_turn();
        self.get_state()
    }

    /// 回合结束处理
    fn end_turn(&mut self) {
        if self.hands[self.current_player].is_empty() {
            return; // Game Over
        }

        self.current_player = self.next_player(self.current_player);

        // 防止无限循环（牌堆空且没人能出）
        if self.deck.is_empty() && self.pass_count >= self.player_count {
            // Force game over?
            // In get_state we check this condition.
            return;
        }

        // 检查是否轮回一圈没人要
        if self.pass_count >= self.player_count - 1 && self.current_player == self.last_player {
            // 抓一张牌，自由出牌
            if let Some(card) = self.deck.draw() {
                self.hands[self.current_player].add(card);
            }
            self.last_play = None;
            self.pass_count = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_game_creation() {
        let mut rng = rand::rng();
        let game = Game::new(&mut rng, 4, 0);
        assert_eq!(game.hands[0].len(), 6); // 庄家 6 张
        assert_eq!(game.hands[1].len(), 5);
        assert_eq!(game.hands[2].len(), 5);
        assert_eq!(game.hands[3].len(), 5);
    }
}
