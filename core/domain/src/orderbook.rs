use serde::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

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

#[derive(Serialize, Deserialize, Debug, Clone, Eq, Ord, PartialOrd)]
pub enum OrderSide {
    Buy,
    Sell,
}

#[derive(Serialize, Deserialize, Debug, Clone, Eq, PartialEq, PartialOrd)]
pub enum TokenType {
    Yes,
    No,
}

// bids and asks, trades of orderbook, only include price, size
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Trade {
    pub price: f64,
    pub size: f64,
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
    pub current_orders:  HashMap<String, Order>, // order_id -> Order
}

impl CoreOrderBook {
    pub fn new(current_orders: HashMap<String, Order>) -> Self {
        Self { current_orders }
    }

    pub fn current_orders(&self) -> Vec<&Order> {
        self.current_orders.values().collect()
    }

    pub fn clear_orders(&mut self) {
        self.current_orders.clear();
    }

    pub fn add_order(&mut self, order: Order) {
        self.current_orders.insert(order.order_id.clone(), order);
    }

    pub fn remove_order(&mut self, order_id: &str) {
        self.current_orders.remove(order_id);
    }

    pub fn update_order(&mut self, order_id: &str, size: f64) {
        if let Some(order) = self.current_orders.get_mut(order_id) {
            order.size -= size;

            if order.size <= 0.0 {
                order.status = OrderStatus::Filled;
            } else {
                order.status = OrderStatus::PartiallyFilled;
            }
        }
    }
}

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

// current positions, fund, last_rebalance_price
pub struct Inventory {
    position: f64, // current position size
    fund: f64,     // current cash available
    last_rebalance_price: Option<f64>,
}

impl Inventory {
    pub fn new(position: f64, fund: f64, last_rebalance_price: Option<f64>) -> Self {
        Self {
            position,
            fund,
            last_rebalance_price,
        }
    }

    pub fn update_position(&mut self, position_loss: f64, position_gain: f64) {
        self.position = self.position - position_loss + position_gain;
    }

    pub fn update_fund(&mut self, fund: f64) {
        self.fund = fund;
    }

    pub fn position(&self) -> f64 {
        self.position
    }

    pub fn fund(&self) -> f64 {
        self.fund
    }

    pub fn last_rebalance_price(&self) -> Option<f64> {
        self.last_rebalance_price
    }

    pub fn update_last_rebalance_price(&mut self, price: Option<f64>) {
        self.last_rebalance_price = price;
    }
}

pub struct TokenInfo {
    pub token_id: String,
    pub side: OrderSide,
    pub size: f64,
}