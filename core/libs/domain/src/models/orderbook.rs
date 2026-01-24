use serde::{Deserialize, Serialize};
use crate::models::order::OrderSide;

// current limit orders from polymarket, different from the orderbook
// need to be able to quickly grab the best bid and best ask, quick match to incoming orders
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LimitOrderBook {
    pub bids: Vec<Trade>,
    pub asks: Vec<Trade>,
    pub timestamp: u64,
    pub token_id: String,
    pub order_side: OrderSide,
}

impl LimitOrderBook {
    pub fn best_bid(&self) -> Option<&Trade> {
        self.bids.first()
    }

    pub fn best_ask(&self) -> Option<&Trade> {
        self.asks.first()
    }

    pub fn bid_volume(&self) -> f64 {
        self.bids.iter().map(|trade| trade.size).sum()
    }

    pub fn ask_volume(&self) -> f64 {
        self.asks.iter().map(|trade| trade.size).sum()
    }
}

// bids and asks, trades of orderbook, only include price, size
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Trade {
    pub price: f64,
    pub size: f64,
}

