use serde::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use domain::models::order::{OrderSide, OrderStatus, TokenType};
use traits::message_passing::Sender;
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