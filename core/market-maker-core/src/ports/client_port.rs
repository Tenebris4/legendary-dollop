use crate::marketcore::domain::{order::{Order, OrderSide}, orderbook::OrderBook};
use async_trait::async_trait;
use rust_decimal::Decimal;
use std::fmt;

/// Represents a filled trade
#[derive(Debug, Clone)]
pub struct Trade {
    pub order_id: String,
    pub side: OrderSide,
    pub token_id: String,
    pub price: Decimal,
    pub size: Decimal,
    pub timestamp: i64,
}

/// Client error types
#[derive(Debug, Clone)]
pub enum ClientError {
    OrderPlacementFailed(String),
    OrderCancellationFailed(String),
    OrderbookFetchFailed(String),
    BalanceFetchFailed(String),
    TradesFetchFailed(String),
}

impl fmt::Display for ClientError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ClientError::OrderPlacementFailed(msg) => write!(f, "Order placement failed: {}", msg),
            ClientError::OrderCancellationFailed(msg) => write!(f, "Order cancellation failed: {}", msg),
            ClientError::OrderbookFetchFailed(msg) => write!(f, "Orderbook fetch failed: {}", msg),
            ClientError::BalanceFetchFailed(msg) => write!(f, "Balance fetch failed: {}", msg),
            ClientError::TradesFetchFailed(msg) => write!(f, "Trades fetch failed: {}", msg),
        }
    }
}

impl std::error::Error for ClientError {}

/// Trait for Polymarket client operations
#[async_trait]
pub trait PolyClientTrait: Send + Sync {
    /// Place a limit order
    async fn create_limit_order(&self, order: Order) -> Result<String, ClientError>;
    
    /// Cancel multiple orders
    async fn cancel_orders(&self, order_ids: Vec<&str>) -> Result<(), ClientError>;
    
    /// Get current orderbook
    async fn get_orderbook(&self) -> Result<OrderBook, ClientError>;
    
    /// Get YES and NO token balances
    async fn get_balances(&self) -> Result<(Decimal, Decimal), ClientError>;
    
    /// Get recent trades/fills for our orders
    /// Returns trades that have occurred since last check
    async fn get_trades(&self) -> Result<Vec<Trade>, ClientError>;
}
