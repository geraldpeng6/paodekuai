//! 跑得快模拟统计

use super::game::{Game, GameResult, PlayerType};
use rand::Rng;
use rayon::prelude::*;

/// 策略组合
#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct StrategyCombo {
    pub strategies: Vec<PlayerType>,
}

impl StrategyCombo {
    pub fn new(strategies: Vec<PlayerType>) -> Self {
        Self { strategies }
    }

    pub fn name(&self) -> String {
        self.strategies
            .iter()
            .map(|s| match s {
                PlayerType::Standard => "S",
                PlayerType::Aggressive => "A",
                PlayerType::BombLover => "B",
                PlayerType::Strategist => "T",
            })
            .collect::<Vec<_>>()
            .join("-")
    }
}

/// 策略测试结果
#[derive(Debug, Clone)]
pub struct StrategyResult {
    pub strategy: PlayerType,
    pub games: u64,
    pub wins: u64,
    pub total_payoff: i64,
    pub banker_games: u64,
    pub banker_wins: u64,
}

impl StrategyResult {
    pub fn win_rate(&self) -> f64 {
        if self.games == 0 { 0.0 } else { self.wins as f64 / self.games as f64 }
    }

    pub fn avg_payoff(&self) -> f64 {
        if self.games == 0 { 0.0 } else { self.total_payoff as f64 / self.games as f64 }
    }

    pub fn banker_win_rate(&self) -> f64 {
        if self.banker_games == 0 { 0.0 } else { self.banker_wins as f64 / self.banker_games as f64 }
    }
}

/// 单局统计
#[derive(Debug, Clone, Default)]
pub struct GameStats {
    /// 总局数
    pub games: u64,
    /// 庄家获胜次数
    pub banker_wins: u64,
    /// 平局次数
    pub draws: u64,
    /// 庄家总实际收益（考虑炸弹翻倍和沉默者惩罚）
    pub banker_total_payoff: i64,
    /// 总炸弹数
    pub total_bombs: u64,
    /// 有炸弹的局数
    pub games_with_bombs: u64,
    /// 沉默者惩罚次数（手牌为5的玩家）
    pub silent_penalties: u64,

    // 保守玩家统计 (仅在保守模式下有效)
    /// 保守玩家获胜次数
    pub conservative_wins: u64,
    /// 保守玩家作为庄家的局数
    pub conservative_banker_games: u64,
    /// 保守玩家作为庄家获胜的次数
    pub conservative_banker_wins: u64,
}

impl GameStats {
    pub fn record(&mut self, banker: usize, result: &GameResult, conservative_idx: Option<usize>) {
        self.games += 1;

        // 记录炸弹统计
        self.total_bombs += result.bomb_count as u64;
        if result.bomb_count > 0 {
            self.games_with_bombs += 1;
        }

        // 记录沉默者惩罚（手牌为5的输家）
        if result.winner.is_some() {
            for (i, &cards) in result.remaining_cards.iter().enumerate() {
                if result.winner != Some(i) && cards == 5 {
                    self.silent_penalties += 1;
                }
            }
        }

        match result.winner {
            Some(w) if w == banker => {
                self.banker_wins += 1;
                self.banker_total_payoff += result.player_payoffs[banker] as i64;
            }
            Some(_) => {
                self.banker_total_payoff += result.player_payoffs[banker] as i64;
            }
            None => {
                self.draws += 1;
            }
        }

        // 保守玩家统计
        if let Some(c_idx) = conservative_idx {
            if result.winner == Some(c_idx) {
                self.conservative_wins += 1;
            }
            if banker == c_idx {
                self.conservative_banker_games += 1;
                if result.winner == Some(c_idx) {
                    self.conservative_banker_wins += 1;
                }
            }
        }
    }

    /// 庄家胜率
    pub fn banker_win_rate(&self) -> f64 {
        if self.games == 0 {
            0.0
        } else {
            self.banker_wins as f64 / self.games as f64
        }
    }

    /// 平局率
    pub fn draw_rate(&self) -> f64 {
        if self.games == 0 {
            0.0
        } else {
            self.draws as f64 / self.games as f64
        }
    }

    /// 庄家平均实际收益
    pub fn banker_avg_payoff(&self) -> f64 {
        if self.games == 0 {
            0.0
        } else {
            self.banker_total_payoff as f64 / self.games as f64
        }
    }

    /// 平均每局炸弹数
    pub fn avg_bombs(&self) -> f64 {
        if self.games == 0 {
            0.0
        } else {
            self.total_bombs as f64 / self.games as f64
        }
    }

    /// 有炸弹的局数比例
    pub fn bomb_rate(&self) -> f64 {
        if self.games == 0 {
            0.0
        } else {
            self.games_with_bombs as f64 / self.games as f64
        }
    }

    /// 合并统计
    pub fn merge(&mut self, other: &GameStats) {
        self.games += other.games;
        self.banker_wins += other.banker_wins;
        self.draws += other.draws;
        self.banker_total_payoff += other.banker_total_payoff;
        self.total_bombs += other.total_bombs;
        self.games_with_bombs += other.games_with_bombs;
        self.silent_penalties += other.silent_penalties;

        self.conservative_wins += other.conservative_wins;
        self.conservative_banker_games += other.conservative_banker_games;
        self.conservative_banker_wins += other.conservative_banker_wins;
    }
}

/// 跑得快模拟器
pub struct Simulator;

impl Simulator {
    /// 运行模拟（并行，所有普通玩家）
    pub fn run_parallel(player_count: usize, games: u64) -> GameStats {
        let results: Vec<GameStats> = (0..games)
            .into_par_iter()
            .map_init(rand::rng, |rng, _| {
                let mut stats = GameStats::default();

                // 随机选择庄家
                let banker = rng.random_range(0..player_count as u32) as usize;
                let mut game = Game::new(rng, player_count, banker);
                let result = game.run(rng);

                stats.record(banker, &result, None);
                stats
            })
            .collect();

        // 合并所有结果
        let mut total = GameStats::default();
        for stats in &results {
            total.merge(stats);
        }
        total
    }

    /// 运行模拟（并行，指定一个玩家使用特定策略）
    pub fn run_with_target_strategy(
        player_count: usize,
        games: u64,
        strategy: PlayerType,
    ) -> GameStats {
        let results: Vec<GameStats> = (0..games)
            .into_par_iter()
            .map_init(rand::rng, |rng, _| {
                let mut stats = GameStats::default();

                let banker = rng.random_range(0..player_count as u32) as usize;
                // 目标玩家总是最后一个
                let target_player = player_count - 1;

                let mut game =
                    Game::new_with_strategy(rng, player_count, banker, target_player, strategy);
                let result = game.run(rng);

                stats.record(banker, &result, Some(target_player));
                stats
            })
            .collect();

        let mut total = GameStats::default();
        for stats in &results {
            total.merge(stats);
        }
        total
    }

    /// 运行多局连续游戏（庄家轮换）
    #[allow(dead_code)]
    pub fn run_session_parallel(
        player_count: usize,
        sessions: u64,
        games_per_session: usize,
    ) -> GameStats {
        let results: Vec<GameStats> = (0..sessions)
            .into_par_iter()
            .map_init(rand::rng, |rng, _| {
                let mut stats = GameStats::default();
                let mut banker = rng.random_range(0..player_count as u32) as usize;

                for _ in 0..games_per_session {
                    let mut game = Game::new(rng, player_count, banker);
                    let result = game.run(rng);

                    stats.record(banker, &result, None);

                    // 更新庄家
                    if let Some(winner) = result.winner {
                        banker = winner;
                    }
                    // 平局则庄家不变
                }

                stats
            })
            .collect();

        let mut total = GameStats::default();
        for stats in &results {
            total.merge(stats);
        }
        total
    }
}

/// 策略组合模拟器
pub struct StrategySimulator;

impl StrategySimulator {
    /// 所有可用策略
    pub const ALL_STRATEGIES: [PlayerType; 4] = [
        PlayerType::Standard,
        PlayerType::Aggressive,
        PlayerType::BombLover,
        PlayerType::Strategist,
    ];

    /// 策略名称
    pub fn strategy_name(s: PlayerType) -> &'static str {
        match s {
            PlayerType::Standard => "标准型",
            PlayerType::Aggressive => "激进型",
            PlayerType::BombLover => "贪婪型",
            PlayerType::Strategist => "策略型",
        }
    }

    /// 测试单个策略对抗其他标准玩家
    pub fn test_single_strategy(strategy: PlayerType, player_count: usize, games: u64) -> StrategyResult {
        let results: Vec<(u64, u64, i64, u64, u64)> = (0..games)
            .into_par_iter()
            .map_init(rand::rng, |rng, _| {
                let banker = rng.random_range(0..player_count as u32) as usize;
                let target = 0; // 测试玩家固定为0号位

                let mut types = vec![PlayerType::Standard; player_count];
                types[target] = strategy;

                let mut game = Game::new_with_types(rng, player_count, banker, types, 0.0);
                let result = game.run(rng);

                let is_win = result.winner == Some(target);
                let payoff = result.player_payoffs[target] as i64;
                let is_banker = banker == target;
                let banker_win = is_banker && is_win;

                (
                    1,
                    if is_win { 1 } else { 0 },
                    payoff,
                    if is_banker { 1 } else { 0 },
                    if banker_win { 1 } else { 0 },
                )
            })
            .collect();

        let mut sr = StrategyResult {
            strategy,
            games: 0,
            wins: 0,
            total_payoff: 0,
            banker_games: 0,
            banker_wins: 0,
        };

        for (g, w, p, bg, bw) in results {
            sr.games += g;
            sr.wins += w;
            sr.total_payoff += p;
            sr.banker_games += bg;
            sr.banker_wins += bw;
        }

        sr
    }

    /// 测试所有策略组合（穷举）
    pub fn test_all_combinations(player_count: usize, games_per_combo: u64) -> Vec<(StrategyCombo, Vec<StrategyResult>)> {
        let combos = Self::generate_combinations(player_count);
        
        combos
            .into_par_iter()
            .map(|combo| {
                let results = Self::test_combination(&combo, games_per_combo);
                (combo, results)
            })
            .collect()
    }

    /// 生成所有策略组合
    fn generate_combinations(player_count: usize) -> Vec<StrategyCombo> {
        let mut combos = Vec::new();
        let strategies = &Self::ALL_STRATEGIES;
        
        // 递归生成所有组合
        fn gen(
            current: &mut Vec<PlayerType>,
            remaining: usize,
            strategies: &[PlayerType],
            combos: &mut Vec<StrategyCombo>,
        ) {
            if remaining == 0 {
                combos.push(StrategyCombo::new(current.clone()));
                return;
            }
            for &s in strategies {
                current.push(s);
                gen(current, remaining - 1, strategies, combos);
                current.pop();
            }
        }

        let mut current = Vec::new();
        gen(&mut current, player_count, strategies, &mut combos);
        combos
    }

    /// 测试特定策略组合
    fn test_combination(combo: &StrategyCombo, games: u64) -> Vec<StrategyResult> {
        let player_count = combo.strategies.len();
        
        let results: Vec<Vec<(usize, bool, i64, bool, bool)>> = (0..games)
            .into_par_iter()
            .map_init(rand::rng, |rng, _| {
                let banker = rng.random_range(0..player_count as u32) as usize;
                let mut game = Game::new_with_types(rng, player_count, banker, combo.strategies.clone(), 0.0);
                let result = game.run(rng);

                (0..player_count)
                    .map(|i| {
                        let is_win = result.winner == Some(i);
                        let payoff = result.player_payoffs[i] as i64;
                        let is_banker = banker == i;
                        let banker_win = is_banker && is_win;
                        (i, is_win, payoff, is_banker, banker_win)
                    })
                    .collect()
            })
            .collect();

        let mut player_results: Vec<StrategyResult> = combo
            .strategies
            .iter()
            .map(|&s| StrategyResult {
                strategy: s,
                games: 0,
                wins: 0,
                total_payoff: 0,
                banker_games: 0,
                banker_wins: 0,
            })
            .collect();

        for game_result in results {
            for (i, is_win, payoff, is_banker, banker_win) in game_result {
                player_results[i].games += 1;
                if is_win {
                    player_results[i].wins += 1;
                }
                player_results[i].total_payoff += payoff;
                if is_banker {
                    player_results[i].banker_games += 1;
                }
                if banker_win {
                    player_results[i].banker_wins += 1;
                }
            }
        }

        player_results
    }

    /// 找出最优策略（按胜率）
    pub fn find_best_strategy(player_count: usize, games: u64) -> (PlayerType, StrategyResult) {
        let mut best: Option<PlayerType> = None;
        let mut best_result: Option<StrategyResult> = None;

        for strategy in Self::ALL_STRATEGIES {
            let result = Self::test_single_strategy(strategy, player_count, games);
            if best_result.is_none() || result.win_rate() > best_result.as_ref().unwrap().win_rate() {
                best = Some(strategy);
                best_result = Some(result);
            }
        }

        (best.unwrap(), best_result.unwrap())
    }

    /// 按胜率排序所有策略
    pub fn rank_strategies(player_count: usize, games: u64) -> Vec<StrategyResult> {
        let mut results: Vec<StrategyResult> = Self::ALL_STRATEGIES
            .iter()
            .map(|&s| Self::test_single_strategy(s, player_count, games))
            .collect();

        results.sort_by(|a, b| b.win_rate().partial_cmp(&a.win_rate()).unwrap());
        results
    }

    /// 打印策略排名
    #[allow(dead_code)]
    pub fn print_ranking(results: &[StrategyResult]) {
        println!("\n{}", "=".repeat(50));
        println!("📊 策略胜率排名");
        println!("{}", "=".repeat(50));
        println!(
            "{:<12} {:>8} {:>8} {:>10} {:>10}",
            "策略", "胜率", "场次", "平均收益", "庄家胜率"
        );
        println!("{}", "-".repeat(50));

        for (i, r) in results.iter().enumerate() {
            println!(
                "{:<12} {:>7.2}% {:>8} {:>+10.2} {:>9.2}%",
                format!("{}. {}", i + 1, Self::strategy_name(r.strategy)),
                r.win_rate() * 100.0,
                r.games,
                r.avg_payoff(),
                r.banker_win_rate() * 100.0,
            );
        }
        println!("{}\n", "=".repeat(50));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simulation() {
        let stats = Simulator::run_parallel(4, 100);
        assert_eq!(stats.games, 100);
    }
}
