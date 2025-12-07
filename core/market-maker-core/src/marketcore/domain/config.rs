use std::collections::HashMap;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde::{Deserialize, Serialize};
use super::order::Order;
use super::trade::Trade;
use super::band_config::BandConfig;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketMakerConfig {
    pub band_config: BandConfig,
    pub initial_cash: Decimal,
    pub initial_position: Decimal,
    pub target_price_method: TargetPriceMethod,
    pub rebalance_threshold: Decimal,
    pub max_position: Decimal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetPriceMethod {
    Mid,
    Microprice,
}

impl Default for MarketMakerConfig {
    fn default() -> Self {
        Self {
            band_config: BandConfig::new(
                dec!(0.001), 
                dec!(0.002), 
                dec!(0.004), 
                dec!(200.0), 
                dec!(500.0), 
                dec!(1000.0)
            ).expect("Default band config should be valid"),
            initial_cash: dec!(1000.0),
            initial_position: dec!(0.0),
            target_price_method: TargetPriceMethod::Mid,
            rebalance_threshold: dec!(0.01),
            max_position: dec!(1000.0),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketMakerState {
    pub cash: Decimal,
    pub position: Decimal,
    pub active_orders: HashMap<String, Order>,
    pub trades: Vec<Trade>,
    pub tick_counter: usize,
    pub current_target_price: Option<Decimal>,
    pub last_rebalance_price: Option<Decimal>,
}

impl MarketMakerState {
    pub fn new(initial_cash: Decimal, initial_position: Decimal) -> Self {
        Self {
            cash: initial_cash,
            position: initial_position,
            active_orders: HashMap::new(),
            trades: Vec::new(),
            tick_counter: 0,
            current_target_price: None,
            last_rebalance_price: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradingStats {
    pub final_position: Decimal,
    pub final_cash: Decimal,
    pub total_trades: usize,
    pub maker_trades: usize,
    pub taker_trades: usize,
    pub total_volume: Decimal,
    pub total_fees: Decimal,
    pub avg_trade_size: Decimal,
    pub final_pnl: Decimal,
}
