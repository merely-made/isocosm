use serde::{Deserialize, Serialize};

use crate::map::TokenId;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TurnList {
    entries: Vec<TokenId>,
    active: usize,
    #[serde(default)]
    round: u64,
}

impl TurnList {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn entries(&self) -> &[TokenId] {
        &self.entries
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn contains(&self, id: TokenId) -> bool {
        self.entries.contains(&id)
    }

    pub fn active(&self) -> Option<TokenId> {
        self.entries.get(self.active).copied()
    }

    pub fn add(&mut self, id: TokenId) {
        if !self.contains(id) {
            self.entries.push(id);
        }
    }

    pub fn round(&self) -> u64 {
        self.round
    }

    pub fn set_order(&mut self, entries: Vec<TokenId>) {
        self.entries = entries;
        self.active = 0;
        self.round = 0;
    }

    pub fn remove(&mut self, id: TokenId) {
        let Some(pos) = self.entries.iter().position(|&e| e == id) else {
            return;
        };
        self.entries.remove(pos);
        if self.entries.is_empty() {
            self.active = 0;
        } else if pos < self.active {
            self.active -= 1;
        } else if self.active >= self.entries.len() {
            self.active = 0;
        }
    }

    pub fn advance(&mut self) {
        if !self.entries.is_empty() {
            self.active = (self.active + 1) % self.entries.len();
            if self.active == 0 {
                self.round += 1;
            }
        }
    }

    pub fn advance_skipping(&mut self, skip: impl Fn(TokenId) -> bool) {
        if self.entries.is_empty() {
            return;
        }
        for _ in 0..self.entries.len() {
            self.advance();
            if !self.active().is_some_and(&skip) {
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advance_wraps_rounds() {
        let mut t = TurnList::new();
        for i in 1..=3 {
            t.add(TokenId(i));
        }
        assert_eq!(t.active(), Some(TokenId(1)));
        t.advance();
        t.advance();
        assert_eq!(t.active(), Some(TokenId(3)));
        t.advance();
        assert_eq!(t.active(), Some(TokenId(1)));
    }

    #[test]
    fn remove_keeps_the_active_token_stable() {
        let mut t = TurnList::new();
        for i in 1..=4 {
            t.add(TokenId(i));
        }
        t.advance();
        t.remove(TokenId(1));
        assert_eq!(t.active(), Some(TokenId(2)));
        t.remove(TokenId(2));
        assert_eq!(t.active(), Some(TokenId(3)));
        t.remove(TokenId(4));
        assert_eq!(t.active(), Some(TokenId(3)));
        t.remove(TokenId(3));
        assert_eq!(t.active(), None);
        t.advance();
    }

    #[test]
    fn set_order_replaces_and_resets_active() {
        let mut t = TurnList::new();
        for i in 1..=3 {
            t.add(TokenId(i));
        }
        t.advance();
        t.set_order(vec![TokenId(9), TokenId(8), TokenId(7)]);
        assert_eq!(t.entries(), &[TokenId(9), TokenId(8), TokenId(7)]);
        assert_eq!(t.active(), Some(TokenId(9)));
    }

    #[test]
    fn advance_skips_the_fallen() {
        let mut t = TurnList::new();
        for i in 1..=4 {
            t.add(TokenId(i));
        }
        let down = |id: TokenId| id == TokenId(2) || id == TokenId(3);
        assert_eq!(t.active(), Some(TokenId(1)));
        t.advance_skipping(down);
        assert_eq!(t.active(), Some(TokenId(4)));
        t.advance_skipping(down);
        assert_eq!(t.active(), Some(TokenId(1)));
    }

    #[test]
    fn a_wiped_out_order_still_advances_exactly_once() {
        let mut t = TurnList::new();
        for i in 1..=3 {
            t.add(TokenId(i));
        }
        t.advance_skipping(|_| true);
        assert_eq!(t.active(), Some(TokenId(1)), "one full lap, back to the top");
    }

    #[test]
    fn rounds_count_wraps_and_reset_with_a_fresh_order() {
        let mut t = TurnList::new();
        for i in 1..=3 {
            t.add(TokenId(i));
        }
        assert_eq!(t.round(), 0);
        t.advance();
        t.advance();
        assert_eq!(t.round(), 0, "mid-round is not a round");
        t.advance();
        assert_eq!(t.round(), 1, "the wrap is the round");
        t.advance_skipping(|id| id == TokenId(2) || id == TokenId(3));
        assert_eq!(t.active(), Some(TokenId(1)));
        assert_eq!(t.round(), 2);
        t.set_order(vec![TokenId(9)]);
        assert_eq!(t.round(), 0, "fresh order, fresh encounter");
        t.advance();
        assert_eq!(t.round(), 1);
    }

    #[test]
    fn add_is_idempotent() {
        let mut t = TurnList::new();
        t.add(TokenId(7));
        t.add(TokenId(7));
        assert_eq!(t.entries().len(), 1);
    }
}
