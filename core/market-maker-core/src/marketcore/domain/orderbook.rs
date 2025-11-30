use crate::marketcore::domain::order::Order;

// connect to polymarket client to get orderbook, parsed from
pub struct OrderBook {
    bids: Vec<Order>,
    asks: Vec<Order>,
}
