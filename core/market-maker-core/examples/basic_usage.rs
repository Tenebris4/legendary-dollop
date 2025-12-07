use market_maker_core::marketcore::{
    domain::{
        band_config::BandConfig,
        config::{MarketMakerConfig, TargetPriceMethod},
        orderbook::{OrderBook, OrderedFloat},
    },
    service::market_maker_service::MarketMakerService,
};
use std::collections::BTreeMap;

fn main() {
    // Initialize logging
    env_logger::init();
    
    // Create band configuration
    let band_config = BandConfig::new(
        0.001,  // min_margin
        0.002,  // avg_margin
        0.004,  // max_margin
        200.0,  // min_amount
        500.0,  // avg_amount
        1000.0, // max_amount
    ).expect("Invalid band config");
    
    // Create market maker configuration
    let config = MarketMakerConfig {
        band_config,
        initial_cash: 10000.0,
        initial_position: 0.0,
        target_price_method: TargetPriceMethod::Mid,
        rebalance_threshold: 0.01,
        max_position: 1000.0,
    };
    
    // Initialize market maker service
    let mut mm = MarketMakerService::new(config);
    
    // Create a sample orderbook
    let mut orderbook = OrderBook::new();
    
    // Add some bids and asks
    orderbook.bids.insert(OrderedFloat(0.005), 1000.0);
    orderbook.bids.insert(OrderedFloat(0.004), 1500.0);
    orderbook.bids.insert(OrderedFloat(0.003), 2000.0);
    
    orderbook.asks.insert(OrderedFloat(0.006), 1000.0);
    orderbook.asks.insert(OrderedFloat(0.007), 1500.0);
    orderbook.asks.insert(OrderedFloat(0.008), 2000.0);
    
    println!("Starting market maker...");
    println!("Initial state:");
    println!("  Cash: ${:.2}", mm.state().cash);
    println!("  Position: {:.2}", mm.state().position);
    println!("  Active orders: {}", mm.state().active_orders.len());
    
    // Run a few ticks
    for i in 1..=5 {
        println!("\n--- Tick {} ---", i);
        mm.on_tick(&orderbook);
        
        println!("  Target price: {:.4}", mm.state().current_target_price.unwrap_or(0.0));
        println!("  Position: {:.2}", mm.state().position);
        println!("  Cash: ${:.2}", mm.state().cash);
        println!("  Active orders: {}", mm.state().active_orders.len());
        
        // Simulate some price movement
        if i % 2 == 0 {
            // Move prices up slightly
            let mut new_bids = BTreeMap::new();
            let mut new_asks = BTreeMap::new();
            
            for (price, vol) in orderbook.bids.iter() {
                new_bids.insert(OrderedFloat(price.0 + 0.0001), *vol);
            }
            for (price, vol) in orderbook.asks.iter() {
                new_asks.insert(OrderedFloat(price.0 + 0.0001), *vol);
            }
            
            orderbook.bids = new_bids;
            orderbook.asks = new_asks;
        }
    }
    
    // Get final statistics
    let final_mid = (orderbook.best_bid().unwrap() + orderbook.best_ask().unwrap()) / 2.0;
    let stats = mm.get_stats(final_mid);
    
    println!("\n=== Final Statistics ===");
    println!("Final position: {:.2}", stats.final_position);
    println!("Final cash: ${:.2}", stats.final_cash);
    println!("Total trades: {}", stats.total_trades);
    println!("Maker trades: {}", stats.maker_trades);
    println!("Total volume: {:.2}", stats.total_volume);
    println!("Total fees: ${:.4}", stats.total_fees);
    println!("Average trade size: {:.2}", stats.avg_trade_size);
    println!("Final PnL: ${:.2}", stats.final_pnl);
}
