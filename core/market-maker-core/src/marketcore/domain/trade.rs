use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use super::order::OrderSide;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trade {
    pub order_id: String,
    pub side: OrderSide,
    pub token_id: String,
    pub price: Decimal,
    pub size: Decimal,
    pub fee: Decimal,
    pub timestamp: i64,
    pub is_maker: bool,
}

impl Trade {
    pub fn new(
        order_id: String,
        side: OrderSide,
        token_id: String,
        price: Decimal,
        size: Decimal,
        fee: Decimal,
        timestamp: i64,
        is_maker: bool,
    ) -> Self {
        Self {
            order_id,
            side,
            token_id,
            price,
            size,
            fee,
            timestamp,
            is_maker,
        }
    }
}
