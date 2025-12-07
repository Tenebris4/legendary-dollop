use async_trait::async_trait;
use market_maker_core::marketcore::domain::{order::Order, orderbook::OrderBook};
use market_maker_core::ports::client_port::{ClientError, PolyClientTrait};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// Mock client for testing - simulates a Polymarket orderbook
pub struct MockPolyClient {
    orderbook: Arc<Mutex<OrderBook>>,
    yes_balance: Arc<Mutex<Decimal>>,
    no_balance: Arc<Mutex<Decimal>>,
    placed_orders: Arc<Mutex<Vec<Order>>>,
}

impl MockPolyClient {
    pub fn new() -> Self {
        let mut orderbook = OrderBook::new();
        
        // Initialize with some default orderbook data
        // Bids (people buying YES)
        orderbook.bids.insert(dec!(0.005), dec!(1000.0));
        orderbook.bids.insert(dec!(0.004), dec!(1500.0));
        orderbook.bids.insert(dec!(0.003), dec!(2000.0));
        
        // Asks (people selling YES / buying NO)
        orderbook.asks.insert(dec!(0.006), dec!(1000.0));
        orderbook.asks.insert(dec!(0.007), dec!(1500.0));
        orderbook.asks.insert(dec!(0.008), dec!(2000.0));
        
        Self {
            orderbook: Arc::new(Mutex::new(orderbook)),
            yes_balance: Arc::new(Mutex::new(dec!(0.0))),
            no_balance: Arc::new(Mutex::new(dec!(0.0))),
            placed_orders: Arc::new(Mutex::new(Vec::new())),
        }
    }
    
    pub fn with_orderbook(mut self, bids: BTreeMap<Decimal, Decimal>, asks: BTreeMap<Decimal, Decimal>) -> Self {
        let mut orderbook = OrderBook::new();
        orderbook.bids = bids;
        orderbook.asks = asks;
        self.orderbook = Arc::new(Mutex::new(orderbook));
        self
    }
    
    pub fn get_placed_orders(&self) -> Vec<Order> {
        self.placed_orders.lock().unwrap().clone()
    }
    
    pub fn update_orderbook(&self, bids: BTreeMap<Decimal, Decimal>, asks: BTreeMap<Decimal, Decimal>) {
        let mut ob = self.orderbook.lock().unwrap();
        ob.bids = bids;
        ob.asks = asks;
    }
}

impl Default for MockPolyClient {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl PolyClientTrait for MockPolyClient {
    async fn create_limit_order(&self, order: Order) -> Result<String, ClientError> {
        log::info!(
            "Mock: Placing {} order for {} {} @ {} (size: {})",
            match order.side {
                market_maker_core::marketcore::domain::order::OrderSide::BUY => "BUY",
                market_maker_core::marketcore::domain::order::OrderSide::SELL => "SELL",
            },
            order.token_id,
            order.token_id,
            order.price,
            order.size
        );
        
        // Store the order
        self.placed_orders.lock().unwrap().push(order.clone());
        
        // Simulate updating balances (simplified - in reality would happen on fill)
        // For now, just return the order ID
        Ok(order.id.clone())
    }
    
    async fn cancel_orders(&self, order_ids: Vec<&str>) -> Result<(), ClientError> {
        log::info!("Mock: Cancelling {} orders: {:?}", order_ids.len(), order_ids);
        
        // Remove cancelled orders from our tracking
        let mut orders = self.placed_orders.lock().unwrap();
        orders.retain(|o| !order_ids.contains(&o.id.as_str()));
        
        Ok(())
    }
    
    async fn get_orderbook(&self) -> Result<OrderBook, ClientError> {
        let ob = self.orderbook.lock().unwrap().clone();
        Ok(ob)
    }
    
    async fn get_balances(&self) -> Result<(Decimal, Decimal), ClientError> {
        let yes = *self.yes_balance.lock().unwrap();
        let no = *self.no_balance.lock().unwrap();
        Ok((yes, no))
    }
    
    async fn get_trades(&self) -> Result<Vec<market_maker_core::ports::client_port::Trade>, ClientError> {
        // Mock client doesn't simulate fills, so return empty
        Ok(Vec::new())
    }
}
