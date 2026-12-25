use serde::Deserialize;
use typeshare::typeshare;

use crate::domain::{drink_allocation::DrinkAllocation, ids::UserId};

#[typeshare]
#[derive(Debug, Deserialize)]
pub struct AssignDrinksRequest {
    pub allocations: Vec<DrinkAllocationDTO>,
}

#[typeshare]
#[derive(Debug, Deserialize)]
pub struct DrinkAllocationDTO {
    pub user_id: UserId,
    pub amount: u16,
}

impl From<DrinkAllocationDTO> for DrinkAllocation {
    fn from(value: DrinkAllocationDTO) -> Self {
        Self {
            amount: value.amount,
            user_id: value.user_id,
        }
    }
}

impl From<AssignDrinksRequest> for Vec<DrinkAllocation> {
    fn from(value: AssignDrinksRequest) -> Self {
        value.allocations.into_iter().map(Into::into).collect()
    }
}
