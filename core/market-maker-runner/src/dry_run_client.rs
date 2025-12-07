use async_trait::async_trait;
use market_maker_core::marketcore::domain::{order::Order, orderbook::OrderBook};
use market_maker_core::ports::client_port::{ClientError, PolyClientTrait};
use poly_client::ClobClient;
use rust_decimal::Decimal;
use std::collections::HashMap;
use std::str::FromStr;
use std::sync::{Arc, Mutex};

/// Dry-run client: fetches real orderbook but simulates order placement
pub struct DryRunClient {
    clob_client: ClobClient,
    token_id: String,
    /// In-memory order storage
    orders: Arc<Mutex<HashMap<String, Order>>>,
    /// Order ID counter
    order_counter: Arc<Mutex<u64>>,
}

impl DryRunClient {
    pub fn new(clob_client: ClobClient, token_id: String) -> Self {
        Self {
            clob_client,
            token_id,
            orders: Arc::new(Mutex::new(HashMap::new())),
            order_counter: Arc::new(Mutex::new(0)),
        }
    }
    
    pub fn get_all_orders(&self) -> Vec<Order> {
        self.orders.lock().unwrap().values().cloned().collect()
    }
}

#[async_trait]
impl PolyClientTrait for DryRunClient {
    async fn create_limit_order(&self, mut order: Order) -> Result<String, ClientError> {
        // Generate a unique order ID
        let mut counter = self.order_counter.lock().unwrap();
        *counter += 1;
        let order_id = format!("dry_run_order_{}", counter);
        drop(counter);
        
        order.id = order_id.clone();
        
        log::info!(
            "📝 [DRY-RUN] Placing {} order: {} {} @ ${} (size: {})",
            match order.side {
                market_maker_core::marketcore::domain::order::OrderSide::BUY => "BUY",
                market_maker_core::marketcore::domain::order::OrderSide::SELL => "SELL",
            },
            order.token_id,
            order.token_id,
            order.price,
            order.size
        );
        
        // Store order in memory
        self.orders.lock().unwrap().insert(order_id.clone(), order);
        
        Ok(order_id)
    }
    
    async fn cancel_orders(&self, order_ids: Vec<&str>) -> Result<(), ClientError> {
        log::info!("🗑️  [DRY-RUN] Cancelling {} orders: {:?}", order_ids.len(), order_ids);
        
        let mut orders = self.orders.lock().unwrap();
        for order_id in order_ids {
            if let Some(mut order) = orders.remove(order_id) {
                order.status = market_maker_core::marketcore::domain::order::OrderStatus::CANCELLED;
                log::debug!("   Cancelled order: {} (was {} @ ${})", order_id, order.token_id, order.price);
            }
        }
        
        Ok(())
    }
    
    async fn get_orderbook(&self) -> Result<OrderBook, ClientError> {
        log::debug!("📊 [DRY-RUN] Fetching live orderbook for token_id: {}", self.token_id);
        
        // Fetch REAL orderbook from Polymarket
        let response = self.clob_client
            .get_order_book(&self.token_id)
            .await
            .map_err(|e| ClientError::OrderbookFetchFailed(format!("API error: {}", e)))?;
        
        // Parse the response
        let bids_array = response.get("bids")
            .and_then(|v| v.as_array())
            .ok_or_else(|| ClientError::OrderbookFetchFailed("Missing 'bids' field".to_string()))?;
        
        let asks_array = response.get("asks")
            .and_then(|v| v.as_array())
            .ok_or_else(|| ClientError::OrderbookFetchFailed("Missing 'asks' field".to_string()))?;
        
        let mut orderbook = OrderBook::new();
        
        // Parse bids
        for bid in bids_array {
            if let Some(obj) = bid.as_object() {
                let price_str = obj.get("price")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| ClientError::OrderbookFetchFailed("Missing bid price".to_string()))?;
                let size_str = obj.get("size")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| ClientError::OrderbookFetchFailed("Missing bid size".to_string()))?;
                
                let price = Decimal::from_str(price_str)
                    .map_err(|e| ClientError::OrderbookFetchFailed(format!("Invalid bid price: {}", e)))?;
                let size = Decimal::from_str(size_str)
                    .map_err(|e| ClientError::OrderbookFetchFailed(format!("Invalid bid size: {}", e)))?;
                
                orderbook.bids.insert(price, size);
            }
        }
        
        // Parse asks
        for ask in asks_array {
            if let Some(obj) = ask.as_object() {
                let price_str = obj.get("price")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| ClientError::OrderbookFetchFailed("Missing ask price".to_string()))?;
                let size_str = obj.get("size")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| ClientError::OrderbookFetchFailed("Missing ask size".to_string()))?;
                
                let price = Decimal::from_str(price_str)
                    .map_err(|e| ClientError::OrderbookFetchFailed(format!("Invalid ask price: {}", e)))?;
                let size = Decimal::from_str(size_str)
                    .map_err(|e| ClientError::OrderbookFetchFailed(format!("Invalid ask size: {}", e)))?;
                
                orderbook.asks.insert(price, size);
            }
        }
        
        log::debug!("   Fetched: {} bids, {} asks (best bid: {:?}, best ask: {:?})", 
            orderbook.bids.len(), 
            orderbook.asks.len(),
            orderbook.best_bid(),
            orderbook.best_ask()
        );
        
        Ok(orderbook)
    }
    
    async fn get_balances(&self) -> Result<(Decimal, Decimal), ClientError> {
        // Simulated balances
        Ok((Decimal::ZERO, Decimal::ZERO))
    }
    
    async fn get_trades(&self) -> Result<Vec<market_maker_core::ports::client_port::Trade>, ClientError> {
        // In dry-run mode, we could simulate fills here
        // For now, return empty to keep it simple
        // TODO: Add simulated fill logic based on orderbook crossing
        Ok(Vec::new())
    }
}
