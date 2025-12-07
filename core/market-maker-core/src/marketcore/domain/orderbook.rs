use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// OrderBook with price levels and volumes
/// Uses Decimal for precise price representation (Decimal already implements Ord)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderBook {
    pub bids: BTreeMap<Decimal, Decimal>, // price -> volume
    pub asks: BTreeMap<Decimal, Decimal>, // price -> volume
}

impl OrderBook {
    pub fn new() -> Self {
        Self {
            bids: BTreeMap::new(),
            asks: BTreeMap::new(),
        }
    }

    pub fn best_bid(&self) -> Option<Decimal> {
        self.bids.keys().next_back().copied()
    }

    pub fn best_ask(&self) -> Option<Decimal> {
        self.asks.keys().next().copied()
    }
}

impl Default for OrderBook {
    fn default() -> Self {
        Self::new()
    }
}
