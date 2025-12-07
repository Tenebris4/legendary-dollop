use anyhow::Result;
use market_maker_core::marketcore::{
    domain::config::MarketMakerConfig,
    service::market_maker_service::MarketMakerService,
};
use market_maker_core::ports::client_port::PolyClientTrait;
use rust_decimal::Decimal;
use std::sync::Arc;
use std::time::Duration;
use tokio::time;

pub struct StrategyRunner<C: PolyClientTrait> {
    client: Arc<C>,
    market_maker: MarketMakerService,
    tick_interval: Duration,
    max_ticks: Option<usize>,
}

impl<C: PolyClientTrait> StrategyRunner<C> {
    pub fn new(
        client: Arc<C>,
        config: MarketMakerConfig,
        tick_interval_ms: u64,
        max_ticks: Option<usize>,
    ) -> Self {
        Self {
            client,
            market_maker: MarketMakerService::new(config),
            tick_interval: Duration::from_millis(tick_interval_ms),
            max_ticks,
        }
    }
    
    /// Run a single tick of the strategy
    pub async fn run_tick(&mut self) -> Result<()> {
        // 1. Fetch recent trades/fills
        let trades = self.client.get_trades().await?;
        
        if !trades.is_empty() {
            log::info!("💰 Detected {} fills", trades.len());
            for trade in &trades {
                log::info!("   Fill: {} {} @ ${} (size: {})", 
                    match trade.side {
                        market_maker_core::marketcore::domain::order::OrderSide::BUY => "BUY",
                        market_maker_core::marketcore::domain::order::OrderSide::SELL => "SELL",
                    },
                    trade.token_id,
                    trade.price,
                    trade.size
                );
            }
            
            // Process fills to update inventory
            self.market_maker.process_fills(trades);
        }
        
        // 2. Fetch current orderbook
        let orderbook = self.client.get_orderbook().await?;
        
        log::debug!("Fetched orderbook - Best bid: {:?}, Best ask: {:?}", 
            orderbook.best_bid(), 
            orderbook.best_ask()
        );
        
        // 3. Run market maker logic
        self.market_maker.on_tick(&orderbook);
        
        // 4. Get the state to see what orders were placed/cancelled
        let state = self.market_maker.state();
        
        log::info!(
            "Tick {} - Position: {}, Cash: ${}, Active orders: {}, Target: {:?}",
            state.tick_counter,
            state.position,
            state.cash,
            state.active_orders.len(),
            state.current_target_price
        );
        
        Ok(())
    }
    
    /// Run the strategy continuously
    pub async fn run(&mut self) -> Result<()> {
        log::info!("Starting strategy runner...");
        log::info!("Tick interval: {:?}", self.tick_interval);
        log::info!("Max ticks: {:?}", self.max_ticks);
        
        let mut tick_count = 0;
        let mut interval = time::interval(self.tick_interval);
        
        loop {
            interval.tick().await;
            
            if let Err(e) = self.run_tick().await {
                log::error!("Error during tick {}: {}", tick_count, e);
                // Continue running despite errors
            }
            
            tick_count += 1;
            
            // Check if we've reached max ticks
            if let Some(max) = self.max_ticks {
                if tick_count >= max {
                    log::info!("Reached max ticks ({}), stopping...", max);
                    break;
                }
            }
        }
        
        // Print final statistics
        self.print_final_stats().await?;
        
        Ok(())
    }
    
    async fn print_final_stats(&self) -> Result<()> {
        let orderbook = self.client.get_orderbook().await?;
        let mid_price = if let (Some(bid), Some(ask)) = (orderbook.best_bid(), orderbook.best_ask()) {
            (bid + ask) / Decimal::from(2)
        } else {
            Decimal::ZERO
        };
        
        let stats = self.market_maker.get_stats(mid_price);
        
        log::info!("=== Final Statistics ===");
        log::info!("Final position: {}", stats.final_position);
        log::info!("Final cash: ${}", stats.final_cash);
        log::info!("Total trades: {}", stats.total_trades);
        log::info!("Maker trades: {}", stats.maker_trades);
        log::info!("Total volume: {}", stats.total_volume);
        log::info!("Total fees: ${}", stats.total_fees);
        log::info!("Average trade size: {}", stats.avg_trade_size);
        log::info!("Final PnL: ${}", stats.final_pnl);
        
        Ok(())
    }
    
    pub fn get_market_maker(&self) -> &MarketMakerService {
        &self.market_maker
    }
}
