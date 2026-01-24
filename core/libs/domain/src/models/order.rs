use serde::*;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, PartialOrd)]
pub struct Order {
    pub order_id: String,
    pub price: f64,
    pub size: f64,
    pub maker: Option<String>,
    pub taker: Option<String>,
    pub min_size: Option<u32>,
    pub tick_size: Option<f64>,
    pub last_trade_price: Option<f64>,
    pub side: OrderSide,
    pub token_type: TokenType,
    pub status: OrderStatus,
}

impl Order {
    pub fn new(
        order_id: String,
        price: f64,
        size: f64,
        maker: Option<String>,
        taker: Option<String>,
        side: OrderSide,
        token_type: TokenType,
        status: OrderStatus,
    ) -> Self {
        Self {
            order_id,
            price,
            size,
            maker,
            taker,
            min_size: None,
            tick_size: None,
            last_trade_price: None,
            token_type,
            side,
            status,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Ord, PartialOrd)]
pub enum OrderStatus {
    Filled, // Order completely filled, no remaining size
    PartiallyFilled, // Order partially filled, some remaining size
    Open, // Order placed and resting on the book.
    // Your order was successfully added to the Order Book but did not match with anyone yet.
    // It is now "resting" there, waiting for another trader to come along and take your offer.
    // You are now a "Maker" providing liquidity.
    Cancelled, // Order cancelled
}

#[derive(Serialize, Deserialize, Debug, Clone, Eq, Ord, PartialOrd, PartialEq)]
pub enum OrderSide {
    Buy,
    Sell,
}

#[derive(Serialize, Deserialize, Debug, Clone, Eq, PartialEq, PartialOrd)]
pub enum TokenType {
    Yes,
    No,
}

pub struct TokenInfo {
    pub token_id: String,
    pub side: OrderSide,
    pub size: f64,
}
