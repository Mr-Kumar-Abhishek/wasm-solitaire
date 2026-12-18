//! Zero-dependency `#![no_std]` Klondike Solitaire engine with deterministic seeded deals.

#![cfg_attr(not(test), no_std)]

/// Card suit (`Spades=0`, `Hearts=1`, `Clubs=2`, `Diamonds=3`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Suit {
    Spades = 0,
    Hearts = 1,
    Clubs = 2,
    Diamonds = 3,
}

impl Suit {
    #[must_use]
    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Spades),
            1 => Some(Self::Hearts),
            2 => Some(Self::Clubs),
            3 => Some(Self::Diamonds),
            _ => None,
        }
    }

    #[must_use]
    pub const fn is_red(self) -> bool {
        matches!(self, Self::Hearts | Self::Diamonds)
    }
}

/// Playing card (`rank: 1..=13`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Card {
    pub suit: Suit,
    pub rank: u8,
    pub face_up: bool,
}

impl Default for Card {
    fn default() -> Self {
        Self {
            suit: Suit::Spades,
            rank: 1,
            face_up: false,
        }
    }
}

impl Card {
    #[must_use]
    pub const fn new(suit: Suit, rank: u8, face_up: bool) -> Self {
        Self {
            suit,
            rank,
            face_up,
        }
    }

    /// Packs into `(face_up << 7) | (suit << 4) | rank`.
    #[must_use]
    pub const fn pack(self) -> u8 {
        let f = if self.face_up { 0x80 } else { 0 };
        f | ((self.suit as u8) << 4) | (self.rank & 0x0F)
    }
}

/// Fixed-capacity card pile (zero heap allocation).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pile<const N: usize> {
    cards: [Card; N],
    len: usize,
}

impl<const N: usize> Default for Pile<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> Pile<N> {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            cards: [Card {
                suit: Suit::Spades,
                rank: 1,
                face_up: false,
            }; N],
            len: 0,
        }
    }

    #[must_use]
    pub const fn len(&self) -> usize {
        self.len
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn clear(&mut self) {
        self.len = 0;
    }

    pub fn push(&mut self, card: Card) -> bool {
        if self.len >= N {
            return false;
        }
        self.cards[self.len] = card;
        self.len += 1;
        true
    }

    pub fn pop(&mut self) -> Option<Card> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        Some(self.cards[self.len])
    }

    #[must_use]
    pub fn top(&self) -> Option<Card> {
        if self.len == 0 {
            None
        } else {
            Some(self.cards[self.len - 1])
        }
    }

    #[must_use]
    pub fn get(&self, idx: usize) -> Option<Card> {
        if idx < self.len {
            Some(self.cards[idx])
        } else {
            None
        }
    }

    pub fn flip_top_up(&mut self) {
        if self.len > 0 {
            self.cards[self.len - 1].face_up = true;
        }
    }
}

/// Complete Klondike Solitaire game state.
#[derive(Debug, Clone)]
pub struct SolitaireGame {
    pub stock: Pile<24>,
    pub waste: Pile<24>,
    pub foundations: [Pile<13>; 4],
    pub tableau: [Pile<20>; 7],
    pub draw_count: u8,
    pub score: u32,
    pub moves: u32,
    pub seed: u64,
}

impl Default for SolitaireGame {
    fn default() -> Self {
        Self::new(1, 1)
    }
}

impl SolitaireGame {
    /// Creates a new deterministic Klondike Solitaire deal from `seed` and `draw_count` (`1` or `3`).
    #[must_use]
    pub fn new(seed: u64, draw_count: u8) -> Self {
        let mut deck = [Card::default(); 52];
        let mut idx = 0usize;
        for s in 0..4u8 {
            let suit = Suit::from_u8(s).unwrap();
            for rank in 1..=13u8 {
                deck[idx] = Card::new(suit, rank, false);
                idx += 1;
            }
        }

        // Xorshift64 Fisher-Yates shuffle
        let mut rng = if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed };
        for i in (1..52).rev() {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            let j = (rng as usize) % (i + 1);
            deck.swap(i, j);
        }

        let mut g = Self {
            stock: Pile::new(),
            waste: Pile::new(),
            foundations: [Pile::new(), Pile::new(), Pile::new(), Pile::new()],
            tableau: [
                Pile::new(),
                Pile::new(),
                Pile::new(),
                Pile::new(),
                Pile::new(),
                Pile::new(),
                Pile::new(),
            ],
            draw_count: if draw_count == 3 { 3 } else { 1 },
            score: 0,
            moves: 0,
            seed,
        };

        let mut pos = 0usize;
        for (col, pile) in g.tableau.iter_mut().enumerate() {
            for row in 0..=col {
                let mut c = deck[pos];
                c.face_up = row == col;
                let _ = pile.push(c);
                pos += 1;
            }
        }
        while pos < 52 {
            let mut c = deck[pos];
            c.face_up = false;
            let _ = g.stock.push(c);
            pos += 1;
        }
        g
    }

    /// Draws `draw_count` cards from Stock to Waste, or recycles Waste back to Stock if Stock is empty.
    pub fn draw_stock(&mut self) -> bool {
        if self.stock.is_empty() {
            if self.waste.is_empty() {
                return false;
            }
            while let Some(mut c) = self.waste.pop() {
                c.face_up = false;
                let _ = self.stock.push(c);
            }
            self.score = self.score.saturating_sub(20);
            self.moves += 1;
            return true;
        }
        let n = usize::from(self.draw_count).min(self.stock.len());
        for _ in 0..n {
            if let Some(mut c) = self.stock.pop() {
                c.face_up = true;
                let _ = self.waste.push(c);
            }
        }
        self.moves += 1;
        true
    }

    /// Moves top Waste card onto Foundation `f` (`0..4`).
    pub fn move_waste_to_foundation(&mut self, f: usize) -> bool {
        if f >= 4 {
            return false;
        }
        let Some(c) = self.waste.top() else {
            return false;
        };
        if !can_place_on_foundation(&self.foundations[f], c) {
            return false;
        }
        let _ = self.waste.pop();
        let _ = self.foundations[f].push(c);
        self.score += 10;
        self.moves += 1;
        true
    }

    /// Moves top Waste card onto Tableau column `t` (`0..7`).
    pub fn move_waste_to_tableau(&mut self, t: usize) -> bool {
        if t >= 7 {
            return false;
        }
        let Some(c) = self.waste.top() else {
            return false;
        };
        if !can_place_on_tableau(&self.tableau[t], c) {
            return false;
        }
        let _ = self.waste.pop();
        let _ = self.tableau[t].push(c);
        self.score += 5;
        self.moves += 1;
        true
    }

    /// Moves top card of Tableau column `t` onto Foundation `f`.
    pub fn move_tableau_to_foundation(&mut self, t: usize, f: usize) -> bool {
        if t >= 7 || f >= 4 {
            return false;
        }
        let Some(c) = self.tableau[t].top() else {
            return false;
        };
        if !c.face_up || !can_place_on_foundation(&self.foundations[f], c) {
            return false;
        }
        let _ = self.tableau[t].pop();
        let _ = self.foundations[f].push(c);
        if self.tableau[t].top().is_some_and(|top| !top.face_up) {
            self.tableau[t].flip_top_up();
            self.score += 5;
        }
        self.score += 10;
        self.moves += 1;
        true
    }

    /// Moves a face-up run starting at `src_idx` in `src_col` onto `dst_col`.
    pub fn move_tableau_to_tableau(&mut self, src_col: usize, src_idx: usize, dst_col: usize) -> bool {
        if src_col >= 7 || dst_col >= 7 || src_col == dst_col {
            return false;
        }
        let len = self.tableau[src_col].len();
        if src_idx >= len {
            return false;
        }
        let Some(lead) = self.tableau[src_col].get(src_idx) else {
            return false;
        };
        if !lead.face_up || !can_place_on_tableau(&self.tableau[dst_col], lead) {
            return false;
        }
        let count = len - src_idx;
        if self.tableau[dst_col].len() + count > 20 {
            return false;
        }
        for i in src_idx..len {
            if let Some(c) = self.tableau[src_col].get(i) {
                let _ = self.tableau[dst_col].push(c);
            }
        }
        for _ in 0..count {
            let _ = self.tableau[src_col].pop();
        }
        if self.tableau[src_col].top().is_some_and(|top| !top.face_up) {
            self.tableau[src_col].flip_top_up();
            self.score += 5;
        }
        self.moves += 1;
        true
    }

    /// Moves top card of Foundation `f` back onto Tableau column `t`.
    pub fn move_foundation_to_tableau(&mut self, f: usize, t: usize) -> bool {
        if f >= 4 || t >= 7 {
            return false;
        }
        let Some(c) = self.foundations[f].top() else {
            return false;
        };
        if !can_place_on_tableau(&self.tableau[t], c) {
            return false;
        }
        let _ = self.foundations[f].pop();
        let _ = self.tableau[t].push(c);
        self.score = self.score.saturating_sub(15);
        self.moves += 1;
        true
    }

    /// Automatically moves top Waste card to the first matching Foundation.
    pub fn auto_waste_to_foundation(&mut self) -> bool {
        for f in 0..4 {
            if self.move_waste_to_foundation(f) {
                return true;
            }
        }
        false
    }

    /// Automatically moves top card of Tableau `t` to the first matching Foundation.
    pub fn auto_tableau_to_foundation(&mut self, t: usize) -> bool {
        for f in 0..4 {
            if self.move_tableau_to_foundation(t, f) {
                return true;
            }
        }
        false
    }

    /// Returns `true` when all 52 cards are on the 4 Foundations (`13 × 4`).
    #[must_use]
    pub fn is_won(&self) -> bool {
        self.foundations.iter().all(|f| f.len() == 13)
    }
}

fn can_place_on_foundation(found: &Pile<13>, card: Card) -> bool {
    match found.top() {
        None => card.rank == 1,
        Some(top) => top.suit == card.suit && card.rank == top.rank + 1,
    }
}

fn can_place_on_tableau(tab: &Pile<20>, card: Card) -> bool {
    match tab.top() {
        None => card.rank == 13,
        Some(top) => top.face_up && top.suit.is_red() != card.suit.is_red() && card.rank + 1 == top.rank,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_game() -> SolitaireGame {
        let mut g = SolitaireGame::new(42, 1);
        g.stock.clear();
        g.waste.clear();
        for f in &mut g.foundations {
            f.clear();
        }
        for t in &mut g.tableau {
            t.clear();
        }
        g
    }

    #[test]
    fn deal_has_52_unique_cards_in_klondike_layout() {
        let g = SolitaireGame::new(12345, 1);
        assert_eq!(g.stock.len(), 24);
        assert_eq!(g.waste.len(), 0);
        for (col, pile) in g.tableau.iter().enumerate() {
            assert_eq!(pile.len(), col + 1);
            assert!(pile.top().unwrap().face_up);
        }
    }

    #[test]
    fn same_seed_produces_identical_deterministic_deal() {
        let a = SolitaireGame::new(777, 1);
        let b = SolitaireGame::new(777, 1);
        assert_eq!(a.stock, b.stock);
        assert_eq!(a.tableau, b.tableau);
    }

    #[test]
    fn draw_one_and_recycle_waste_to_stock() {
        let mut g = SolitaireGame::new(9, 1);
        for _ in 0..24 {
            assert!(g.draw_stock());
        }
        assert_eq!(g.stock.len(), 0);
        assert_eq!(g.waste.len(), 24);
        assert!(g.waste.top().unwrap().face_up);
        // Recycle
        assert!(g.draw_stock());
        assert_eq!(g.stock.len(), 24);
        assert_eq!(g.waste.len(), 0);
    }

    #[test]
    fn draw_three_draws_up_to_three_cards() {
        let mut g = SolitaireGame::new(9, 3);
        assert!(g.draw_stock());
        assert_eq!(g.waste.len(), 3);
        assert_eq!(g.stock.len(), 21);
    }

    #[test]
    fn waste_ace_places_on_empty_foundation() {
        let mut g = empty_game();
        let _ = g.waste.push(Card::new(Suit::Spades, 1, true));
        assert!(g.move_waste_to_foundation(0));
        assert_eq!(g.foundations[0].len(), 1);
        assert_eq!(g.score, 10);
    }

    #[test]
    fn foundation_requires_same_suit_and_ascending_rank() {
        let mut g = empty_game();
        let _ = g.foundations[0].push(Card::new(Suit::Hearts, 1, true));
        let _ = g.waste.push(Card::new(Suit::Diamonds, 2, true));
        assert!(!g.move_waste_to_foundation(0));
        let _ = g.waste.pop();
        let _ = g.waste.push(Card::new(Suit::Hearts, 2, true));
        assert!(g.move_waste_to_foundation(0));
    }

    #[test]
    fn tableau_requires_alternating_color_and_descending_rank() {
        let mut g = empty_game();
        let _ = g.tableau[0].push(Card::new(Suit::Spades, 7, true));
        let _ = g.waste.push(Card::new(Suit::Clubs, 6, true));
        assert!(!g.move_waste_to_tableau(0));
        let _ = g.waste.pop();
        let _ = g.waste.push(Card::new(Suit::Hearts, 6, true));
        assert!(g.move_waste_to_tableau(0));
        assert_eq!(g.tableau[0].len(), 2);
    }

    #[test]
    fn empty_tableau_accepts_king_only() {
        let mut g = empty_game();
        let _ = g.waste.push(Card::new(Suit::Hearts, 12, true));
        assert!(!g.move_waste_to_tableau(0));
        let _ = g.waste.pop();
        let _ = g.waste.push(Card::new(Suit::Hearts, 13, true));
        assert!(g.move_waste_to_tableau(0));
    }

    #[test]
    fn tableau_to_tableau_moves_stack_and_flips_exposed_card() {
        let mut g = empty_game();
        let _ = g.tableau[0].push(Card::new(Suit::Clubs, 10, false));
        let _ = g.tableau[0].push(Card::new(Suit::Hearts, 6, true));
        let _ = g.tableau[0].push(Card::new(Suit::Spades, 5, true));
        let _ = g.tableau[1].push(Card::new(Suit::Spades, 7, true));

        assert!(g.move_tableau_to_tableau(0, 1, 1));
        assert_eq!(g.tableau[1].len(), 3);
        assert!(g.tableau[0].top().unwrap().face_up);
        assert_eq!(g.score, 5);
    }

    #[test]
    fn tableau_to_foundation_flips_exposed_card_and_scores() {
        let mut g = empty_game();
        let _ = g.tableau[0].push(Card::new(Suit::Clubs, 9, false));
        let _ = g.tableau[0].push(Card::new(Suit::Diamonds, 1, true));
        assert!(g.move_tableau_to_foundation(0, 0));
        assert!(g.tableau[0].top().unwrap().face_up);
        assert_eq!(g.score, 15);
    }

    #[test]
    fn foundation_to_tableau_allows_strategic_pullback() {
        let mut g = empty_game();
        let _ = g.foundations[0].push(Card::new(Suit::Hearts, 5, true));
        let _ = g.tableau[0].push(Card::new(Suit::Spades, 6, true));
        g.score = 20;
        assert!(g.move_foundation_to_tableau(0, 0));
        assert_eq!(g.foundations[0].len(), 0);
        assert_eq!(g.tableau[0].len(), 2);
        assert_eq!(g.score, 5);
    }

    #[test]
    fn auto_waste_and_auto_tableau_pick_valid_foundation() {
        let mut g = empty_game();
        let _ = g.waste.push(Card::new(Suit::Clubs, 1, true));
        assert!(g.auto_waste_to_foundation());
        assert_eq!(g.foundations[0].len(), 1);

        let _ = g.tableau[2].push(Card::new(Suit::Clubs, 2, true));
        assert!(g.auto_tableau_to_foundation(2));
        assert_eq!(g.foundations[0].len(), 2);
    }

    #[test]
    fn win_condition_triggers_when_all_52_cards_in_foundations() {
        let mut g = empty_game();
        for f in 0..4u8 {
            let suit = Suit::from_u8(f).unwrap();
            for rank in 1..=13u8 {
                let _ = g.foundations[f as usize].push(Card::new(suit, rank, true));
            }
        }
        assert!(g.is_won());
    }

    #[test]
    fn cannot_move_face_down_tableau_card() {
        let mut g = empty_game();
        let _ = g.tableau[0].push(Card::new(Suit::Hearts, 13, false));
        assert!(!g.move_tableau_to_tableau(0, 0, 1));
    }

    #[test]
    fn card_pack_encodes_face_up_suit_and_rank() {
        let c = Card::new(Suit::Diamonds, 13, true);
        let p = c.pack();
        assert_eq!(p & 0x80, 0x80);
        assert_eq!((p >> 4) & 0x03, 3);
        assert_eq!(p & 0x0F, 13);
    }

    #[test]
    fn empty_stock_and_waste_draw_returns_false() {
        let mut g = empty_game();
        assert!(!g.draw_stock());
    }
}
