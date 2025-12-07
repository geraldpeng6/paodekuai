//! 手牌模块

#![allow(dead_code)]

use serde::{Deserialize, Serialize};

/// 手牌结果
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "type", content = "value")]
pub enum HandResult {
    /// 两张牌面相同（对子）
    Bubble,
    /// 点数 (0-9)
    Points(u8),
}

impl HandResult {
    /// 从两张牌计算结果
    pub fn from_cards(card1: u8, card2: u8) -> Self {
        if card1 == card2 {
            Self::Bubble
        } else {
            Self::Points((card1 + card2) % 10)
        }
    }

    /// 获取点数（Bubble 视为 10 点用于比较）
    pub fn points(&self) -> u8 {
        match self {
            Self::Bubble => 10, // Bubble 大于所有点数
            Self::Points(p) => *p,
        }
    }

    /// 是否为 Bubble
    pub fn is_bubble(&self) -> bool {
        matches!(self, Self::Bubble)
    }

    /// 显示字符串
    pub fn display(&self) -> String {
        match self {
            Self::Bubble => "Bubble!".to_string(),
            Self::Points(p) => format!("{} 点", p),
        }
    }
}

/// 比较结果
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompareResult {
    Win,  // 第一个赢
    Lose, // 第一个输
    Tie,  // 平局
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bubble() {
        assert_eq!(HandResult::from_cards(5, 5), HandResult::Bubble);
        assert_eq!(HandResult::from_cards(10, 10), HandResult::Bubble);
    }

    #[test]
    fn test_points() {
        assert_eq!(HandResult::from_cards(1, 9), HandResult::Points(0));
        assert_eq!(HandResult::from_cards(3, 4), HandResult::Points(7));
        assert_eq!(HandResult::from_cards(10, 9), HandResult::Points(9));
    }

    #[test]
    fn test_bubble_points() {
        assert_eq!(HandResult::Bubble.points(), 10);
        assert!(HandResult::Bubble.points() > HandResult::Points(9).points());
    }
}
