use rust_decimal::Decimal;
use rust_decimal::prelude::*;
use rust_decimal_macros::dec;
use crate::marketcore::domain::{
    config::{MarketMakerConfig, MarketMakerState, TargetPriceMethod},
    constants::{MIN_SIZE, MIN_TICK},
    order::{Order, OrderSide},
    orderbook::OrderBook,
};

/// Calculate target price from orderbook
pub fn calculate_target_price(
    orderbook: &OrderBook,
    method: TargetPriceMethod,
) -> Option<Decimal> {
    let best_bid = orderbook.best_bid()?;
    let best_ask = orderbook.best_ask()?;
    
    match method {
        TargetPriceMethod::Mid => Some((best_bid + best_ask) / dec!(2.0)),
        TargetPriceMethod::Microprice => {
            let bid_vol = orderbook.bids.values().next()?;
            let ask_vol = orderbook.asks.values().next()?;
            let total_vol = bid_vol + ask_vol;
            
            if total_vol > Decimal::ZERO {
                Some((best_bid * ask_vol + best_ask * bid_vol) / total_vol)
            } else {
                Some((best_bid + best_ask) / dec!(2.0))  // Fallback to mid
            }
        }
    }
}

/// Check if rebalancing is needed
pub fn should_rebalance(
    new_target: Decimal,
    last_rebalance_price: Option<Decimal>,
    threshold: Decimal,
) -> bool {
    match last_rebalance_price {
        None => true,
        Some(last) => {
            let price_change = (new_target - last).abs() / last;
            price_change > threshold
        }
    }
}

/// Check if order is within the band
pub fn is_in_band(order: &Order, min_price: Decimal, max_price: Decimal) -> bool {
    order.price >= min_price && order.price <= max_price
}

/// Get list of order IDs that should be cancelled
pub fn get_cancellable_orders(
    state: &MarketMakerState,
    target: Option<Decimal>,
    config: &MarketMakerConfig,
) -> Vec<String> {
    let mut to_cancel = Vec::new();
    
    // If no target price, cancel all orders
    if target.is_none() {
        return state.active_orders.keys().cloned().collect();
    }
    
    let target = target.unwrap();
    let max_price = target - config.band_config.min_margin;
    let min_price = target - config.band_config.max_margin;
    
    // Step 1: Cancel orders outside the band
    for (id, order) in state.active_orders.iter() {
        if !is_in_band(order, min_price, max_price) {
            to_cancel.push(id.clone());
        }
    }
    
    // Step 2: Cancel excessive orders (if total volume > max_amount)
    let orders_in_band: Vec<&Order> = state.active_orders.values()
        .filter(|o| is_in_band(o, min_price, max_price))
        .collect();
    
    let band_amount: Decimal = orders_in_band.iter()
        .map(|o| o.remaining_size)
        .sum();
    
    if band_amount > config.band_config.max_amount {
        // Sort by remaining_size (ascending) - cancel smallest first
        let mut sorted_orders = orders_in_band.clone();
        sorted_orders.sort_by(|a, b| {
            a.remaining_size.cmp(&b.remaining_size)
        });
        
        let mut current_amount = band_amount;
        for order in sorted_orders {
            if current_amount <= config.band_config.max_amount {
                break;
            }
            if !to_cancel.contains(&order.id) {
                to_cancel.push(order.id.clone());
                current_amount -= order.remaining_size;
            }
        }
    }
    
    to_cancel
}

/// Round price to MIN_TICK
pub fn round_price(price: Decimal) -> Decimal {
    (price / MIN_TICK).round() * MIN_TICK
}

/// Round size to 2 decimal places
pub fn round_size(size: Decimal) -> Decimal {
    (size * dec!(100.0)).round() / dec!(100.0)
}

/// Generate new orders to maintain band volume
pub fn get_new_orders(
    state: &MarketMakerState,
    target: Decimal,
    config: &MarketMakerConfig,
    timestamp: i64,
) -> Vec<Order> {
    let mut new_orders = Vec::new();
    
    // Calculate pending volumes
    let pending_buy_yes: Decimal = state.active_orders.values()
        .filter(|o| o.side == OrderSide::BUY && o.token_id == "YES")
        .map(|o| o.remaining_size)
        .sum();
    
    let pending_buy_no: Decimal = state.active_orders.values()
        .filter(|o| o.side == OrderSide::BUY && o.token_id == "NO")
        .map(|o| o.remaining_size)
        .sum();
    
    // Calculate current band amount
    let max_price = target - config.band_config.min_margin;
    let min_price = target - config.band_config.max_margin;
    
    let band_amount: Decimal = state.active_orders.values()
        .filter(|o| is_in_band(o, min_price, max_price))
        .map(|o| o.remaining_size)
        .sum();
    
    // Only add orders if below min_amount
    if band_amount >= config.band_config.min_amount {
        return new_orders;
    }
    
    let mut needed = config.band_config.avg_amount - band_amount;
    let mut current_position = state.position;
    
    // PRIORITY 1: Sell first to reduce inventory risk
    // SELL YES = BUY NO @ (1 - sell_price)
    let sell_price_yes = dec!(1.0) - target + config.band_config.avg_margin;
    let buy_price_no = sell_price_yes;  // Equivalent price for NO
    
    let max_sell_size = Decimal::min(
        needed,
        Decimal::min(
            current_position,  // Can only "sell" if we have positive position
            config.max_position - (current_position - pending_buy_no).abs()
        )
    );
    
    if max_sell_size >= MIN_SIZE && current_position > Decimal::ZERO {
        let order_id = format!("order_{}", timestamp);
        new_orders.push(Order::new(
            order_id,
            OrderSide::BUY,
            "NO".to_string(),
            round_price(buy_price_no),
            round_size(max_sell_size),
            timestamp,
        ));
        
        needed -= max_sell_size;
        current_position -= max_sell_size;  // Buying NO reduces position
    }
    
    // PRIORITY 2: Buy if still need volume
    if needed >= MIN_SIZE {
        let buy_price_yes = target - config.band_config.avg_margin;
        
        let max_buy_size = Decimal::min(
            needed,
            Decimal::min(
                state.cash / buy_price_yes,
                config.max_position - (current_position + pending_buy_yes).abs()
            )
        );
        
        if max_buy_size >= MIN_SIZE {
            let order_id = format!("order_{}_{}", timestamp, new_orders.len());
            new_orders.push(Order::new(
                order_id,
                OrderSide::BUY,
                "YES".to_string(),
                round_price(buy_price_yes),
                round_size(max_buy_size),
                timestamp,
            ));
        }
    }
    
    new_orders
}

/// Update position based on trade
pub fn update_position(current_position: Decimal, side: OrderSide, token_id: &str, size: Decimal) -> Decimal {
    match (side, token_id) {
        (OrderSide::BUY, "YES") => current_position + size,   // Buy YES = increase position
        (OrderSide::BUY, "NO") => current_position - size,    // Buy NO = decrease position
        (OrderSide::SELL, "YES") => current_position - size,  // Sell YES = decrease position
        (OrderSide::SELL, "NO") => current_position + size,   // Sell NO = increase position
        _ => current_position  // Unknown token
    }
}

/// Merge YES and NO tokens to recover cash
pub fn merge_tokens(state: &mut MarketMakerState, yes_balance: Decimal, no_balance: Decimal) -> Decimal {
    let mergeable = Decimal::min(yes_balance, no_balance);
    
    if mergeable > Decimal::ZERO {
        state.cash += mergeable;  // Each pair = $1
        log::info!("Merged {} YES/NO pairs for ${}", mergeable, mergeable);
    }
    
    mergeable
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::marketcore::domain::band_config::BandConfig;
    
    #[test]
    fn test_round_price() {
        assert_eq!(round_price(dec!(0.0015)), dec!(0.002));
        assert_eq!(round_price(dec!(0.0014)), dec!(0.001));
        assert_eq!(round_price(dec!(0.5555)), dec!(0.556));
    }
    
    #[test]
    fn test_round_size() {
        assert_eq!(round_size(dec!(100.123)), dec!(100.12));
        assert_eq!(round_size(dec!(100.126)), dec!(100.13));
    }
    
    #[test]
    fn test_should_rebalance() {
        assert!(should_rebalance(dec!(1.0), None, dec!(0.01)));
        assert!(!should_rebalance(dec!(1.0), Some(dec!(1.005)), dec!(0.01)));
        assert!(should_rebalance(dec!(1.0), Some(dec!(1.02)), dec!(0.01)));
        assert!(should_rebalance(dec!(1.02), Some(dec!(1.0)), dec!(0.01)));
    }
    
    #[test]
    fn test_is_in_band() {
        let order = Order::new(
            "test".to_string(),
            OrderSide::BUY,
            "YES".to_string(),
            dec!(0.005),
            dec!(100.0),
            0,
        );
        
        assert!(is_in_band(&order, dec!(0.004), dec!(0.006)));
        assert!(!is_in_band(&order, dec!(0.006), dec!(0.008)));
        assert!(is_in_band(&order, dec!(0.005), dec!(0.005))); // Edge case: exact match
    }
    
    #[test]
    fn test_update_position() {
        let pos = dec!(100.0);
        
        // Buy YES increases position
        assert_eq!(update_position(pos, OrderSide::BUY, "YES", dec!(50.0)), dec!(150.0));
        
        // Buy NO decreases position
        assert_eq!(update_position(pos, OrderSide::BUY, "NO", dec!(50.0)), dec!(50.0));
        
        // Zero size doesn't change position
        assert_eq!(update_position(pos, OrderSide::BUY, "YES", Decimal::ZERO), pos);
    }
    
    #[test]
    fn test_calculate_target_price_mid() {
        use std::collections::BTreeMap;
        
        let mut orderbook = OrderBook::new();
        orderbook.bids.insert(dec!(0.5), dec!(100.0));
        orderbook.asks.insert(dec!(0.6), dec!(100.0));
        
        let target = calculate_target_price(&orderbook, TargetPriceMethod::Mid);
        assert_eq!(target, Some(dec!(0.55)));
    }
    
    #[test]
    fn test_calculate_target_price_microprice() {
        use std::collections::BTreeMap;
        
        let mut orderbook = OrderBook::new();
        orderbook.bids.insert(dec!(0.5), dec!(200.0));
        orderbook.asks.insert(dec!(0.6), dec!(100.0));
        
        let target = calculate_target_price(&orderbook, TargetPriceMethod::Microprice);
        // microprice = (0.5 * 100 + 0.6 * 200) / 300 = (50 + 120) / 300 = 170/300 = 0.566666...
        assert!(target.is_some());
        let val = target.unwrap();
        assert!(val > dec!(0.566) && val < dec!(0.567));
    }
    
    #[test]
    fn test_merge_tokens() {
        let mut state = MarketMakerState::new(dec!(1000.0), dec!(0.0));
        
        let merged = merge_tokens(&mut state, dec!(50.0), dec!(30.0));
        assert_eq!(merged, dec!(30.0));
        assert_eq!(state.cash, dec!(1030.0));
        
        // No merge if one balance is zero
        let merged2 = merge_tokens(&mut state, dec!(50.0), Decimal::ZERO);
        assert_eq!(merged2, Decimal::ZERO);
        assert_eq!(state.cash, dec!(1030.0));
    }
}
