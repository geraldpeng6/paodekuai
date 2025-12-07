//! 跑得快牌组定义

use rand::seq::SliceRandom;
use rand::Rng;
use serde::Serialize;
use std::fmt;

/// 牌面值 (3-2, 小王, 大王)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[allow(dead_code)]
pub enum Rank {
    Three = 0,
    Four = 1,
    Five = 2,
    Six = 3,
    Seven = 4,
    Eight = 5,
    Nine = 6,
    Ten = 7,
    Jack = 8,
    Queen = 9,
    King = 10,
    Ace = 11,
    Two = 12,
    JokerSmall = 13,
    JokerBig = 14,
}

impl Rank {
    /// 从数字创建 (0=3, 1=4, ..., 12=2, 13=小王, 14=大王)
    pub fn from_index(idx: usize) -> Option<Rank> {
        match idx {
            0 => Some(Rank::Three),
            1 => Some(Rank::Four),
            2 => Some(Rank::Five),
            3 => Some(Rank::Six),
            4 => Some(Rank::Seven),
            5 => Some(Rank::Eight),
            6 => Some(Rank::Nine),
            7 => Some(Rank::Ten),
            8 => Some(Rank::Jack),
            9 => Some(Rank::Queen),
            10 => Some(Rank::King),
            11 => Some(Rank::Ace),
            12 => Some(Rank::Two),
            13 => Some(Rank::JokerSmall),
            14 => Some(Rank::JokerBig),
            _ => None,
        }
    }

    /// 是否为 Joker
    pub fn is_joker(self) -> bool {
        matches!(self, Rank::JokerSmall | Rank::JokerBig)
    }

    /// 是否为 2
    pub fn is_two(self) -> bool {
        self == Rank::Two
    }

    /// 获取顺序值 (用于顺子判断，不含2和Joker)
    pub fn sequence_value(self) -> Option<u8> {
        match self {
            Rank::Three => Some(0),
            Rank::Four => Some(1),
            Rank::Five => Some(2),
            Rank::Six => Some(3),
            Rank::Seven => Some(4),
            Rank::Eight => Some(5),
            Rank::Nine => Some(6),
            Rank::Ten => Some(7),
            Rank::Jack => Some(8),
            Rank::Queen => Some(9),
            Rank::King => Some(10),
            Rank::Ace => Some(11),
            _ => None, // 2 和 Joker 不能参与顺子
        }
    }

    /// 比较大小 (用于炸弹比较)
    pub fn bomb_order(self) -> u8 {
        self as u8
    }
}

impl fmt::Display for Rank {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Rank::Three => "3",
            Rank::Four => "4",
            Rank::Five => "5",
            Rank::Six => "6",
            Rank::Seven => "7",
            Rank::Eight => "8",
            Rank::Nine => "9",
            Rank::Ten => "T",
            Rank::Jack => "J",
            Rank::Queen => "Q",
            Rank::King => "K",
            Rank::Ace => "A",
            Rank::Two => "2",
            Rank::JokerSmall => "w",
            Rank::JokerBig => "W",
        };
        write!(f, "{}", s)
    }
}

/// 一张牌
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub struct Card {
    pub rank: Rank,
    pub suit: u8, // 0-3 表示花色，Joker 时为 0 或 1
}

impl Card {
    pub fn new(rank: Rank, suit: u8) -> Self {
        Card { rank, suit }
    }

    pub fn is_joker(&self) -> bool {
        self.rank.is_joker()
    }
}

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.rank)
    }
}

/// 牌堆
pub struct Deck {
    cards: Vec<Card>,
}

impl Deck {
    /// 创建一副完整的牌 (54张)
    pub fn new() -> Self {
        let mut cards = Vec::with_capacity(54);

        // 3-2 各4张
        for rank_idx in 0..=12 {
            let rank = Rank::from_index(rank_idx).unwrap();
            for suit in 0..4 {
                cards.push(Card::new(rank, suit));
            }
        }

        // 两张 Joker
        cards.push(Card::new(Rank::JokerSmall, 0));
        cards.push(Card::new(Rank::JokerBig, 1));

        Deck { cards }
    }

    /// 洗牌
    pub fn shuffle<R: Rng>(&mut self, rng: &mut R) {
        self.cards.shuffle(rng);
    }

    /// 发一张牌
    pub fn draw(&mut self) -> Option<Card> {
        self.cards.pop()
    }

    /// 发多张牌
    pub fn draw_many(&mut self, count: usize) -> Vec<Card> {
        let mut hand = Vec::with_capacity(count);
        for _ in 0..count {
            if let Some(card) = self.draw() {
                hand.push(card);
            }
        }
        hand
    }

    /// 剩余牌数
    pub fn remaining(&self) -> usize {
        self.cards.len()
    }

    /// 是否为空
    pub fn is_empty(&self) -> bool {
        self.cards.is_empty()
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
        assert_eq!(deck.remaining(), 54);
    }

    #[test]
    fn test_rank_order() {
        assert!(Rank::Two > Rank::Ace);
        assert!(Rank::Ace > Rank::King);
        assert!(Rank::Three < Rank::Four);
    }
}
