use crate::errors::ClientError;
use crate::orderbook::Order;

pub trait ClobClient {
   fn place_order(&self, order: Order) -> Result<(), ClientError>;
   fn cancel_order(&self, order_id: u64) -> Result<(), ClientError>;
   fn get_live_orderbook(&self, token_id: &str) -> Result<Vec<Order>, ClientError>;
}