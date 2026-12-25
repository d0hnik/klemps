use crate::domain::ids::UserId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DrinkAllocation {
    pub user_id: UserId,
    pub amount: u16,
}
