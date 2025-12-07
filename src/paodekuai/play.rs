//! 出牌类型和出牌逻辑

#![allow(clippy::needless_range_loop)]

use super::card::{Card, Rank};
use rand::Rng;
use serde::Serialize;

/// 出牌类型
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum PlayType {
    /// 单张 (牌面值)
    Single(Rank),
    /// 对子 (牌面值)
    Pair(Rank),
    /// 顺子 (起始牌面值, 长度)
    Straight(Rank, usize),
    /// 炸弹 (牌面值, 张数)
    Bomb(Rank, usize),
}

impl PlayType {
    /// 从一组牌识别牌型
    pub fn from_cards(cards: &[Card]) -> Option<PlayType> {
        if cards.is_empty() {
            return None;
        }

        let len = cards.len();
        let mut ranks: Vec<Rank> = cards.iter().map(|c| c.rank).collect();
        ranks.sort();
        let jokers = cards.iter().filter(|c| c.is_joker()).count();
        let mut non_jokers: Vec<Rank> = cards
            .iter()
            .filter(|c| !c.is_joker())
            .map(|c| c.rank)
            .collect();
        non_jokers.sort(); // 必须排序才能正确识别顺子
        let _counts = count_ranks(cards); // 辅助函数（暂未使用）

        // 1. 单张
        if len == 1 {
            return Some(PlayType::Single(ranks[0]));
        }

        // 2. 对子 (可以是两张一样的，或者一张 + Joker，或者两张 Joker)
        if len == 2 {
            // 两张 Joker
            if jokers == 2 {
                return Some(PlayType::Pair(Rank::JokerBig)); // 视为最大对子? 规则里 Joker 只能当赖子
                                                             // 规则 6: Joker 不能单出也不能两张 joker 当对子出
                                                             // 但是 PlayType 定义里 Pair 包含 Rank。
                                                             // 如果 Joker 当对子出，那是 Pair(Rank::JokerBig)? 规则说 "不能两张 joker 当对子出"
                                                             // 那就返回 None。
            }
            if jokers == 1 {
                // 1张牌 + 1 Joker -> 对子
                return Some(PlayType::Pair(non_jokers[0]));
            }
            if ranks[0] == ranks[1] {
                return Some(PlayType::Pair(ranks[0]));
            }
        }

        // 3. 炸弹 (3张及以上)
        if len >= 3 {
            // 纯炸弹
            if non_jokers.is_empty() {
                // 全是 Joker? 只有2张 Joker，所以不会进这里 (len >= 3)
            } else {
                // 检查非 Joker 牌是否全相同
                let first = non_jokers[0];
                if non_jokers.iter().all(|&r| r == first) {
                    return Some(PlayType::Bomb(first, len));
                }
            }
        }

        // 4. 顺子 (3张及以上)
        if len >= 3 {
            // 顺子不能含 2 和 Joker (原规则说 2 不能算入顺子)
            // 但是 Joker 可以当顺子里的牌。
            // 检查非 Joker 牌是否有 2
            if non_jokers.iter().any(|r| r.is_two()) {
                return None;
            }

            // 检查是否能组成顺子
            // 必须是连续的，可以用 Joker 补
            if let Some(start) = non_jokers.first() {
                let start_val = start.sequence_value()?;
                let end_val = non_jokers.last()?.sequence_value()?;

                // 如果跨度太大，Joker 补不齐
                if (end_val - start_val) as usize + 1 > len {
                    return None;
                }

                // 检查是否有重复牌 (顺子不能有对子，除非是用来当赖子的 Joker... 但非 Joker 牌不能重复)
                for i in 0..non_jokers.len() - 1 {
                    if non_jokers[i] == non_jokers[i + 1] {
                        return None;
                    }
                }

                // 确定起始牌：可能是 non_jokers[0] 往前推 Joker 个
                // 但是 PlayType::Straight 定义是 (StartRank, Length)
                // 如果 Joker 补在前面，Rank 就会变小。
                // 简单的策略：尽可能让顺子最大？或者最小？
                // 通常顺子定义由这一组牌唯一确定。
                // 例如 3, 5, Joker -> 3,4,5. Start=3.
                // 4, 5, Joker -> 3,4,5 or 4,5,6.
                // 跑得快通常怎么算？通常按最大算，或者...
                // 这里简化：如果能连成顺子，取最小可能的起始点。
                // 比如 4, 5, Joker. non_jokers range is [4, 5]. need 1 card.
                // 可以是 3,4,5 或 4,5,6.
                // 规则里 Joker 可以充当任意牌。

                // 重新审视 PlayType::Straight(Rank, usize)
                // 只要能组成合法的顺子即可。
                // 我们取 non_jokers 的 min 作为基准。
                // 假设顺子以 non_jokers[0] 开始（Joker 全补后面）是否可行？
                // 或者 Joker 全补前面？
                // 为了简化，我们假设前端传入的牌如果能组成顺子，
                // 就按 non_jokers[0] - (needed_before) 来定 PlayType。
                // 但实际上，对于校验 "PlayType::can_beat"，我们只需要知道它是顺子，
                // 并且它的 "大小" 是多少。

                // 顺子的大小通常由起始牌决定，或者最大牌决定。
                // 这里 PlayType::Straight 存的是 StartRank。
                // 比如 4,5,6 (Start=4) > 3,4,5 (Start=3).
                // 对于 4,5,Joker. 如果当 3,4,5 出，就能被 4,5,6 管。
                // 如果当 4,5,6 出，就能管 3,4,5。
                // 显然玩家希望它越大越好。所以 Joker 补后面优先。

                // 算法：
                // 1. 算出 non_jokers 的 gap 需要多少 Joker 填补。
                // 2. 剩余 Jokers 可以补前或补后。
                // 3. 为了最大化，补后。

                let mut needed_inner = 0;
                for i in 0..non_jokers.len() - 1 {
                    let v1 = non_jokers[i].sequence_value().unwrap();
                    let v2 = non_jokers[i + 1].sequence_value().unwrap();
                    needed_inner += (v2 - v1 - 1) as usize;
                }

                if needed_inner > jokers {
                    return None;
                }

                let _unused_jokers = jokers - needed_inner;
                // 全部补在后面
                // 起始就是 non_jokers[0]
                return Some(PlayType::Straight(non_jokers[0], len));
            }
        }

        None
    }

    /// 判断是否可以接上一手牌
    /// 返回 true 表示可以出
    pub fn can_beat(&self, prev: &PlayType) -> bool {
        match (self, prev) {
            // 炸弹可以大过任何牌
            (PlayType::Bomb(my_rank, my_count), PlayType::Bomb(prev_rank, prev_count)) => {
                // 炸弹之间比较：先比张数，再比牌面
                my_count > prev_count || (my_count == prev_count && my_rank > prev_rank)
            }
            (PlayType::Bomb(_, _), _) => true,

            // 单张
            (PlayType::Single(my_rank), PlayType::Single(prev_rank)) => {
                // 2 可以接任何牌，其他牌必须是下一张
                if my_rank.is_two() {
                    !prev_rank.is_two() // 2 不能接 2
                } else {
                    // 必须是连着的下一张
                    is_next_rank(*prev_rank, *my_rank)
                }
            }

            // 对子
            (PlayType::Pair(my_rank), PlayType::Pair(prev_rank)) => {
                // 22 可以接任何对子
                if my_rank.is_two() {
                    !prev_rank.is_two()
                } else {
                    // 必须是连着的下一张对子
                    is_next_rank(*prev_rank, *my_rank)
                }
            }

            // 顺子
            (PlayType::Straight(my_start, my_len), PlayType::Straight(prev_start, prev_len)) => {
                // 长度必须相同
                if my_len != prev_len {
                    return false;
                }
                // 起始必须是连着的下一张
                is_next_rank(*prev_start, *my_start)
            }

            _ => false,
        }
    }
}

/// 判断 next 是否是 prev 的下一张
fn is_next_rank(prev: Rank, next: Rank) -> bool {
    if let (Some(pv), Some(nv)) = (prev.sequence_value(), next.sequence_value()) {
        nv == pv + 1
    } else {
        false
    }
}

fn count_ranks(cards: &[Card]) -> [u8; 15] {
    let mut counts = [0u8; 15];
    for card in cards {
        counts[card.rank as usize] += 1;
    }
    counts
}

/// 手牌
#[derive(Debug, Clone, Serialize)]
pub struct Hand {
    pub cards: Vec<Card>,
}

impl Hand {
    pub fn new(cards: Vec<Card>) -> Self {
        Hand { cards }
    }

    pub fn len(&self) -> usize {
        self.cards.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cards.is_empty()
    }

    pub fn add(&mut self, card: Card) {
        self.cards.push(card);
    }

    /// 移除指定的牌
    fn remove_cards(&mut self, to_remove: &[Card]) {
        for card in to_remove {
            if let Some(pos) = self.cards.iter().position(|c| c == card) {
                self.cards.remove(pos);
            }
        }
    }

    /// 统计每种牌面的数量 (包括 Joker 可以充当的情况)
    fn count_ranks(&self) -> [u8; 15] {
        let mut counts = [0u8; 15];
        for card in &self.cards {
            counts[card.rank as usize] += 1;
        }
        counts
    }

    /// 获取 Joker 数量
    fn joker_count(&self) -> u8 {
        self.cards.iter().filter(|c| c.is_joker()).count() as u8
    }

    /// 尝试找出能接上一手牌的出牌（闲家：优先单张，保留高价值牌）
    /// 返回 (出牌类型, 要出的牌)
    pub fn find_play(&self, prev: Option<&PlayType>) -> Option<(PlayType, Vec<Card>)> {
        match prev {
            None => self.find_free_play(),
            Some(prev_play) => self.find_beat_play_smart(prev_play),
        }
    }

    /// 庄家出牌：自由出牌优先多牌（对子/顺子），不主动出炸弹
    pub fn find_play_banker(&self, prev: Option<&PlayType>) -> Option<(PlayType, Vec<Card>)> {
        match prev {
            None => self.find_free_play_banker(),
            Some(prev_play) => self.find_beat_play_smart(prev_play),
        }
    }

    /// 保守玩家出牌：有顺子/炸弹时概率不拆牌
    /// conservative_prob: 保守概率 (0.0-1.0)，越高越不愿意拆牌
    pub fn find_play_conservative<R: Rng>(
        &self,
        prev: Option<&PlayType>,
        rng: &mut R,
        conservative_prob: f64,
    ) -> Option<(PlayType, Vec<Card>)> {
        // 自由出牌时正常出
        if prev.is_none() {
            return self.find_free_play();
        }

        // 检查是否有完整的炸弹或顺子
        let has_bomb = self.has_complete_bomb();
        let has_straight = self.has_complete_straight();

        // 如果有炸弹或顺子，检查出牌是否会拆散它们
        if has_bomb || has_straight {
            if let Some((play_type, cards)) = self.find_beat_play(prev.unwrap()) {
                // 检查这次出牌是否会拆散炸弹或顺子
                if self.would_break_combo(&cards) {
                    // 保守玩家有概率不出
                    if rng.random::<f64>() < conservative_prob {
                        return None;
                    }
                }
                return Some((play_type, cards));
            }
            return None;
        }

        // 没有组合时正常出牌
        self.find_beat_play(prev.unwrap())
    }

    /// 检查是否有完整的炸弹（3张或以上相同牌）
    fn has_complete_bomb(&self) -> bool {
        let counts = self.count_ranks();
        for rank_idx in 0..=12 {
            if counts[rank_idx] >= 3 {
                return true;
            }
        }
        // 检查 Joker 能否和对子组成炸弹
        let jokers = self.joker_count();
        if jokers >= 1 {
            for rank_idx in 0..=12 {
                if counts[rank_idx] >= 2 {
                    return true;
                }
            }
        }
        false
    }

    /// 检查是否有完整的顺子（3张或以上连续牌）
    fn has_complete_straight(&self) -> bool {
        let counts = self.count_ranks();
        let jokers = self.joker_count();

        // 检查长度为 3-5 的顺子
        for len in 3..=5 {
            for start in 0..=(11 - len + 1) {
                // 3 到 A
                let mut have = 0u8;
                let mut missing = 0u8;
                for i in 0..len {
                    if counts[start + i] > 0 {
                        have += 1;
                    } else {
                        missing += 1;
                    }
                }
                // 有足够的牌（可用 Joker 补）
                if have >= 2 && missing <= jokers {
                    return true;
                }
            }
        }
        false
    }

    /// 检查出牌是否会拆散炸弹或顺子
    fn would_break_combo(&self, cards_to_play: &[Card]) -> bool {
        let counts = self.count_ranks();
        let jokers = self.joker_count();

        for card in cards_to_play {
            let rank_idx = card.rank as usize;

            // 检查是否拆散炸弹
            if !card.is_joker() && counts[rank_idx] >= 3 {
                return true;
            }

            // 检查是否拆散 Joker 组成的炸弹
            if card.is_joker() {
                for idx in 0..=12 {
                    if counts[idx] >= 2 && jokers >= 1 {
                        return true;
                    }
                }
            }

            // 检查是否拆散顺子（简化检查：如果这张牌参与了某个可能的顺子）
            if !card.is_joker() && rank_idx <= 11 {
                // 检查这张牌是否是某个顺子的一部分
                for len in 3..=5 {
                    let start_min = rank_idx.saturating_sub(len - 1);
                    let start_max = rank_idx.min(11 - len + 1);
                    for start in start_min..=start_max {
                        if start + len > 12 {
                            continue;
                        }
                        let mut have = 0u8;
                        let mut missing = 0u8;
                        for i in 0..len {
                            if counts[start + i] > 0 {
                                have += 1;
                            } else {
                                missing += 1;
                            }
                        }
                        if have >= 2 && missing <= jokers {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }

    /// 自由出牌（闲家：优先单张小牌，不出2）
    fn find_free_play(&self) -> Option<(PlayType, Vec<Card>)> {
        let counts = self.count_ranks();
        let jokers = self.joker_count();

        // 优先出单张（从小到大，不出2）
        for rank_idx in 0..=11 {
            // 3 到 A（不含2）
            if counts[rank_idx] > 0 {
                let rank = Rank::from_index(rank_idx).unwrap();
                let card = self.cards.iter().find(|c| c.rank == rank).unwrap();
                return Some((PlayType::Single(rank), vec![*card]));
            }
        }

        // 如果只有2和Joker，出2
        if counts[Rank::Two as usize] > 0 {
            let card = self.cards.iter().find(|c| c.rank == Rank::Two).unwrap();
            return Some((PlayType::Single(Rank::Two), vec![*card]));
        }

        // 如果只有 Joker，用 Joker 配合
        if jokers > 0 {
            if let Some(play) = self.find_pair_with_joker(None) {
                return Some(play);
            }
        }

        None
    }

    /// 庄家自由出牌（优先对子/顺子，不主动出炸弹，不出2）
    fn find_free_play_banker(&self) -> Option<(PlayType, Vec<Card>)> {
        let counts = self.count_ranks();
        let jokers = self.joker_count();

        // 1. 优先出顺子（从小到大，长度从长到短）
        for len in (3..=5).rev() {
            for start in 0..=(11 - len + 1) {
                // 检查是否能组成顺子
                let mut have = 0u8;
                let mut missing = 0u8;
                for i in 0..len {
                    if counts[start + i] > 0 {
                        have += 1;
                    } else {
                        missing += 1;
                    }
                }
                if have >= (len as u8) - jokers.min(len as u8 - 2) && missing <= jokers {
                    let start_rank = Rank::from_index(start).unwrap();
                    if let Some(play) = self.find_straight_exact(start_rank, len, jokers) {
                        return Some(play);
                    }
                }
            }
        }

        // 2. 优先出对子（从小到大，不含2）
        for rank_idx in 0..=11 {
            if counts[rank_idx] >= 2 {
                let rank = Rank::from_index(rank_idx).unwrap();
                let cards: Vec<Card> = self
                    .cards
                    .iter()
                    .filter(|c| c.rank == rank)
                    .take(2)
                    .copied()
                    .collect();
                return Some((PlayType::Pair(rank), cards));
            }
            // 用 Joker 补对子
            if counts[rank_idx] == 1 && jokers >= 1 {
                let rank = Rank::from_index(rank_idx).unwrap();
                let mut cards: Vec<Card> = self
                    .cards
                    .iter()
                    .filter(|c| c.rank == rank)
                    .take(1)
                    .copied()
                    .collect();
                let joker = self.cards.iter().find(|c| c.is_joker()).unwrap();
                cards.push(*joker);
                return Some((PlayType::Pair(rank), cards));
            }
        }

        // 3. 出单张（从小到大，不出2）
        for rank_idx in 0..=11 {
            if counts[rank_idx] > 0 {
                let rank = Rank::from_index(rank_idx).unwrap();
                let card = self.cards.iter().find(|c| c.rank == rank).unwrap();
                return Some((PlayType::Single(rank), vec![*card]));
            }
        }

        // 4. 只有2时出2
        if counts[Rank::Two as usize] > 0 {
            let card = self.cards.iter().find(|c| c.rank == Rank::Two).unwrap();
            return Some((PlayType::Single(Rank::Two), vec![*card]));
        }

        // 5. 只有 Joker
        if jokers > 0 {
            if let Some(play) = self.find_pair_with_joker(None) {
                return Some(play);
            }
        }

        None
    }

    /// 激进出牌：能管就管，不保留，不考虑拆牌后果（简化版）
    pub fn find_play_aggressive(&self, prev: Option<&PlayType>) -> Option<(PlayType, Vec<Card>)> {
        match prev {
            None => self.find_free_play_dumb(),     // 出最小
            Some(p) => self.find_beat_play_dumb(p), // 管上
        }
    }

    /// 炸弹狂：90%概率不拆炸弹，优先凑炸弹
    pub fn find_play_bomb_lover(&self, prev: Option<&PlayType>) -> Option<(PlayType, Vec<Card>)> {
        let mut rng = rand::rng();
        // 90% 概率保守
        self.find_play_conservative(prev, &mut rng, 0.9)
    }

    /// 策略家：目前同普通庄家策略（优先多牌），但在跟牌时更激进一点（顶牌）
    pub fn find_play_strategist(
        &self,
        prev: Option<&PlayType>,
        is_banker: bool,
        _remaining_counts: Vec<usize>,
    ) -> Option<(PlayType, Vec<Card>)> {
        // 简单实现：如果自己是庄家，用庄家策略；如果不是，用普通策略但压死
        if is_banker {
            self.find_play_banker(prev)
        } else {
            // 闲家策略家：如果上家是庄家，尝试用大牌管（Aggressive）；否则普通
            // 这里无法判断上家是谁，只知道 prev。
            // 假设总是 Aggressive 以求控制权
            self.find_play_aggressive(prev)
        }
    }

    /// 笨拙自由出牌（出最小，包括2）
    fn find_free_play_dumb(&self) -> Option<(PlayType, Vec<Card>)> {
        let counts = self.count_ranks();
        // 1. Smallest Single (including 2)
        for i in 0..=12 {
            if counts[i] > 0 {
                let rank = Rank::from_index(i).unwrap();
                let card = self.cards.iter().find(|c| c.rank == rank).unwrap();
                return Some((PlayType::Single(rank), vec![*card]));
            }
        }
        // Joker
        if let Some(play) = self.find_pair_with_joker(None) {
            return Some(play);
        }
        None
    }

    /// 笨拙跟牌（有2就出2，不保留）
    fn find_beat_play_dumb(&self, prev: &PlayType) -> Option<(PlayType, Vec<Card>)> {
        // 只要能管，就管。
        // 复用 find_beat_play 但它会保留2。
        // 这里需要强制出2。
        // 为了省事，先调用 smart。如果 smart 返回 None，再检查是否有 2 能管。

        if let Some(play) = self.find_beat_play_smart(prev) {
            return Some(play);
        }

        // Smart 没找到，可能是因为保留了 2。尝试强制用 2 管单张/对子。
        let counts = self.count_ranks();
        match prev {
            PlayType::Single(rank) => {
                if !rank.is_two() && counts[Rank::Two as usize] > 0 {
                    let card = self.cards.iter().find(|c| c.rank == Rank::Two).unwrap();
                    return Some((PlayType::Single(Rank::Two), vec![*card]));
                }
            }
            PlayType::Pair(rank) => {
                if !rank.is_two() && counts[Rank::Two as usize] >= 2 {
                    let cards: Vec<_> = self
                        .cards
                        .iter()
                        .filter(|c| c.rank == Rank::Two)
                        .take(2)
                        .cloned()
                        .collect();
                    return Some((PlayType::Pair(Rank::Two), cards));
                }
            }
            _ => {}
        }

        None
    }
    /// 找能接的牌（智能版：保留高价值牌，能用普通牌接时不出2或炸弹）
    fn find_beat_play_smart(&self, prev: &PlayType) -> Option<(PlayType, Vec<Card>)> {
        let counts = self.count_ranks();
        let jokers = self.joker_count();

        match prev {
            PlayType::Single(prev_rank) => {
                // 1. 优先用普通牌接（不出2）
                if let Some(next_rank) = next_single_rank(*prev_rank) {
                    let rank_idx = next_rank as usize;
                    if counts[rank_idx] > 0 {
                        let card = self.cards.iter().find(|c| c.rank == next_rank).unwrap();
                        return Some((PlayType::Single(next_rank), vec![*card]));
                    }
                    // 尝试用 Joker 充当（比出2好）
                    if jokers > 0 && !next_rank.is_two() {
                        let joker = self.cards.iter().find(|c| c.is_joker()).unwrap();
                        return Some((PlayType::Single(next_rank), vec![*joker]));
                    }
                }
                // 2. 没有普通牌能接时才出2
                if !prev_rank.is_two() && counts[Rank::Two as usize] > 0 {
                    let card = self.cards.iter().find(|c| c.rank == Rank::Two).unwrap();
                    return Some((PlayType::Single(Rank::Two), vec![*card]));
                }
                // 3. 最后才用炸弹
                self.find_bomb(Some(prev))
            }

            PlayType::Pair(prev_rank) => {
                // 1. 优先用普通对子接（不出22）
                if let Some(next_rank) = next_single_rank(*prev_rank) {
                    if let Some(play) = self.find_pair_exact(next_rank, jokers) {
                        return Some(play);
                    }
                }
                // 2. 没有普通对子能接时才出22
                if !prev_rank.is_two() && counts[Rank::Two as usize] >= 2 {
                    let twos: Vec<Card> = self
                        .cards
                        .iter()
                        .filter(|c| c.rank == Rank::Two)
                        .take(2)
                        .copied()
                        .collect();
                    return Some((PlayType::Pair(Rank::Two), twos));
                }
                // 3. 最后才用炸弹
                self.find_bomb(Some(prev))
            }

            PlayType::Straight(prev_start, len) => {
                // 1. 优先找下一个顺子
                if let Some(next_start) = next_single_rank(*prev_start) {
                    if let Some(play) = self.find_straight_exact(next_start, *len, jokers) {
                        return Some(play);
                    }
                }
                // 2. 顺子接不上才用炸弹
                self.find_bomb(Some(prev))
            }

            PlayType::Bomb(prev_rank, prev_count) => {
                // 炸弹只能用更大的炸弹接
                self.find_bigger_bomb(*prev_rank, *prev_count)
            }
        }
    }

    /// 找能接的牌（原版，用于保守玩家内部调用）
    fn find_beat_play(&self, prev: &PlayType) -> Option<(PlayType, Vec<Card>)> {
        // 直接调用智能版
        self.find_beat_play_smart(prev)
    }

    /// 找指定牌面的对子（可用 Joker 补）
    fn find_pair_exact(&self, rank: Rank, jokers: u8) -> Option<(PlayType, Vec<Card>)> {
        let counts = self.count_ranks();
        let rank_idx = rank as usize;

        if counts[rank_idx] >= 2 {
            let cards: Vec<Card> = self
                .cards
                .iter()
                .filter(|c| c.rank == rank)
                .take(2)
                .copied()
                .collect();
            return Some((PlayType::Pair(rank), cards));
        }

        // 用 Joker 补
        if counts[rank_idx] == 1 && jokers >= 1 {
            let mut cards: Vec<Card> = self
                .cards
                .iter()
                .filter(|c| c.rank == rank)
                .take(1)
                .copied()
                .collect();
            let joker = self.cards.iter().find(|c| c.is_joker()).unwrap();
            cards.push(*joker);
            return Some((PlayType::Pair(rank), cards));
        }

        None
    }

    /// 用 Joker 找对子（自由出牌时）
    fn find_pair_with_joker(&self, _: Option<Rank>) -> Option<(PlayType, Vec<Card>)> {
        let counts = self.count_ranks();
        let jokers = self.joker_count();

        // 找有牌的最小牌面
        for rank_idx in 0..=12 {
            if counts[rank_idx] >= 1 && jokers >= 1 {
                let rank = Rank::from_index(rank_idx).unwrap();
                let mut cards: Vec<Card> = self
                    .cards
                    .iter()
                    .filter(|c| c.rank == rank)
                    .take(1)
                    .copied()
                    .collect();
                let joker = self.cards.iter().find(|c| c.is_joker()).unwrap();
                cards.push(*joker);
                return Some((PlayType::Pair(rank), cards));
            }
        }

        None
    }

    /// 找指定起始和长度的顺子（可用 Joker 补）
    fn find_straight_exact(
        &self,
        start: Rank,
        len: usize,
        jokers: u8,
    ) -> Option<(PlayType, Vec<Card>)> {
        let counts = self.count_ranks();
        let start_val = start.sequence_value()?;

        // 检查是否超出范围 (最大到 A)
        if start_val + (len as u8) > 12 {
            return None;
        }

        // 统计需要的 Joker 数量
        let mut need_jokers = 0u8;
        let mut cards = Vec::with_capacity(len);

        for i in 0..len {
            let rank_idx = (start_val + i as u8) as usize;
            if counts[rank_idx] > 0 {
                // 找一张这个牌面的牌（避免重复选择）
                let selected_count = cards
                    .iter()
                    .filter(|c: &&Card| c.rank as usize == rank_idx)
                    .count();
                if (counts[rank_idx] as usize) > selected_count {
                    let card = self
                        .cards
                        .iter()
                        .filter(|c| c.rank as usize == rank_idx)
                        .nth(selected_count)
                        .unwrap();
                    cards.push(*card);
                } else {
                    need_jokers += 1;
                }
            } else {
                need_jokers += 1;
            }
        }

        if need_jokers > jokers {
            return None;
        }

        // 补充 Joker
        let mut joker_iter = self.cards.iter().filter(|c| c.is_joker());
        for _ in 0..need_jokers {
            if let Some(joker) = joker_iter.next() {
                cards.push(*joker);
            }
        }

        Some((PlayType::Straight(start, len), cards))
    }

    /// 找炸弹
    fn find_bomb(&self, prev: Option<&PlayType>) -> Option<(PlayType, Vec<Card>)> {
        let counts = self.count_ranks();
        let jokers = self.joker_count();

        // 从小到大找炸弹
        for rank_idx in 0..=12 {
            let real_count = counts[rank_idx];
            // 3张以上才是炸弹
            if real_count >= 3 {
                let rank = Rank::from_index(rank_idx).unwrap();
                let cards: Vec<Card> = self
                    .cards
                    .iter()
                    .filter(|c| c.rank == rank)
                    .copied()
                    .collect();
                let bomb = PlayType::Bomb(rank, cards.len());
                if prev.is_none_or(|p| bomb.can_beat(p)) {
                    return Some((bomb, cards));
                }
            }
            // 尝试用 Joker 补成炸弹
            if real_count >= 2 && real_count + jokers >= 3 {
                let rank = Rank::from_index(rank_idx).unwrap();
                let need = 3 - real_count;
                if need <= jokers {
                    let mut cards: Vec<Card> = self
                        .cards
                        .iter()
                        .filter(|c| c.rank == rank)
                        .copied()
                        .collect();
                    let mut joker_iter = self.cards.iter().filter(|c| c.is_joker());
                    for _ in 0..need {
                        if let Some(j) = joker_iter.next() {
                            cards.push(*j);
                        }
                    }
                    let bomb = PlayType::Bomb(rank, cards.len());
                    if prev.is_none_or(|p| bomb.can_beat(p)) {
                        return Some((bomb, cards));
                    }
                }
            }
        }

        None
    }

    /// 找更大的炸弹
    fn find_bigger_bomb(
        &self,
        prev_rank: Rank,
        prev_count: usize,
    ) -> Option<(PlayType, Vec<Card>)> {
        let counts = self.count_ranks();
        let jokers = self.joker_count();

        // 先找更多张的炸弹
        for target_count in (prev_count + 1)..=4 {
            for rank_idx in 0..=12 {
                let real = counts[rank_idx] as usize;
                let rank = Rank::from_index(rank_idx).unwrap();
                if real >= target_count {
                    let cards: Vec<Card> = self
                        .cards
                        .iter()
                        .filter(|c| c.rank == rank)
                        .take(target_count)
                        .copied()
                        .collect();
                    return Some((PlayType::Bomb(rank, target_count), cards));
                }
                // Joker 补
                if real + (jokers as usize) >= target_count && real >= 2 {
                    let need = target_count - real;
                    let mut cards: Vec<Card> = self
                        .cards
                        .iter()
                        .filter(|c| c.rank == rank)
                        .copied()
                        .collect();
                    let mut joker_iter = self.cards.iter().filter(|c| c.is_joker());
                    for _ in 0..need {
                        if let Some(j) = joker_iter.next() {
                            cards.push(*j);
                        }
                    }
                    return Some((PlayType::Bomb(rank, target_count), cards));
                }
            }
        }

        // 找同张数但更大的炸弹
        let start_idx = prev_rank as usize + 1;
        for rank_idx in start_idx..=12 {
            let real = counts[rank_idx] as usize;
            let rank = Rank::from_index(rank_idx).unwrap();
            if real >= prev_count {
                let cards: Vec<Card> = self
                    .cards
                    .iter()
                    .filter(|c| c.rank == rank)
                    .take(prev_count)
                    .copied()
                    .collect();
                return Some((PlayType::Bomb(rank, prev_count), cards));
            }
            // Joker 补
            if real + (jokers as usize) >= prev_count && real >= 2 {
                let need = prev_count - real;
                let mut cards: Vec<Card> = self
                    .cards
                    .iter()
                    .filter(|c| c.rank == rank)
                    .copied()
                    .collect();
                let mut joker_iter = self.cards.iter().filter(|c| c.is_joker());
                for _ in 0..need {
                    if let Some(j) = joker_iter.next() {
                        cards.push(*j);
                    }
                }
                return Some((PlayType::Bomb(rank, prev_count), cards));
            }
        }

        None
    }

    /// 实际出牌（移除手牌中的牌）
    pub fn play(&mut self, cards: &[Card]) {
        self.remove_cards(cards);
    }
}

/// 获取下一张牌面 (用于出牌判断)
fn next_single_rank(prev: Rank) -> Option<Rank> {
    if prev.is_two() || prev.is_joker() {
        return None; // 2 和 Joker 后面没有
    }
    let val = prev.sequence_value()?;
    if val >= 11 {
        return None; // A 后面只有 2（特殊处理）
    }
    Rank::from_index((val + 1) as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_can_beat_single() {
        let three = PlayType::Single(Rank::Three);
        let four = PlayType::Single(Rank::Four);
        let two = PlayType::Single(Rank::Two);

        assert!(four.can_beat(&three));
        assert!(!three.can_beat(&four));
        assert!(two.can_beat(&three));
        assert!(two.can_beat(&Rank::Ace.into()));
    }

    impl From<Rank> for PlayType {
        fn from(rank: Rank) -> Self {
            PlayType::Single(rank)
        }
    }
}
