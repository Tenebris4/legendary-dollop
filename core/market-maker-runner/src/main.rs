mod config;
mod mock_client;
mod polymarket_client;
mod runner;

use anyhow::Result;
use config::RunnerConfig;
use market_maker_core::marketcore::domain::config::MarketMakerConfig;
use mock_client::MockPolyClient;
use runner::StrategyRunner;
use rust_decimal::Decimal;
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .init();
    
    log::info!("Market Maker Runner starting...");
    
    // Load configuration
    let config = if let Some(config_path) = std::env::args().nth(1) {
        log::info!("Loading config from: {}", config_path);
        RunnerConfig::from_file(&config_path)?
    } else {
        log::info!("No config file provided, using defaults");
        RunnerConfig::default()
    };
    
    log::info!("Configuration loaded:");
    log::info!("  Initial cash: ${}", config.strategy.initial_cash);
    log::info!("  Max position: {}", config.risk.max_position);
    log::info!("  Band config: min_margin={}, avg_margin={}, max_margin={}",
        config.band.min_margin,
        config.band.avg_margin,
        config.band.max_margin
    );
    
    // Create band config
    let band_config = config.to_band_config()?;
    
    // Create market maker config
    let mm_config = MarketMakerConfig {
        band_config,
        initial_cash: Decimal::from_f64_retain(config.strategy.initial_cash).unwrap(),
        initial_position: Decimal::ZERO,
        target_price_method: config.to_target_price_method(),
        rebalance_threshold: Decimal::from_f64_retain(config.strategy.rebalance_threshold).unwrap(),
        max_position: Decimal::from_f64_retain(config.risk.max_position).unwrap(),
    };
    
    // Create mock client for testing
    // TODO: Replace with real PolymarketClient when ready
    let client = Arc::new(MockPolyClient::new());
    
    log::info!("Using MockPolyClient for testing");
    
    // Create and run strategy
    let mut runner = StrategyRunner::new(
        client,
        mm_config,
        config.execution.tick_interval_ms,
        config.execution.max_ticks,
    );
    
    log::info!("Starting strategy execution...");
    runner.run().await?;
    
    log::info!("Strategy runner completed successfully");
    
    Ok(())
}
