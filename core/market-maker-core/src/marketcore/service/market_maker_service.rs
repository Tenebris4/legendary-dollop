use std::time::{SystemTime, UNIX_EPOCH};
use rust_decimal::Decimal;
use rust_decimal::prelude::*;
use rust_decimal_macros::dec;
use crate::marketcore::domain::{
    config::{MarketMakerConfig, MarketMakerState, TradingStats},
    constants::MIN_SIZE,
    order::{Order, OrderStatus},
    orderbook::OrderBook,
    trade::Trade,
    trading_logic::{
        calculate_target_price, should_rebalance, get_cancellable_orders,
        get_new_orders, update_position,
    },
};

pub struct MarketMakerService {
    config: MarketMakerConfig,
    state: MarketMakerState,
}

impl MarketMakerService {
    pub fn new(config: MarketMakerConfig) -> Self {
        let state = MarketMakerState::new(config.initial_cash, config.initial_position);
        Self { config, state }
    }
    
    /// Get current timestamp in milliseconds
    fn current_timestamp() -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("Time went backwards")
            .as_millis() as i64
    }
    
    /// Place an order with validation
    pub fn place_order(&mut self, order: Order) -> Result<(), String> {
        // Validate order size
        if order.size < MIN_SIZE {
            return Err(format!("Order size {} below minimum {}", order.size, MIN_SIZE));
        }
        
        // Check position limits
        let projected_position = update_position(
            self.state.position,
            order.side,
            &order.token_id,
            order.size,
        );
        
        if projected_position.abs() > self.config.max_position {
            return Err("Order would exceed max position limit".to_string());
        }
        
        // Check cash for buy orders
        let required_cash = order.size * order.price;
        if self.state.cash < required_cash {
            return Err(format!(
                "Insufficient cash: need {}, have {}",
                required_cash, self.state.cash
            ));
        }
        
        // Add to active orders
        self.state.active_orders.insert(order.id.clone(), order);
        log::info!("Placed order: {:?}", self.state.active_orders.len());
        
        Ok(())
    }
    
    /// Cancel orders by ID
    pub fn cancel_orders(&mut self, order_ids: Vec<String>) {
        for id in order_ids {
            if let Some(mut order) = self.state.active_orders.remove(&id) {
                order.status = OrderStatus::CANCELLED;
                log::info!("Cancelled order {}", id);
            }
        }
    }
    
    /// Process fills from client trades
    pub fn process_fills(&mut self, trades: Vec<crate::ports::client_port::Trade>) {
        for client_trade in trades {
            // Find the corresponding order
            if let Some(order) = self.state.active_orders.get_mut(&client_trade.order_id) {
                log::info!("Processing fill for order {}: {} @ ${}", 
                    client_trade.order_id, 
                    client_trade.size, 
                    client_trade.price
                );
                
                // Create internal trade record
                let trade = Trade::new(
                    client_trade.order_id.clone(),
                    client_trade.side,
                    client_trade.token_id.clone(),
                    client_trade.price,
                    client_trade.size,
                    client_trade.size * client_trade.price * dec!(0.001), // 0.1% fee estimate
                    client_trade.timestamp,
                    true, // is_maker
                );
                
                // Update position
                self.state.position = update_position(
                    self.state.position,
                    client_trade.side,
                    &client_trade.token_id,
                    client_trade.size,
                );
                
                // Update cash (subtract cost for buys, add proceeds for sells)
                match client_trade.side {
                    crate::marketcore::domain::order::OrderSide::BUY => {
                        self.state.cash -= client_trade.size * client_trade.price;
                    }
                    crate::marketcore::domain::order::OrderSide::SELL => {
                        self.state.cash += client_trade.size * client_trade.price;
                    }
                }
                
                // Update order remaining size
                order.remaining_size -= client_trade.size;
                
                // Mark as filled if fully executed
                if order.remaining_size <= Decimal::ZERO {
                    order.status = OrderStatus::FILLED;
                    log::info!("Order {} fully filled", client_trade.order_id);
                }
                
                // Add to trade history
                self.state.trades.push(trade);
            } else {
                log::warn!("Received fill for unknown order: {}", client_trade.order_id);
            }
        }
        
        // Remove fully filled orders
        self.state.active_orders.retain(|_, order| {
            order.status != OrderStatus::FILLED
        });
    }
    
    /// Main trading loop - called on each tick
    pub fn on_tick(&mut self, orderbook: &OrderBook) {
        self.state.tick_counter += 1;
        
        // Step 1: Calculate target price
        let target = calculate_target_price(orderbook, self.config.target_price_method);
        if target.is_none() {
            log::warn!("No valid target price, skipping tick");
            return;
        }
        let target = target.unwrap();
        self.state.current_target_price = Some(target);
        
        // Step 2: Check if rebalance needed
        if should_rebalance(
            target,
            self.state.last_rebalance_price,
            self.config.rebalance_threshold,
        ) {
            // Step 4: Cancel orders outside band or excessive
            let to_cancel = get_cancellable_orders(&self.state, Some(target), &self.config);
            
            if !to_cancel.is_empty() {
                log::info!("Cancelling {} orders", to_cancel.len());
                self.cancel_orders(to_cancel);
            }
            
            // Step 5: Place new orders if needed
            let new_orders = get_new_orders(
                &self.state,
                target,
                &self.config,
                Self::current_timestamp(),
            );
            
            for order in new_orders {
                match self.place_order(order) {
                    Ok(_) => log::info!("Placed new order"),
                    Err(e) => log::error!("Failed to place order: {}", e),
                }
            }
            
            // Step 6: Update rebalance price
            self.state.last_rebalance_price = Some(target);
        }
        
        log::debug!(
            "Tick {}: target={:.4}, position={:.2}, cash={:.2}, active_orders={}",
            self.state.tick_counter,
            target,
            self.state.position,
            self.state.cash,
            self.state.active_orders.len()
        );
    }
    
    /// Get trading statistics
    pub fn get_stats(&self, final_mid_price: Decimal) -> TradingStats {
        let total_trades = self.state.trades.len();
        let maker_trades = self.state.trades.iter().filter(|t| t.is_maker).count();
        let total_volume: Decimal = self.state.trades.iter().map(|t| t.size).sum();
        let total_fees: Decimal = self.state.trades.iter().map(|t| t.fee).sum();
        
        TradingStats {
            final_position: self.state.position,
            final_cash: self.state.cash,
            total_trades,
            maker_trades,
            taker_trades: total_trades - maker_trades,
            total_volume,
            total_fees,
            avg_trade_size: if total_trades > 0 {
                total_volume / Decimal::from(total_trades)
            } else {
                Decimal::ZERO
            },
            final_pnl: self.state.cash + self.state.position * final_mid_price,
        }
    }
    
    /// Get reference to state
    pub fn state(&self) -> &MarketMakerState {
        &self.state
    }
    
    /// Get reference to config
    pub fn config(&self) -> &MarketMakerConfig {
        &self.config
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::marketcore::domain::{
        band_config::BandConfig,
        config::TargetPriceMethod,
    };
    
    #[test]
    fn test_market_maker_initialization() {
        let config = MarketMakerConfig::default();
        let mm = MarketMakerService::new(config);
        
        assert_eq!(mm.state.cash, dec!(1000.0));
        assert_eq!(mm.state.position, dec!(0.0));
        assert_eq!(mm.state.tick_counter, 0);
    }
    
    #[test]
    fn test_on_tick_with_empty_orderbook() {
        let config = MarketMakerConfig::default();
        let mut mm = MarketMakerService::new(config);
        let orderbook = OrderBook::new();
        
        mm.on_tick(&orderbook);
        
        // Should skip tick with no price
        assert_eq!(mm.state.tick_counter, 1);
        assert!(mm.state.current_target_price.is_none());
    }
    
    #[test]
    fn test_place_order_validation() {
        let config = MarketMakerConfig::default();
        let mut mm = MarketMakerService::new(config);
        
        // Test order below minimum size
        let small_order = Order::new(
            "test1".to_string(),
            crate::marketcore::domain::order::OrderSide::BUY,
            "YES".to_string(),
            dec!(0.5),
            dec!(50.0), // Below MIN_SIZE of 100
            0,
        );
        
        assert!(mm.place_order(small_order).is_err());
    }
    
    #[test]
    fn test_get_stats() {
        let config = MarketMakerConfig::default();
        let mm = MarketMakerService::new(config);
        
        let stats = mm.get_stats(dec!(0.5));
        
        assert_eq!(stats.total_trades, 0);
        assert_eq!(stats.final_cash, dec!(1000.0));
        assert_eq!(stats.final_position, dec!(0.0));
        assert_eq!(stats.total_volume, Decimal::ZERO);
    }
    
    #[test]
    fn test_process_fills_buy_order() {
        let config = MarketMakerConfig::default();
        let mut mm = MarketMakerService::new(config);
        
        // Place a BUY order first
        let order = Order::new(
            "order_123".to_string(),
            crate::marketcore::domain::order::OrderSide::BUY,
            "YES".to_string(),
            dec!(0.5),
            dec!(100.0),
            0,
        );
        mm.place_order(order).unwrap();
        
        let initial_cash = mm.state.cash;
        let initial_position = mm.state.position;
        
        // Simulate a fill
        let fills = vec![crate::ports::client_port::Trade {
            order_id: "order_123".to_string(),
            side: crate::marketcore::domain::order::OrderSide::BUY,
            token_id: "YES".to_string(),
            price: dec!(0.5),
            size: dec!(100.0),
            timestamp: 1234567890,
        }];
        
        mm.process_fills(fills);
        
        // Verify position increased
        assert_eq!(mm.state.position, initial_position + dec!(100.0));
        
        // Verify cash decreased by cost
        let expected_cash = initial_cash - (dec!(100.0) * dec!(0.5));
        assert_eq!(mm.state.cash, expected_cash);
        
        // Verify order was removed (fully filled)
        assert_eq!(mm.state.active_orders.len(), 0);
        
        // Verify trade was recorded
        assert_eq!(mm.state.trades.len(), 1);
    }
    
    #[test]
    fn test_process_fills_sell_order() {
        let config = MarketMakerConfig::default();
        let mut mm = MarketMakerService::new(config);
        
        // Set initial position
        mm.state.position = dec!(200.0);
        
        // Create a SELL order and insert directly (bypass validation)
        let order = Order::new(
            "order_456".to_string(),
            crate::marketcore::domain::order::OrderSide::SELL,
            "YES".to_string(),
            dec!(0.6),
            dec!(100.0),
            0,
        );
        mm.state.active_orders.insert(order.id.clone(), order);
        
        let initial_cash = mm.state.cash;
        let initial_position = mm.state.position;
        
        // Simulate a fill
        let fills = vec![crate::ports::client_port::Trade {
            order_id: "order_456".to_string(),
            side: crate::marketcore::domain::order::OrderSide::SELL,
            token_id: "YES".to_string(),
            price: dec!(0.6),
            size: dec!(100.0),
            timestamp: 1234567890,
        }];
        
        mm.process_fills(fills);
        
        // Verify position decreased
        assert_eq!(mm.state.position, initial_position - dec!(100.0));
        
        // Verify cash increased by proceeds
        let expected_cash = initial_cash + (dec!(100.0) * dec!(0.6));
        assert_eq!(mm.state.cash, expected_cash);
        
        // Verify order was removed
        assert_eq!(mm.state.active_orders.len(), 0);
        
        // Verify trade was recorded
        assert_eq!(mm.state.trades.len(), 1);
    }
    
    #[test]
    fn test_process_fills_partial_fill() {
        let config = MarketMakerConfig::default();
        let mut mm = MarketMakerService::new(config);
        
        // Place an order for 200 shares
        let order = Order::new(
            "order_789".to_string(),
            crate::marketcore::domain::order::OrderSide::BUY,
            "YES".to_string(),
            dec!(0.5),
            dec!(200.0),
            0,
        );
        mm.place_order(order).unwrap();
        
        let initial_cash = mm.state.cash;
        
        // Simulate partial fill of 100 shares
        let fills = vec![crate::ports::client_port::Trade {
            order_id: "order_789".to_string(),
            side: crate::marketcore::domain::order::OrderSide::BUY,
            token_id: "YES".to_string(),
            price: dec!(0.5),
            size: dec!(100.0),
            timestamp: 1234567890,
        }];
        
        mm.process_fills(fills);
        
        // Verify position increased by filled amount
        assert_eq!(mm.state.position, dec!(100.0));
        
        // Verify cash decreased by filled cost
        let expected_cash = initial_cash - (dec!(100.0) * dec!(0.5));
        assert_eq!(mm.state.cash, expected_cash);
        
        // Verify order still exists (partially filled)
        assert_eq!(mm.state.active_orders.len(), 1);
        
        let order = mm.state.active_orders.get("order_789").unwrap();
        assert_eq!(order.remaining_size, dec!(100.0));
        assert_eq!(order.status, crate::marketcore::domain::order::OrderStatus::PENDING);
    }
    
    #[test]
    fn test_process_fills_multiple_fills() {
        let config = MarketMakerConfig::default();
        let mut mm = MarketMakerService::new(config);
        
        // Place two orders
        let order1 = Order::new(
            "order_1".to_string(),
            crate::marketcore::domain::order::OrderSide::BUY,
            "YES".to_string(),
            dec!(0.5),
            dec!(100.0),
            0,
        );
        let order2 = Order::new(
            "order_2".to_string(),
            crate::marketcore::domain::order::OrderSide::BUY,
            "YES".to_string(),
            dec!(0.6),
            dec!(150.0),
            0,
        );
        mm.place_order(order1).unwrap();
        mm.place_order(order2).unwrap();
        
        let initial_cash = mm.state.cash;
        
        // Simulate fills for both orders
        let fills = vec![
            crate::ports::client_port::Trade {
                order_id: "order_1".to_string(),
                side: crate::marketcore::domain::order::OrderSide::BUY,
                token_id: "YES".to_string(),
                price: dec!(0.5),
                size: dec!(100.0),
                timestamp: 1234567890,
            },
            crate::ports::client_port::Trade {
                order_id: "order_2".to_string(),
                side: crate::marketcore::domain::order::OrderSide::BUY,
                token_id: "YES".to_string(),
                price: dec!(0.6),
                size: dec!(150.0),
                timestamp: 1234567891,
            },
        ];
        
        mm.process_fills(fills);
        
        // Verify total position
        assert_eq!(mm.state.position, dec!(250.0));
        
        // Verify total cash change
        let cost1 = dec!(100.0) * dec!(0.5);
        let cost2 = dec!(150.0) * dec!(0.6);
        let expected_cash = initial_cash - cost1 - cost2;
        assert_eq!(mm.state.cash, expected_cash);
        
        // Verify both orders removed
        assert_eq!(mm.state.active_orders.len(), 0);
        
        // Verify both trades recorded
        assert_eq!(mm.state.trades.len(), 2);
    }
    
    #[test]
    fn test_process_fills_unknown_order() {
        let config = MarketMakerConfig::default();
        let mut mm = MarketMakerService::new(config);
        
        let initial_position = mm.state.position;
        let initial_cash = mm.state.cash;
        
        // Simulate fill for non-existent order
        let fills = vec![crate::ports::client_port::Trade {
            order_id: "unknown_order".to_string(),
            side: crate::marketcore::domain::order::OrderSide::BUY,
            token_id: "YES".to_string(),
            price: dec!(0.5),
            size: dec!(100.0),
            timestamp: 1234567890,
        }];
        
        mm.process_fills(fills);
        
        // Verify nothing changed
        assert_eq!(mm.state.position, initial_position);
        assert_eq!(mm.state.cash, initial_cash);
        assert_eq!(mm.state.trades.len(), 0);
    }
    
    #[test]
    fn test_process_fills_buy_no_token() {
        let config = MarketMakerConfig::default();
        let mut mm = MarketMakerService::new(config);
        
        // Place a BUY NO order (equivalent to SELL YES)
        let order = Order::new(
            "order_no".to_string(),
            crate::marketcore::domain::order::OrderSide::BUY,
            "NO".to_string(),
            dec!(0.4),
            dec!(100.0),
            0,
        );
        mm.place_order(order).unwrap();
        
        let initial_cash = mm.state.cash;
        let initial_position = mm.state.position;
        
        // Simulate fill
        let fills = vec![crate::ports::client_port::Trade {
            order_id: "order_no".to_string(),
            side: crate::marketcore::domain::order::OrderSide::BUY,
            token_id: "NO".to_string(),
            price: dec!(0.4),
            size: dec!(100.0),
            timestamp: 1234567890,
        }];
        
        mm.process_fills(fills);
        
        // BUY NO = decrease YES position
        assert_eq!(mm.state.position, initial_position - dec!(100.0));
        
        // Cash should decrease by cost
        let expected_cash = initial_cash - (dec!(100.0) * dec!(0.4));
        assert_eq!(mm.state.cash, expected_cash);
    }
}

