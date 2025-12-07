//! 卡牌游戏模拟
//!
//! 包含两个独立的游戏模拟：
//! 1. Bubble 卡牌游戏（40张牌）- 支持命令行模拟和Web游戏
//! 2. 跑得快模拟（54张牌）

mod bubble;
mod paodekuai;

use paodekuai::game::PlayerType;
use std::time::Instant;

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() > 1 {
        match args[1].as_str() {
            "web" => bubble::web::start_server().await,
            "pdk" => run_paodekuai_simulation(),
            "strat" => run_strategy_test(),
            "best" => find_best_strategy(),
            _ => bubble::cli::run_simulation(),
        }
    } else {
        // 默认：Bubble 蒙特卡洛模拟
        bubble::cli::run_simulation();
    }
}

/// 策略测试 - 找出最优策略
fn run_strategy_test() {
    use paodekuai::simulation::StrategySimulator;

    println!("╔════════════════════════════════════════════════════════════════╗");
    println!("║                    跑得快策略模拟测试                          ║");
    println!("╚════════════════════════════════════════════════════════════════╝");

    let games = 100_000u64;

    for player_count in [3, 4, 5] {
        println!("\n┌─────────────────────────────────────────────────────────────────┐");
        println!("│                    {}人局 策略胜率对比                           │", player_count);
        println!("└─────────────────────────────────────────────────────────────────┘");

        let start = Instant::now();
        let results = StrategySimulator::rank_strategies(player_count, games);
        println!("⏱ 模拟 {} 局，耗时: {:?}\n", format_number(games), start.elapsed());

        println!("┌──────────────────────────────────────────────────────────────────┐");
        println!("│ 排名 │   策略   │  胜率   │ 平均收益 │ 庄家胜率 │    评价         │");
        println!("├──────────────────────────────────────────────────────────────────┤");

        let base_rate = 1.0 / player_count as f64;
        for (i, r) in results.iter().enumerate() {
            let advantage = (r.win_rate() - base_rate) / base_rate * 100.0;
            let eval = if advantage > 5.0 {
                "⭐ 优秀"
            } else if advantage > 0.0 {
                "✓ 略优"
            } else if advantage > -5.0 {
                "- 一般"
            } else {
                "✗ 较差"
            };

            println!(
                "│  {}   │ {:^8} │ {:>6.2}% │ {:>+8.2} │ {:>7.2}% │ {:>15} │",
                i + 1,
                StrategySimulator::strategy_name(r.strategy),
                r.win_rate() * 100.0,
                r.avg_payoff(),
                r.banker_win_rate() * 100.0,
                eval,
            );
        }
        println!("└──────────────────────────────────────────────────────────────────┘");
        println!("📊 基准胜率: {:.2}% (随机期望)", base_rate * 100.0);
    }

    println!("\n📋 策略说明:");
    println!("════════════════════════════════════════════════════════════════════");
    println!("  🎯 标准型: 平衡策略，庄家优先出多牌，闲家保留炸弹和2");
    println!("  ⚔️ 激进型: 能压就压，不惜代价抢先出完");
    println!("  💣 贪婪型: 优先凑炸弹，90%概率不拆组合牌");
    println!("  🧠 策略型: 基于手数最小化的搜索策略");
    println!("════════════════════════════════════════════════════════════════════");
}

/// 寻找最佳策略组合
fn find_best_strategy() {
    use paodekuai::simulation::StrategySimulator;

    println!("╔════════════════════════════════════════════════════════════════╗");
    println!("║                   寻找最优策略组合                             ║");
    println!("╚════════════════════════════════════════════════════════════════╝");

    let games = 50_000u64;
    let player_count = 4;

    println!("\n🔍 测试 {} 人局所有策略组合...", player_count);
    println!("   (4^4 = 256 种组合，每组合 {} 局)\n", format_number(games));

    let start = Instant::now();
    let all_results = StrategySimulator::test_all_combinations(player_count, games);
    println!("⏱ 总计 {} 局模拟，耗时: {:?}\n", format_number(256 * games), start.elapsed());

    // 分析每个位置的最优策略
    println!("┌──────────────────────────────────────────────────────────────────┐");
    println!("│                    各位置最优策略分析                            │");
    println!("└──────────────────────────────────────────────────────────────────┘");

    for pos in 0..player_count {
        let mut strategy_stats: std::collections::HashMap<PlayerType, (u64, u64, i64)> =
            std::collections::HashMap::new();

        for (combo, results) in &all_results {
            let r = &results[pos];
            let entry = strategy_stats
                .entry(combo.strategies[pos])
                .or_insert((0, 0, 0));
            entry.0 += r.games;
            entry.1 += r.wins;
            entry.2 += r.total_payoff;
        }

        println!("\n📍 位置 {} ({}庄家):", pos, if pos == 0 { "常为" } else { "轮流" });
        println!("   策略       │  场次    │  胜率   │ 平均收益");
        println!("   ───────────┼──────────┼─────────┼──────────");

        let mut stats_vec: Vec<_> = strategy_stats.into_iter().collect();
        stats_vec.sort_by(|a, b| {
            let rate_a = a.1 .1 as f64 / a.1 .0 as f64;
            let rate_b = b.1 .1 as f64 / b.1 .0 as f64;
            rate_b.partial_cmp(&rate_a).unwrap()
        });

        for (strategy, (games, wins, payoff)) in &stats_vec {
            let win_rate = *wins as f64 / *games as f64 * 100.0;
            let avg_payoff = *payoff as f64 / *games as f64;
            println!(
                "   {:^10} │ {:>8} │ {:>6.2}% │ {:>+8.2}",
                StrategySimulator::strategy_name(*strategy),
                format_number(*games),
                win_rate,
                avg_payoff
            );
        }
    }

    // 找出总体最优组合
    println!("\n┌──────────────────────────────────────────────────────────────────┐");
    println!("│                    TOP 10 最优策略组合                           │");
    println!("└──────────────────────────────────────────────────────────────────┘");

    // 按总收益排序
    let mut sorted_results: Vec<_> = all_results
        .iter()
        .map(|(combo, results)| {
            let total_payoff: i64 = results.iter().map(|r| r.total_payoff).sum();
            let avg_payoff = total_payoff as f64 / (results[0].games * player_count as u64) as f64;
            let max_win_rate = results
                .iter()
                .map(|r| r.win_rate())
                .max_by(|a, b| a.partial_cmp(b).unwrap())
                .unwrap();
            (combo, results, avg_payoff, max_win_rate)
        })
        .collect();

    sorted_results.sort_by(|a, b| b.3.partial_cmp(&a.3).unwrap());

    println!("\n   组合        │ 玩家1胜率 │ 玩家2胜率 │ 玩家3胜率 │ 玩家4胜率 │ 最高胜率");
    println!("   ────────────┼───────────┼───────────┼───────────┼───────────┼──────────");

    for (combo, results, _, max_rate) in sorted_results.iter().take(10) {
        let rates: Vec<String> = results
            .iter()
            .map(|r| format!("{:>6.2}%", r.win_rate() * 100.0))
            .collect();
        println!(
            "   {:^11} │ {:>9} │ {:>9} │ {:>9} │ {:>9} │ {:>6.2}%",
            combo.name(),
            rates[0],
            rates[1],
            rates[2],
            rates[3],
            max_rate * 100.0
        );
    }

    // 推荐最佳策略
    println!("\n╔════════════════════════════════════════════════════════════════╗");
    println!("║                        🏆 推荐策略                              ║");
    println!("╚════════════════════════════════════════════════════════════════╝");

    let best = &sorted_results[0];
    println!("\n   最优组合: {}", best.0.name());
    println!("   对应策略: ");
    for (i, s) in best.0.strategies.iter().enumerate() {
        println!("     玩家{}: {} (胜率 {:.2}%)",
            i + 1,
            StrategySimulator::strategy_name(*s),
            best.1[i].win_rate() * 100.0
        );
    }
}

/// 运行跑得快模拟 - 策略对比
fn run_paodekuai_simulation() {
    println!("╔════════════════════════════════════════════════════════════════╗");
    println!("║                    跑得快模拟 - 策略优劣对比                   ║");
    println!("╚════════════════════════════════════════════════════════════════╝");

    let games = 1_000_000u64;

    let strategies = vec![
        (PlayerType::Aggressive, "Aggressive (激进)"),
        (PlayerType::BombLover, "BombLover (贪婪)"),
        (PlayerType::Strategist, "Strategist (策略)"),
    ];

    println!(
        "\n📊 计算普通玩家基准 ({} 局/人数)...",
        format_number(games)
    );
    let start = Instant::now();
    let mut results_normal = Vec::new();
    for player_count in 3..=8 {
        let stats = paodekuai::Simulator::run_parallel(player_count, games);
        results_normal.push((player_count, stats));
    }
    println!("✓ 基准计算完成！耗时: {:?}", start.elapsed());

    for (strategy, name) in strategies {
        println!("\n═══════════════════════════════════════════════════════════════════");
        println!("                   🎯 策略对比: {}", name);
        println!("═══════════════════════════════════════════════════════════════════");

        let start = Instant::now();
        let mut results_strat = Vec::new();
        for (player_count, _) in &results_normal {
            let stats =
                paodekuai::Simulator::run_with_target_strategy(*player_count, games, strategy);
            results_strat.push((*player_count, stats));
        }
        println!("⏱ 模拟耗时: {:?}", start.elapsed());

        println!("┌──────────────────────────────────────────────────────────────────────────────────────────────────────┐");
        println!("│  人数 │     普通玩家      │    有策略玩家     │  差异                            │ 策略玩家优势分析   │");
        println!("│       │ 胜率   │ 期望收益 │ 胜率   │ 期望收益 │ 胜率差  │ 收益差                 │ (庄/闲)            │");
        println!("├──────────────────────────────────────────────────────────────────────────────────────────────────────┤");

        for i in 0..results_normal.len() {
            let (pc, normal) = &results_normal[i];
            let (_, strat) = &results_strat[i];

            let win_diff = (strat.banker_win_rate() - normal.banker_win_rate()) * 100.0;
            let payoff_diff = strat.banker_avg_payoff() - normal.banker_avg_payoff();

            let games_f = strat.games as f64;
            let c_banker_games = strat.conservative_banker_games as f64;
            let n_banker_games = games_f - c_banker_games;

            let c_banker_wins = strat.conservative_banker_wins as f64;
            let n_banker_wins = (strat.banker_wins - strat.conservative_banker_wins) as f64;
            let c_player_wins = (strat.conservative_wins - strat.conservative_banker_wins) as f64;

            let rate_c_banker = if c_banker_games > 0.0 {
                c_banker_wins / c_banker_games
            } else {
                0.0
            };
            let rate_n_banker = if n_banker_games > 0.0 {
                n_banker_wins / n_banker_games
            } else {
                0.0
            };
            let diff_banker = (rate_c_banker - rate_n_banker) * 100.0;

            let total_wins = (strat.games - strat.draws) as f64;
            let n_total_wins = total_wins - strat.conservative_wins as f64;
            let n_player_wins = n_total_wins - n_banker_wins;
            let n_player_count =
                c_banker_games * (*pc as f64 - 1.0) + n_banker_games * (*pc as f64 - 2.0);
            let rate_n_player = if n_player_count > 0.0 {
                n_player_wins / n_player_count
            } else {
                0.0
            };

            let rate_c_player = if n_banker_games > 0.0 {
                c_player_wins / n_banker_games
            } else {
                0.0
            };
            let diff_player = (rate_c_player - rate_n_player) * 100.0;

            println!(
                "│   {}人 │ {:>5.2}% │ {:>+7.2} │ {:>5.2}% │ {:>+7.2} │ {:>+5.2}% │ {:>+7.2}              │ 庄:{:>+5.2}% 闲:{:>+5.2}% │",
                pc,
                normal.banker_win_rate() * 100.0,
                normal.banker_avg_payoff(),
                strat.banker_win_rate() * 100.0,
                strat.banker_avg_payoff(),
                win_diff,
                payoff_diff,
                diff_banker,
                diff_player
            );
        }
        println!("└──────────────────────────────────────────────────────────────────────────────────────────────────────┘");
    }

    println!("\n📋 策略说明:");
    println!("────────────────────────────────────────");
    println!("  Standard  : 庄家多牌优先，闲家保留2/炸弹");
    println!("  Aggressive: 能管就管，不保留任何大牌");
    println!("  BombLover : 90%概率不拆炸弹/顺子，贪婪保留");
    println!("  Strategist: 庄家用多牌策略，闲家激进抢控");
}

fn format_number(n: u64) -> String {
    n.to_string()
        .as_bytes()
        .rchunks(3)
        .rev()
        .map(|chunk| std::str::from_utf8(chunk).unwrap())
        .collect::<Vec<_>>()
        .join(",")
}
