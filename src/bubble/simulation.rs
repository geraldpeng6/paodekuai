//! 蒙特卡洛模拟模块

#![allow(dead_code)]
#![allow(clippy::needless_range_loop)]

use super::card::Deck;
use super::game::{GameRule, RoundResult};
use super::hand::HandResult;
use rand::Rng;
use std::collections::HashMap;

/// 单人发牌模拟结果统计
#[derive(Debug, Default, Clone)]
pub struct SingleHandStats {
    pub counts: HashMap<HandResult, u64>,
    pub total: u64,
}

impl SingleHandStats {
    pub fn record(&mut self, result: HandResult) {
        *self.counts.entry(result).or_insert(0) += 1;
        self.total += 1;
    }

    pub fn probabilities(&self) -> HashMap<HandResult, f64> {
        self.counts
            .iter()
            .map(|(&k, &v)| (k, v as f64 / self.total as f64))
            .collect()
    }
}

/// 四人游戏统计
#[derive(Debug, Default, Clone)]
pub struct FourPlayerStats {
    pub player_hands: [SingleHandStats; 4],
    pub outcomes: [(u64, u64, u64); 3],
    pub total_payouts: [i64; 3],
    pub rounds: u64,
}

impl FourPlayerStats {
    pub fn record(&mut self, result: &RoundResult) {
        for (i, &hand) in result.hands.iter().enumerate() {
            self.player_hands[i].record(hand);
        }

        for (i, &payout) in result.payouts.iter().enumerate() {
            self.total_payouts[i] += payout as i64;
            match payout.cmp(&0) {
                std::cmp::Ordering::Greater => self.outcomes[i].0 += 1,
                std::cmp::Ordering::Less => self.outcomes[i].1 += 1,
                std::cmp::Ordering::Equal => self.outcomes[i].2 += 1,
            }
        }

        self.rounds += 1;
    }

    pub fn player_win_rate(&self, player: usize) -> f64 {
        self.outcomes[player].0 as f64 / self.rounds as f64
    }

    pub fn player_lose_rate(&self, player: usize) -> f64 {
        self.outcomes[player].1 as f64 / self.rounds as f64
    }

    pub fn player_tie_rate(&self, player: usize) -> f64 {
        self.outcomes[player].2 as f64 / self.rounds as f64
    }

    pub fn player_expected_payout(&self, player: usize) -> f64 {
        self.total_payouts[player] as f64 / self.rounds as f64
    }

    pub fn banker_expected_payout(&self) -> f64 {
        -self.total_payouts.iter().sum::<i64>() as f64 / self.rounds as f64
    }
}

/// 单人发牌模拟器
pub struct SingleDealSimulator;

impl SingleDealSimulator {
    pub fn run<R: Rng>(rng: &mut R, iterations: u64) -> SingleHandStats {
        let mut stats = SingleHandStats::default();
        let mut deck = Deck::new();

        for _ in 0..iterations {
            deck.shuffle(rng);
            let cards = deck.cards();
            let result = HandResult::from_cards(cards[0], cards[1]);
            stats.record(result);
        }

        stats
    }

    pub fn theoretical_probabilities() -> HashMap<HandResult, f64> {
        let deck = Deck::new();
        let cards = deck.cards();
        let total = cards.len() * (cards.len() - 1);

        let mut counts: HashMap<HandResult, u64> = HashMap::new();

        for (i, &c1) in cards.iter().enumerate() {
            for (j, &c2) in cards.iter().enumerate() {
                if i != j {
                    let result = HandResult::from_cards(c1, c2);
                    *counts.entry(result).or_insert(0) += 1;
                }
            }
        }

        counts
            .into_iter()
            .map(|(k, v)| (k, v as f64 / total as f64))
            .collect()
    }
}

/// 四人游戏模拟器
pub struct FourPlayerSimulator;

/// 发牌位置偏移：A[0,4], B[1,5], C[2,6], D[3,7]
pub const DEAL_OFFSETS: [[usize; 2]; 4] = [[0, 4], [1, 5], [2, 6], [3, 7]];

impl FourPlayerSimulator {
    pub fn run<R: Rng, G: GameRule>(rng: &mut R, rule: &G, iterations: u64) -> FourPlayerStats {
        let mut stats = FourPlayerStats::default();
        let mut deck = Deck::new();
        let mut rounds_played = 0u64;

        while rounds_played < iterations {
            deck.shuffle(rng);
            let cards = deck.cards();
            let mut pos = 0usize;

            while pos + 8 <= 40 && rounds_played < iterations {
                let hands: [HandResult; 4] = std::array::from_fn(|player| {
                    let offsets = &DEAL_OFFSETS[player];
                    HandResult::from_cards(cards[pos + offsets[0]], cards[pos + offsets[1]])
                });

                let result = RoundResult::new(hands, rule);
                stats.record(&result);
                rounds_played += 1;
                pos += 8;
            }
        }

        stats
    }
}

/// 本金模拟统计（单次游戏会话）
#[derive(Debug, Default, Clone)]
pub struct SessionResult {
    pub rounds: u64,
    pub banker_profit: i64,
    pub player_profits: [i64; 3],
    pub total_bets: i64,
    pub is_bankrupt: bool,
    pub is_voluntary_settle: bool,
}

/// 本金模拟统计（多次会话汇总）
#[derive(Debug, Default, Clone)]
pub struct BankrollStats {
    pub sessions: u64,
    pub total_rounds: u64,
    pub banker_total_profit: i64,
    pub player_total_profits: [i64; 3],
    pub total_bets: i64,
    pub bankrupt_count: u64,
    pub voluntary_settle_count: u64,
    pub avg_rounds_per_session: f64,
    pub banker_win_sessions: u64,
}

impl BankrollStats {
    pub fn record_session(&mut self, result: &SessionResult) {
        self.sessions += 1;
        self.total_rounds += result.rounds;
        self.banker_total_profit += result.banker_profit;
        for i in 0..3 {
            self.player_total_profits[i] += result.player_profits[i];
        }
        self.total_bets += result.total_bets;
        if result.is_bankrupt {
            self.bankrupt_count += 1;
        }
        if result.is_voluntary_settle {
            self.voluntary_settle_count += 1;
        }
        if result.banker_profit > 0 {
            self.banker_win_sessions += 1;
        }
    }

    pub fn finalize(&mut self) {
        if self.sessions > 0 {
            self.avg_rounds_per_session = self.total_rounds as f64 / self.sessions as f64;
        }
    }

    pub fn banker_avg_profit(&self) -> f64 {
        self.banker_total_profit as f64 / self.sessions as f64
    }

    pub fn banker_roi(&self) -> f64 {
        if self.total_bets == 0 {
            0.0
        } else {
            self.banker_total_profit as f64 / self.total_bets as f64
        }
    }

    pub fn player_avg_profit(&self, player: usize) -> f64 {
        self.player_total_profits[player] as f64 / self.sessions as f64
    }

    pub fn banker_win_rate(&self) -> f64 {
        self.banker_win_sessions as f64 / self.sessions as f64
    }

    pub fn bankrupt_rate(&self) -> f64 {
        self.bankrupt_count as f64 / self.sessions as f64
    }

    /// 5倍结算率（达到5倍本金主动结算的比例）
    pub fn voluntary_settle_rate(&self) -> f64 {
        self.voluntary_settle_count as f64 / self.sessions as f64
    }
}

/// 洗牌策略
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ReshuffleStrategy {
    #[default]
    None,
    OnLoss,
    OnSevereLoss(i64),
    OnWin,
}

/// 本金模拟器
pub struct BankrollSimulator;

impl BankrollSimulator {
    /// 各闲家的下注比例配置 (基础比例, 标准差)
    /// A家: 保守型，平均下注本金的 2%，标准差 0.5%
    /// B家: 普通型，平均下注本金的 3%，标准差 1%
    /// C家: 激进型，平均下注本金的 5%，标准差 1.5%
    const BET_RATIOS: [(f64, f64); 3] = [
        (0.02, 0.005), // A家: 2% ± 0.5%
        (0.03, 0.010), // B家: 3% ± 1%
        (0.05, 0.015), // C家: 5% ± 1.5%
    ];

    /// 根据本金计算下注金额（使用正态分布）
    fn random_bet<R: Rng>(rng: &mut R, player: usize, bankroll: i64) -> i64 {
        let (base_ratio, std_dev) = Self::BET_RATIOS[player.min(2)];

        // Box-Muller 变换生成正态分布随机数
        let u1: f64 = rng.random();
        let u2: f64 = rng.random();
        let z = (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos();

        // 计算实际比例（限制在 0.5% ~ 10% 之间）
        let ratio = (base_ratio + z * std_dev).clamp(0.005, 0.10);

        // 计算下注金额（最小1元，最大为本金的10%）
        let bet = (bankroll as f64 * ratio).round() as i64;
        bet.clamp(1, bankroll / 10)
    }

    /// 判断是否主动结算：本金达到5倍时直接结束
    fn should_voluntary_settle(balance: i64, initial: i64) -> bool {
        balance >= initial * 5
    }

    fn settle_round(banker_balance: i64, bets: &[i64; 3], payouts: &[i32; 3]) -> (i64, [i64; 3]) {
        let mut banker_change = 0i64;
        let mut player_changes = [0i64; 3];

        for i in 0..3 {
            if payouts[i] < 0 {
                let loss = (-payouts[i] as i64) * bets[i];
                player_changes[i] = -loss;
                banker_change += loss;
            }
        }

        let available = banker_balance + banker_change;

        let mut winners: Vec<(usize, i64, i64)> = (0..3)
            .filter(|&i| payouts[i] > 0)
            .map(|i| (i, bets[i], payouts[i] as i64 * bets[i]))
            .collect();
        winners.sort_by(|a, b| b.1.cmp(&a.1));

        let mut remaining = available;
        for (idx, _bet, win_amount) in winners {
            let actual_payout = win_amount.min(remaining.max(0));
            player_changes[idx] = actual_payout;
            banker_change -= actual_payout;
            remaining -= actual_payout;
        }

        (banker_change, player_changes)
    }

    pub fn run_session<R: Rng, G: GameRule>(
        rng: &mut R,
        rule: &G,
        initial_bankroll: i64,
        reshuffle_strategy: ReshuffleStrategy,
    ) -> SessionResult {
        let mut result = SessionResult::default();
        let mut deck = Deck::new();
        let mut banker_balance = initial_bankroll;

        loop {
            // 检查是否达到5倍本金，直接结束
            if Self::should_voluntary_settle(banker_balance, initial_bankroll) {
                result.is_voluntary_settle = true;
                break;
            }

            deck.shuffle(rng);
            let cards = deck.cards();
            let mut pos = 0usize;

            while pos + 8 <= 40 {
                // 破产检查
                if banker_balance <= 0 {
                    result.is_bankrupt = true;
                    break;
                }

                // 5倍本金检查（每局后也检查）
                if Self::should_voluntary_settle(banker_balance, initial_bankroll) {
                    result.is_voluntary_settle = true;
                    break;
                }

                // 根据本金计算下注金额
                let bets: [i64; 3] =
                    std::array::from_fn(|i| Self::random_bet(rng, i, initial_bankroll));
                result.total_bets += bets.iter().sum::<i64>();

                let hands: [HandResult; 4] = std::array::from_fn(|player| {
                    let offsets = &DEAL_OFFSETS[player];
                    HandResult::from_cards(cards[pos + offsets[0]], cards[pos + offsets[1]])
                });

                let round_result = RoundResult::new(hands, rule);
                pos += 8;
                result.rounds += 1;

                let (banker_change, player_changes) =
                    Self::settle_round(banker_balance, &bets, &round_result.payouts);

                banker_balance += banker_change;
                result.banker_profit += banker_change;
                for i in 0..3 {
                    result.player_profits[i] += player_changes[i];
                }

                let should_reshuffle = match reshuffle_strategy {
                    ReshuffleStrategy::None => false,
                    ReshuffleStrategy::OnLoss => banker_change < 0,
                    ReshuffleStrategy::OnSevereLoss(threshold) => banker_change < threshold,
                    ReshuffleStrategy::OnWin => banker_change > 0,
                };

                if should_reshuffle {
                    break;
                }
            }

            if result.is_bankrupt || result.is_voluntary_settle {
                break;
            }
        }

        result
    }

    pub fn run_parallel<G: GameRule + Sync>(
        rule: &G,
        initial_bankroll: i64,
        sessions: u64,
        reshuffle_strategy: ReshuffleStrategy,
    ) -> BankrollStats {
        use rayon::prelude::*;

        let results: Vec<SessionResult> = (0..sessions)
            .into_par_iter()
            .map_init(rand::rng, |rng, _| {
                Self::run_session(rng, rule, initial_bankroll, reshuffle_strategy)
            })
            .collect();

        let mut stats = BankrollStats::default();
        for session in &results {
            stats.record_session(session);
        }
        stats.finalize();
        stats
    }

    /// 固定比例下注的会话模拟
    /// bet_ratio: 下注金额 = 初始本金 × bet_ratio
    pub fn run_session_fixed_bet<R: Rng, G: GameRule>(
        rng: &mut R,
        rule: &G,
        initial_bankroll: i64,
        bet_ratio: f64,
    ) -> SessionResult {
        let mut result = SessionResult::default();
        let mut deck = Deck::new();
        let mut banker_balance = initial_bankroll;

        // 固定下注金额（基于初始本金，不随输赢变化）
        let fixed_bet = ((initial_bankroll as f64 * bet_ratio).round() as i64).max(1);

        loop {
            // 检查是否达到5倍本金，直接结束
            if Self::should_voluntary_settle(banker_balance, initial_bankroll) {
                result.is_voluntary_settle = true;
                break;
            }

            deck.shuffle(rng);
            let cards = deck.cards();
            let mut pos = 0usize;

            while pos + 8 <= 40 {
                // 破产检查
                if banker_balance <= 0 {
                    result.is_bankrupt = true;
                    break;
                }

                // 5倍本金检查
                if Self::should_voluntary_settle(banker_balance, initial_bankroll) {
                    result.is_voluntary_settle = true;
                    break;
                }

                // 三个玩家都用相同的固定下注
                let bets: [i64; 3] = [fixed_bet; 3];
                result.total_bets += bets.iter().sum::<i64>();

                let hands: [HandResult; 4] = std::array::from_fn(|player| {
                    let offsets = &DEAL_OFFSETS[player];
                    HandResult::from_cards(cards[pos + offsets[0]], cards[pos + offsets[1]])
                });

                let round_result = RoundResult::new(hands, rule);
                pos += 8;
                result.rounds += 1;

                let (banker_change, player_changes) =
                    Self::settle_round(banker_balance, &bets, &round_result.payouts);

                banker_balance += banker_change;
                result.banker_profit += banker_change;
                for i in 0..3 {
                    result.player_profits[i] += player_changes[i];
                }
            }

            if result.is_bankrupt || result.is_voluntary_settle {
                break;
            }
        }

        result
    }

    /// 固定比例下注的并行模拟
    pub fn run_parallel_fixed_bet<G: GameRule + Sync>(
        rule: &G,
        initial_bankroll: i64,
        sessions: u64,
        bet_ratio: f64,
    ) -> BankrollStats {
        use rayon::prelude::*;

        let results: Vec<SessionResult> = (0..sessions)
            .into_par_iter()
            .map_init(rand::rng, |rng, _| {
                Self::run_session_fixed_bet(rng, rule, initial_bankroll, bet_ratio)
            })
            .collect();

        let mut stats = BankrollStats::default();
        for session in &results {
            stats.record_session(session);
        }
        stats.finalize();
        stats
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bubble::game::EqualRule;

    #[test]
    fn test_single_deal_simulation() {
        let mut rng = rand::rng();
        let stats = SingleDealSimulator::run(&mut rng, 10000);
        assert_eq!(stats.total, 10000);
        assert!(stats.counts.len() <= 11);
    }

    #[test]
    fn test_four_player_simulation() {
        let mut rng = rand::rng();
        let rule = EqualRule;
        let stats = FourPlayerSimulator::run(&mut rng, &rule, 10000);
        assert_eq!(stats.rounds, 10000);
    }
}
