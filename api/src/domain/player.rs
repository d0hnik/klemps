use crate::domain::{card::Card, ids::UserId};

#[derive(PartialEq, Debug, Clone, Eq)]
pub struct GamePlayer {
    user_id: UserId,
    hand: Vec<Card>,
    drinks_given: u16,
    drinks_taken: u16,
}

impl GamePlayer {
    pub fn new(user_id: UserId) -> Self {
        GamePlayer {
            user_id,
            hand: vec![],
            drinks_given: 0,
            drinks_taken: 0,
        }
    }

    pub fn user_id(&self) -> &UserId {
        &self.user_id
    }

    pub fn set_hand(&mut self, hand: Vec<Card>) {
        self.hand = hand
    }

    pub fn hand(&self) -> &[Card] {
        &self.hand
    }

    pub fn drinks_taken(&self) -> u16 {
        self.drinks_taken
    }

    pub fn drinks_given(&self) -> u16 {
        self.drinks_given
    }

    pub fn add_drinks_taken(&mut self, amount: u16) {
        self.drinks_taken += amount;
    }

    pub fn add_drinks_given(&mut self, amount: u16) {
        self.drinks_given += amount;
    }
}
