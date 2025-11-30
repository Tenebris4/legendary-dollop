use crate::marketcore::domain::{order::Order, orderbook::OrderBook};

pub trait PolyClientTrait {
    fn create_limit_order(&self, order: Order);
    fn cancel_orders(&self, order_ids: Vec<&str>);
    fn get_orderbook(&self) -> OrderBook;
}
