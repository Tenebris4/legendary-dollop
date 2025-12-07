use async_trait::async_trait;
use market_maker_core::marketcore::domain::{order::Order, orderbook::OrderBook};
use market_maker_core::ports::client_port::{ClientError, PolyClientTrait};
use poly_client::{ClobClient, OrderBookSummary};
use rust_decimal::Decimal;
use std::str::FromStr;

/// Real Polymarket client adapter
pub struct PolymarketClient {
    clob_client: ClobClient,
    token_id: String,
}

impl PolymarketClient {
    pub fn new(clob_client: ClobClient, token_id: String) -> Self {
        Self {
            clob_client,
            token_id,
        }
    }
    
    /// Convert Polymarket OrderBookSummary to internal OrderBook
    fn convert_orderbook(&self, summary: OrderBookSummary) -> Result<OrderBook, ClientError> {
        let mut orderbook = OrderBook::new();
        
        // Parse bids
        for bid in summary.bids {
            let price = Decimal::from_str(&bid.price)
                .map_err(|e| ClientError::OrderbookFetchFailed(format!("Invalid bid price: {}", e)))?;
            let size = Decimal::from_str(&bid.size)
                .map_err(|e| ClientError::OrderbookFetchFailed(format!("Invalid bid size: {}", e)))?;
            orderbook.bids.insert(price, size);
        }
        
        // Parse asks
        for ask in summary.asks {
            let price = Decimal::from_str(&ask.price)
                .map_err(|e| ClientError::OrderbookFetchFailed(format!("Invalid ask price: {}", e)))?;
            let size = Decimal::from_str(&ask.size)
                .map_err(|e| ClientError::OrderbookFetchFailed(format!("Invalid ask size: {}", e)))?;
            orderbook.asks.insert(price, size);
        }
        
        Ok(orderbook)
    }
}

#[async_trait]
impl PolyClientTrait for PolymarketClient {
    async fn create_limit_order(&self, _order: Order) -> Result<String, ClientError> {
        // TODO: Implement order creation
        // This requires converting Order to OrderArgs and calling clob_client.create_and_post_order
        Err(ClientError::OrderPlacementFailed(
            "Order placement not yet implemented - dry run mode".to_string()
        ))
    }
    
    async fn cancel_orders(&self, _order_ids: Vec<&str>) -> Result<(), ClientError> {
        // TODO: Implement order cancellation
        Err(ClientError::OrderCancellationFailed(
            "Order cancellation not yet implemented - dry run mode".to_string()
        ))
    }
    
    async fn get_orderbook(&self) -> Result<OrderBook, ClientError> {
        log::debug!("Fetching orderbook for token_id: {}", self.token_id);
        
        // Fetch orderbook from Polymarket
        let response = self.clob_client
            .get_order_book(&self.token_id)
            .await
            .map_err(|e| ClientError::OrderbookFetchFailed(format!("API error: {}", e)))?;
        
        log::debug!("Raw API response: {}", serde_json::to_string_pretty(&response).unwrap_or_default());
        
        // Parse the response - it should have "bids" and "asks" arrays
        let bids_array = response.get("bids")
            .and_then(|v| v.as_array())
            .ok_or_else(|| ClientError::OrderbookFetchFailed("Missing 'bids' field".to_string()))?;
        
        let asks_array = response.get("asks")
            .and_then(|v| v.as_array())
            .ok_or_else(|| ClientError::OrderbookFetchFailed("Missing 'asks' field".to_string()))?;
        
        let mut orderbook = OrderBook::new();
        
        // Parse bids - each entry is an object {price: "0.001", size: "1000"}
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
        
        // Parse asks - each entry is an object {price: "0.999", size: "1000"}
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
        
        log::debug!("Parsed orderbook: {} bids, {} asks", 
            orderbook.bids.len(), 
            orderbook.asks.len()
        );
        
        Ok(orderbook)
    }
    
    async fn get_balances(&self) -> Result<(Decimal, Decimal), ClientError> {
        // TODO: Implement balance fetching
        // This requires calling get_balance_allowance for YES and NO tokens
        Ok((Decimal::ZERO, Decimal::ZERO))
    }
    
    async fn get_trades(&self) -> Result<Vec<market_maker_core::ports::client_port::Trade>, ClientError> {
        log::debug!("📈 [REAL] Fetching trades for token_id: {}", self.token_id);
        
        // Fetch trades from Polymarket
        let params = poly_client::TradeParams {
            id: None,
            maker_address: None,
            market: None,
            asset_id: Some(self.token_id.clone()),
            before: None,
            after: None,
        };
        
        let response = self.clob_client
            .get_trades(params, None)
            .await
            .map_err(|e| ClientError::TradesFetchFailed(format!("API error: {}", e)))?;
        
        // Log raw response for debugging
        log::debug!("Raw trades response: {}", serde_json::to_string_pretty(&response).unwrap_or_default());
        
        // Check for error response
        if let Some(error_msg) = response.get("error").and_then(|v| v.as_str()) {
            return Err(ClientError::TradesFetchFailed(format!("API error: {}", error_msg)));
        }
        
        // Parse trades from response
        let trades_array = response.as_array()
            .ok_or_else(|| ClientError::TradesFetchFailed(
                format!("Unexpected response format. Expected array, got: {}", 
                    response.get("type").and_then(|v| v.as_str()).unwrap_or("unknown"))
            ))?;
        
        let mut trades = Vec::new();
        
        for trade_json in trades_array {
            // Extract trade fields
            let order_id = trade_json.get("order_id")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string();
            
            let side_str = trade_json.get("side")
                .and_then(|v| v.as_str())
                .unwrap_or("BUY");
            
            let side = if side_str.to_uppercase() == "BUY" {
                market_maker_core::marketcore::domain::order::OrderSide::BUY
            } else {
                market_maker_core::marketcore::domain::order::OrderSide::SELL
            };
            
            let price_str = trade_json.get("price")
                .and_then(|v| v.as_str())
                .unwrap_or("0");
            let price = Decimal::from_str(price_str)
                .unwrap_or(Decimal::ZERO);
            
            let size_str = trade_json.get("size")
                .and_then(|v| v.as_str())
                .unwrap_or("0");
            let size = Decimal::from_str(size_str)
                .unwrap_or(Decimal::ZERO);
            
            let timestamp = trade_json.get("timestamp")
                .and_then(|v| v.as_i64())
                .unwrap_or(0);
            
            trades.push(market_maker_core::ports::client_port::Trade {
                order_id,
                side,
                token_id: self.token_id.clone(),
                price,
                size,
                timestamp,
            });
        }
        
        log::debug!("   Fetched {} trades", trades.len());
        
        Ok(trades)
    }
}
