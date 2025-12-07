//! 游戏规则模块

#![allow(dead_code)]

use super::hand::{CompareResult, HandResult};
use serde::{Deserialize, Serialize};

/// 游戏规则类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RuleType {
    /// 甲方案：庄家平等
    Equal,
    /// 乙方案：庄家优先
    #[default]
    BankerPriority,
}

/// 游戏规则 trait
pub trait GameRule: Send + Sync {
    /// 比较两手牌（返回第一个相对第二个的结果）
    fn compare(
        &self,
        first: HandResult,
        second: HandResult,
        is_first_banker: bool,
    ) -> CompareResult;

    /// 计算输赢倍数（正数赢，负数输）
    fn calculate_payout(&self, player_result: HandResult, banker_result: HandResult) -> i32;

    /// 规则类型
    fn rule_type(&self) -> RuleType;
}

/// 甲方案：庄家平等规则
/// - 点数相同为平局
/// - Bubble 无特殊规则
#[derive(Debug, Clone, Copy, Default)]
pub struct EqualRule;

impl GameRule for EqualRule {
    fn compare(
        &self,
        first: HandResult,
        second: HandResult,
        _is_first_banker: bool,
    ) -> CompareResult {
        let p1 = first.points();
        let p2 = second.points();
        match p1.cmp(&p2) {
            std::cmp::Ordering::Greater => CompareResult::Win,
            std::cmp::Ordering::Less => CompareResult::Lose,
            std::cmp::Ordering::Equal => CompareResult::Tie,
        }
    }

    fn calculate_payout(&self, player: HandResult, banker: HandResult) -> i32 {
        match self.compare(player, banker, false) {
            CompareResult::Win => 1,
            CompareResult::Lose => -1,
            CompareResult::Tie => 0,
        }
    }

    fn rule_type(&self) -> RuleType {
        RuleType::Equal
    }
}

/// 乙方案：庄家优先规则
/// - 点数相同庄家赢
/// - 闲家 Bubble 赢庄家时获得双倍
/// - 庄家 Bubble 赢闲家时为单倍
#[derive(Debug, Clone, Copy, Default)]
pub struct BankerPriorityRule;

impl GameRule for BankerPriorityRule {
    fn compare(
        &self,
        first: HandResult,
        second: HandResult,
        is_first_banker: bool,
    ) -> CompareResult {
        let p1 = first.points();
        let p2 = second.points();
        match p1.cmp(&p2) {
            std::cmp::Ordering::Greater => CompareResult::Win,
            std::cmp::Ordering::Less => CompareResult::Lose,
            std::cmp::Ordering::Equal => {
                if is_first_banker {
                    CompareResult::Win
                } else {
                    CompareResult::Lose
                }
            }
        }
    }

    fn calculate_payout(&self, player: HandResult, banker: HandResult) -> i32 {
        let player_points = player.points();
        let banker_points = banker.points();

        if player_points > banker_points {
            if player.is_bubble() {
                2 // 闲家 Bubble 赢双倍
            } else {
                1
            }
        } else {
            // 点数相同或庄家更大，庄家赢
            -1
        }
    }

    fn rule_type(&self) -> RuleType {
        RuleType::BankerPriority
    }
}

/// 根据规则类型获取规则实例
pub fn get_rule(rule_type: RuleType) -> Box<dyn GameRule> {
    match rule_type {
        RuleType::Equal => Box::new(EqualRule),
        RuleType::BankerPriority => Box::new(BankerPriorityRule),
    }
}

/// 四人游戏一局结果
#[derive(Debug, Clone, Serialize)]
pub struct RoundResult {
    /// 各玩家手牌结果 [A, B, C, D(庄)]
    pub hands: [HandResult; 4],
    /// 各闲家对庄家的输赢倍数 [A, B, C]
    pub payouts: [i32; 3],
}

impl RoundResult {
    /// 创建一局结果
    pub fn new<R: GameRule>(hands: [HandResult; 4], rule: &R) -> Self {
        let banker = hands[3];
        let payouts = [
            rule.calculate_payout(hands[0], banker),
            rule.calculate_payout(hands[1], banker),
            rule.calculate_payout(hands[2], banker),
        ];
        Self { hands, payouts }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_equal_rule_tie() {
        let rule = EqualRule;
        let h1 = HandResult::Points(7);
        let h2 = HandResult::Points(7);
        assert_eq!(rule.compare(h1, h2, false), CompareResult::Tie);
        assert_eq!(rule.calculate_payout(h1, h2), 0);
    }

    #[test]
    fn test_banker_priority_tie_banker_wins() {
        let rule = BankerPriorityRule;
        let player = HandResult::Points(7);
        let banker = HandResult::Points(7);
        assert_eq!(rule.calculate_payout(player, banker), -1);
    }

    #[test]
    fn test_banker_priority_player_bubble() {
        let rule = BankerPriorityRule;
        let player = HandResult::Bubble;
        let banker = HandResult::Points(9);
        assert_eq!(rule.calculate_payout(player, banker), 2);
    }

    #[test]
    fn test_banker_priority_banker_bubble() {
        let rule = BankerPriorityRule;
        let player = HandResult::Points(9);
        let banker = HandResult::Bubble;
        assert_eq!(rule.calculate_payout(player, banker), -1);
    }
}
