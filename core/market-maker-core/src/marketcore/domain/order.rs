use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Order {
    pub filled: bool, // true: market order, false: limit order
    pub maker_amount: Decimal,
    pub taker_amount: Decimal,
    pub token_id: Decimal,
    pub fee_rate_bps: Decimal,
    pub side: u8,
}

// Limit -> Filled
