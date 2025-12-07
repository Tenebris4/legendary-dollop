use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OrderSide {
    BUY,
    SELL,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OrderStatus {
    PENDING,
    PARTIAL,
    FILLED,
    CANCELLED,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Order {
    pub id: String,
    pub side: OrderSide,
    /// YES or NO token
    pub token_id: String,
    pub price: Decimal,
    pub size: Decimal,
    pub remaining_size: Decimal,
    pub status: OrderStatus,
    pub timestamp: i64,
}

impl Order {
    pub fn new(
        id: String,
        side: OrderSide,
        token_id: String,
        price: Decimal,
        size: Decimal,
        timestamp: i64,
    ) -> Self {
        Self {
            id,
            side,
            token_id,
            price,
            size,
            remaining_size: size,
            status: OrderStatus::PENDING,
            timestamp,
        }
    }
}
