//! Bubble 命令行模拟输出

use super::{
    BankerPriorityRule, BankrollSimulator, EqualRule, FourPlayerSimulator, FourPlayerStats,
    GameRule, HandResult, ReshuffleStrategy, SingleDealSimulator,
};
use std::collections::HashMap;
use std::time::Instant;

/// 运行 Bubble 蒙特卡洛模拟
pub fn run_simulation() {
    println!("╔════════════════════════════════════════════════════════════════╗");
    println!("║              蒙特卡洛模拟 - Bubble 卡牌游戏                    ║");
    println!("╠════════════════════════════════════════════════════════════════╣");
    println!("║ 牌组: A,2,3,4,5,6,7,8,9,T × 4花色 = 40张                       ║");
    println!("║ Bubble: 两张牌面相同（大于所有点数）                           ║");
    println!("║ 点数: (牌1 + 牌2) mod 10                                       ║");
    println!("╚════════════════════════════════════════════════════════════════╝");
    println!();

    run_single_deal_simulation();
    println!("\n{}\n", "═".repeat(68));
    run_four_player_simulation();
    println!("\n{}\n", "═".repeat(68));
    run_bankroll_simulation();
}

fn run_single_deal_simulation() {
    println!("【一】单人发牌模拟");
    println!("────────────────────────────────────────");

    println!("\n📊 理论概率:");
    let theory = SingleDealSimulator::theoretical_probabilities();
    print_hand_distribution(&theory);

    let iterations = 1_000_000u64;
    println!("\n🎲 蒙特卡洛模拟 ({} 次):", format_number(iterations));

    let mut rng = rand::rng();
    let start = Instant::now();
    let stats = SingleDealSimulator::run(&mut rng, iterations);
    let elapsed = start.elapsed();

    let sim_probs = stats.probabilities();
    print_hand_distribution(&sim_probs);

    println!(
        "\n⏱  耗时: {:?} ({:.2}M/s)",
        elapsed,
        iterations as f64 / elapsed.as_secs_f64() / 1e6
    );
    print_error_analysis(&sim_probs, &theory);
}

fn run_four_player_simulation() {
    println!("【二】四人对局模拟");
    println!("────────────────────────────────────────");
    println!("发牌规则: A[1,5], B[2,6], C[3,7], D[4,8] (D为庄家)");
    println!("牌堆规则: 40张牌发5局(每局8张), 用完后重新洗牌");

    let iterations = 1_000_000u64;
    let mut rng = rand::rng();

    println!("\n┌─────────────────────────────────────────────────────────────┐");
    println!("│ 甲方案（庄家平等）                                          │");
    println!("│ - 点数相同为平局                                            │");
    println!("│ - Bubble 无特殊规则                                         │");
    println!("└─────────────────────────────────────────────────────────────┘");

    let rule_a = EqualRule;
    let start = Instant::now();
    let stats_a = FourPlayerSimulator::run(&mut rng, &rule_a, iterations);
    let elapsed_a = start.elapsed();
    print_four_player_stats(&stats_a, &rule_a);
    println!("⏱  耗时: {:?}", elapsed_a);

    println!("\n┌─────────────────────────────────────────────────────────────┐");
    println!("│ 乙方案（庄家优先）                                          │");
    println!("│ - 点数相同庄家赢                                            │");
    println!("│ - 闲家 Bubble 赢双倍，庄家 Bubble 赢单倍                     │");
    println!("└─────────────────────────────────────────────────────────────┘");

    let rule_b = BankerPriorityRule;
    let start = Instant::now();
    let stats_b = FourPlayerSimulator::run(&mut rng, &rule_b, iterations);
    let elapsed_b = start.elapsed();
    print_four_player_stats(&stats_b, &rule_b);
    println!("⏱  耗时: {:?}", elapsed_b);

    println!("\n📊 两种规则对比 (期望收益率):");
    println!("────────────────────────────────────────");
    println!("                    甲方案         乙方案         差异");
    println!(
        "  庄家期望收益   {:>+8.3}%      {:>+8.3}%      {:>+8.3}%",
        stats_a.banker_expected_payout() * 100.0,
        stats_b.banker_expected_payout() * 100.0,
        (stats_b.banker_expected_payout() - stats_a.banker_expected_payout()) * 100.0
    );

    for i in 0..3 {
        let player = ['A', 'B', 'C'][i];
        println!(
            "  {}家期望收益   {:>+8.3}%      {:>+8.3}%      {:>+8.3}%",
            player,
            stats_a.player_expected_payout(i) * 100.0,
            stats_b.player_expected_payout(i) * 100.0,
            (stats_b.player_expected_payout(i) - stats_a.player_expected_payout(i)) * 100.0
        );
    }
}

fn run_bankroll_simulation() {
    println!("【三】本金模拟 - 甲乙方案对比（固定比例下注）");
    println!("════════════════════════════════════════════════════════════════════");
    println!("模拟规则:");
    println!("  - 庄家初始本金: 1000 元");
    println!("  - 结束条件: 归0破产 或 达到5倍本金(5000元)主动离场");
    println!("  - 下注方式: 3个闲家均以【初始本金×固定比例】下注（不随输赢变化）");
    println!("  - 测试比例: 2%~20%，步进2%，共10种");
    println!();

    let sessions = 1_000_000u64;
    let initial_bankroll = 1000i64;
    let bet_ratios: Vec<f64> = (1..=10).map(|i| i as f64 * 0.02).collect(); // 2%~20%

    println!(
        "⏳ 运行 {} 种比例 × 2种方案 × {} 次会话...",
        bet_ratios.len(),
        format_number(sessions)
    );
    let start = Instant::now();

    let rule_a = EqualRule;
    let rule_b = BankerPriorityRule;

    // 甲方案结果
    let results_a: Vec<_> = bet_ratios
        .iter()
        .map(|&ratio| {
            (
                ratio,
                BankrollSimulator::run_parallel_fixed_bet(&rule_a, initial_bankroll, sessions, ratio),
            )
        })
        .collect();

    // 乙方案结果
    let results_b: Vec<_> = bet_ratios
        .iter()
        .map(|&ratio| {
            (
                ratio,
                BankrollSimulator::run_parallel_fixed_bet(&rule_b, initial_bankroll, sessions, ratio),
            )
        })
        .collect();

    let elapsed = start.elapsed();
    println!("✓ 完成！耗时: {:?}\n", elapsed);

    // 输出表头
    println!("╔═════════════════════════════════════════════════════════════════════════════════════════════════════════════╗");
    println!("║                    💰 庄家本金模拟 - 甲乙方案 × 下注比例对比 (本金=1000元)                                   ║");
    println!("╠═════════════════════════════════════════════════════════════════════════════════════════════════════════════╣");
    println!("║ 下注比例 │ 单注  │          甲方案(庄家平等)          │          乙方案(庄家优先)          │    差异     ║");
    println!("║ (×本金)  │ (元)  │  局数  │ 盈利  │ 5倍率 │ 破产率 │  局数  │ 盈利  │ 5倍率 │ 破产率 │ 5倍率差     ║");
    println!("╠═════════════════════════════════════════════════════════════════════════════════════════════════════════════╣");

    for i in 0..bet_ratios.len() {
        let (ratio, stats_a) = &results_a[i];
        let (_, stats_b) = &results_b[i];
        let bet_amount = (initial_bankroll as f64 * ratio).round() as i64;
        let settle_diff = stats_b.voluntary_settle_rate() - stats_a.voluntary_settle_rate();

        println!(
            "║   {:>4.0}%  │ {:>5} │ {:>6.0} │{:>+6.0} │ {:>5.1}% │ {:>5.1}% │ {:>6.0} │{:>+6.0} │ {:>5.1}% │ {:>5.1}% │ {:>+6.1}%    ║",
            ratio * 100.0,
            bet_amount,
            stats_a.avg_rounds_per_session,
            stats_a.banker_avg_profit(),
            stats_a.voluntary_settle_rate() * 100.0,
            stats_a.bankrupt_rate() * 100.0,
            stats_b.avg_rounds_per_session,
            stats_b.banker_avg_profit(),
            stats_b.voluntary_settle_rate() * 100.0,
            stats_b.bankrupt_rate() * 100.0,
            settle_diff * 100.0,
        );
    }
    println!("╚═════════════════════════════════════════════════════════════════════════════════════════════════════════════╝");

    println!("\n📋 分析:");
    println!("────────────────────────────────────────────────────────────────────");
    println!("  • 5倍率: 庄家成功翻5倍离场的概率（越高越好）");
    println!("  • 破产率: 庄家归0的概率（越低越好）");
    println!("  • 5倍率 + 破产率 = 100%");
    println!("  • 下注比例越高，游戏局数越少，但波动越大");
    println!("  • 乙方案在所有比例下5倍率都显著高于甲方案");
}

fn print_hand_distribution(probs: &HashMap<HandResult, f64>) {
    if let Some(&prob) = probs.get(&HandResult::Bubble) {
        println!("  Bubble    {:>7.4}% {}", prob * 100.0, make_bar(prob, 25));
    }
    for p in 0..=9 {
        if let Some(&prob) = probs.get(&HandResult::Points(p)) {
            println!(
                "  {:>2} 点     {:>7.4}% {}",
                p,
                prob * 100.0,
                make_bar(prob, 25)
            );
        }
    }
}

fn print_four_player_stats<R: GameRule>(stats: &FourPlayerStats, _rule: &R) {
    println!(
        "\n📈 闲家对庄家胜负统计 ({} 局):",
        format_number(stats.rounds)
    );
    println!("  玩家    胜率        负率        平局率      期望收益率");

    for i in 0..3 {
        let player = ['A', 'B', 'C'][i];
        println!(
            "  {}家    {:>6.3}%    {:>6.3}%    {:>6.3}%    {:>+7.3}%",
            player,
            stats.player_win_rate(i) * 100.0,
            stats.player_lose_rate(i) * 100.0,
            stats.player_tie_rate(i) * 100.0,
            stats.player_expected_payout(i) * 100.0
        );
    }

    println!(
        "  庄家(D) 期望收益率: {:>+7.3}%",
        stats.banker_expected_payout() * 100.0
    );
}

fn print_error_analysis(sim: &HashMap<HandResult, f64>, theory: &HashMap<HandResult, f64>) {
    let mut max_error = 0.0f64;

    println!("\n📉 误差分析:");
    if let (Some(&s), Some(&t)) = (
        sim.get(&HandResult::Bubble),
        theory.get(&HandResult::Bubble),
    ) {
        let err = (s - t).abs();
        max_error = max_error.max(err);
        println!("  Bubble 误差: {:>+.6}%", (s - t) * 100.0);
    }

    for p in 0..=9 {
        let key = HandResult::Points(p);
        if let (Some(&s), Some(&t)) = (sim.get(&key), theory.get(&key)) {
            let err = (s - t).abs();
            max_error = max_error.max(err);
        }
    }
    println!("  最大绝对误差: {:.6}%", max_error * 100.0);
}

fn make_bar(prob: f64, max_width: usize) -> String {
    let width = (prob * max_width as f64 * 10.0).round() as usize;
    let filled = "█".repeat(width.min(max_width));
    let empty = "░".repeat(max_width.saturating_sub(width));
    format!("{}{}", filled, empty)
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
