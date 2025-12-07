//! 牌组模块

#![allow(dead_code)]

use rand::seq::SliceRandom;
use rand::Rng;

/// 牌面值：A=1, 2-9, T=10
pub const CARD_VALUES: [u8; 10] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

/// 牌面显示名称
pub fn card_display(value: u8) -> &'static str {
    match value {
        1 => "A",
        2 => "2",
        3 => "3",
        4 => "4",
        5 => "5",
        6 => "6",
        7 => "7",
        8 => "8",
        9 => "9",
        10 => "T",
        _ => "?",
    }
}

/// 一副牌（40张）
#[derive(Clone)]
pub struct Deck {
    cards: Vec<u8>,
    position: usize,
}

impl Deck {
    /// 创建一副新牌（未洗牌）
    pub fn new() -> Self {
        let mut cards = Vec::with_capacity(40);
        for &value in &CARD_VALUES {
            for _ in 0..4 {
                cards.push(value);
            }
        }
        Self { cards, position: 0 }
    }

    /// 洗牌并重置位置
    pub fn shuffle<R: Rng>(&mut self, rng: &mut R) {
        self.cards.shuffle(rng);
        self.position = 0;
    }

    /// 获取牌组切片
    pub fn cards(&self) -> &[u8] {
        &self.cards
    }

    /// 发一张牌
    pub fn deal_one(&mut self) -> Option<u8> {
        if self.position < self.cards.len() {
            let card = self.cards[self.position];
            self.position += 1;
            Some(card)
        } else {
            None
        }
    }

    /// 发两张牌
    pub fn deal_two(&mut self) -> Option<(u8, u8)> {
        if self.position + 1 < self.cards.len() {
            let c1 = self.cards[self.position];
            let c2 = self.cards[self.position + 1];
            self.position += 2;
            Some((c1, c2))
        } else {
            None
        }
    }

    /// 剩余牌数
    pub fn remaining(&self) -> usize {
        self.cards.len() - self.position
    }

    /// 是否可以发一局（8张牌）
    pub fn can_deal_round(&self) -> bool {
        self.remaining() >= 8
    }

    /// 重置到开头（不洗牌）
    pub fn reset(&mut self) {
        self.position = 0;
    }
}

impl Default for Deck {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deck_size() {
        let deck = Deck::new();
        assert_eq!(deck.cards().len(), 40);
    }

    #[test]
    fn test_deck_composition() {
        let deck = Deck::new();
        for &value in &CARD_VALUES {
            let count = deck.cards().iter().filter(|&&c| c == value).count();
            assert_eq!(count, 4, "Value {} should have 4 cards", value);
        }
    }

    #[test]
    fn test_deal() {
        let mut deck = Deck::new();
        let mut rng = rand::rng();
        deck.shuffle(&mut rng);

        assert_eq!(deck.remaining(), 40);
        let _ = deck.deal_one();
        assert_eq!(deck.remaining(), 39);
        let _ = deck.deal_two();
        assert_eq!(deck.remaining(), 37);
    }
}
