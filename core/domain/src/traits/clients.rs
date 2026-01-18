use crate::errors::TradingError;
use crate::orderbook::{LimitOrderBook, Order};

pub trait ClobClient {
   fn place_order(&self, order: Order) -> Result<(), TradingError>;
   fn cancel_order(&self, order_id: u64) -> Result<(), TradingError>;
   fn get_live_orderbook(&self, token_id: &str) -> Result<LimitOrderBook, TradingError>;
}