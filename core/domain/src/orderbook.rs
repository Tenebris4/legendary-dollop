use fastnum::UD256;
use serde::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum OrderStatus {
    Filled, // Order completely filled, no remaining size
    PartiallyFilled, // Order partially filled, some remaining size
    Open, // Order placed and resting on the book.
    // Your order was successfully added to the Order Book but did not match with anyone yet.
    // It is now "resting" there, waiting for another trader to come along and take your offer.
    // You are now a "Maker" providing liquidity.
    Cancelled, // Order cancelled
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum OrderSide {
    Buy,
    Sell,
}

// bids and asks, trades of orderbook, only include price, size
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Trade {
    pub price: UD256,
    pub size: UD256,
}

// current limit orders from polymarket
// need to be able to quickly grab the best bid and best ask, quick match to incoming orders
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LimitOrderBook {
    pub bids: Vec<Trade>,
    pub asks: Vec<Trade>,
    pub timestamp: u64,
    pub token_id: String,
    pub order_side: OrderSide,
}

// If side = BUY
// The Maker wants to buy the tokenId.
// makerAmount: The amount of Collateral/Currency (e.g., USDC) the Maker is putting up to pay for the trade.
// takerAmount: The number of Outcome Tokens (tokenId) the Maker expects to receive.
//
// If side = SELL
// The Maker wants to sell the tokenId.
// makerAmount: The number of Outcome Tokens (tokenId) the Maker is selling.
// takerAmount: The amount of Collateral/Currency (e.g., USDC) the Maker expects to receive in exchange.


// manages our limit orders
pub struct CoreOrderBook {
    pub current_orders:  Vec<Order>, // order_id -> Order
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Order {
    pub order_id: String,
    pub price: UD256,
    pub size: UD256,
    pub maker: String,
    pub taker: String,
    pub min_size: Option<u32>,
    pub tick_size: Option<f64>,
    pub last_trade_price: Option<UD256>,
    pub side: OrderSide,
    pub status: OrderStatus,
}

// current orders, for selling, current token holdings
pub struct Inventory {
    pub tokens: HashMap<String, TokenInfo>, // amount of current tokens
}

pub struct TokenInfo {
    pub token_id: String,
    pub side: OrderSide,
    pub size: UD256,
}