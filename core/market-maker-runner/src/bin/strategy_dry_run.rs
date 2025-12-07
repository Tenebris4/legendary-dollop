use anyhow::Result;
use market_maker_runner::{config::RunnerConfig, dry_run_client::DryRunClient, runner::StrategyRunner};
use market_maker_core::marketcore::domain::config::MarketMakerConfig;
use poly_client::ClobClient;
use rust_decimal::Decimal;
use std::sync::Arc;
use std::fs::OpenOptions;
use std::io::Write;

#[tokio::main]
async fn main() -> Result<()> {
    // Load .env file
    dotenv::dotenv().ok();
    
    // Initialize file logging to app.log
    let log_file = OpenOptions::new()
        .create(true)
        .append(true)
        .open("app.log")?;
    
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .target(env_logger::Target::Pipe(Box::new(log_file)))
        .format(|buf, record| {
            writeln!(
                buf,
                "[{} {} {}] {}",
                chrono::Local::now().format("%Y-%m-%d %H:%M:%S"),
                record.level(),
                record.target(),
                record.args()
            )
        })
        .init();
    
    log::info!("========================================");
    log::info!("=== Market Maker Strategy Dry-Run ===");
    log::info!("========================================");
    log::info!("");
    log::info!("Mode: DRY-RUN (orders will NOT be sent to Polymarket)");
    log::info!("Orderbook: LIVE data from Polymarket API");
    log::info!("Orders: Simulated in-memory");
    log::info!("Log file: app.log");
    log::info!("");
    
    // Load configuration from environment
    let host = std::env::var("HOST").expect("HOST not set in .env");
    let chain_id: u64 = std::env::var("CHAIN_ID")
        .expect("CHAIN_ID not set in .env")
        .parse()
        .expect("Invalid CHAIN_ID");
    let private_key = std::env::var("PRIVATE_KEY").expect("PRIVATE_KEY not set in .env");
    let funder = std::env::var("PROXY_FUNDER").ok();
    let token_id = std::env::var("TOKEN_ID").expect("TOKEN_ID not set in .env");
    
    log::info!("Configuration:");
    log::info!("  Host: {}", host);
    log::info!("  Chain ID: {}", chain_id);
    log::info!("  Token ID: {}", token_id);
    log::info!("  Private Key: ***");
    log::info!("  Funder: {}", funder.as_deref().unwrap_or("Not set"));
    log::info!("");
    
    // Load strategy configuration
    let config = RunnerConfig::default();
    
    log::info!("Strategy Configuration:");
    log::info!("  Initial cash: ${}", config.strategy.initial_cash);
    log::info!("  Max position: {}", config.risk.max_position);
    log::info!("  Target price method: {}", config.strategy.target_price_method);
    log::info!("  Rebalance threshold: {}%", config.strategy.rebalance_threshold * 100.0);
    log::info!("");
    log::info!("Band Configuration:");
    log::info!("  Min margin: {}", config.band.min_margin);
    log::info!("  Avg margin: {}", config.band.avg_margin);
    log::info!("  Max margin: {}", config.band.max_margin);
    log::info!("  Min amount: {}", config.band.min_amount);
    log::info!("  Avg amount: {}", config.band.avg_amount);
    log::info!("  Max amount: {}", config.band.max_amount);
    log::info!("");
    log::info!("Execution Configuration:");
    log::info!("  Tick interval: {}ms", config.execution.tick_interval_ms);
    log::info!("  Max ticks: {:?}", config.execution.max_ticks);
    log::info!("");
    
    // Create CLOB client
    let clob_client = ClobClient::new(
        host,
        Some(chain_id),
        Some(private_key),
        None,
        None,
        funder,
    );
    
    // Create dry-run client
    let client = Arc::new(DryRunClient::new(clob_client, token_id.clone()));
    
    // Create market maker config
    let band_config = config.to_band_config()?;
    let mm_config = MarketMakerConfig {
        band_config,
        initial_cash: Decimal::from_f64_retain(config.strategy.initial_cash).unwrap(),
        initial_position: Decimal::ZERO,
        target_price_method: config.to_target_price_method(),
        rebalance_threshold: Decimal::from_f64_retain(config.strategy.rebalance_threshold).unwrap(),
        max_position: Decimal::from_f64_retain(config.risk.max_position).unwrap(),
    };
    
    // Create and run strategy
    let mut runner = StrategyRunner::new(
        client.clone(),
        mm_config,
        config.execution.tick_interval_ms,
        config.execution.max_ticks,
    );
    
    log::info!("🚀 Starting strategy execution...");
    log::info!("");
    
    // Run the strategy
    if let Err(e) = runner.run().await {
        log::error!("❌ Strategy execution failed: {}", e);
        return Err(e);
    }
    
    log::info!("");
    log::info!("========================================");
    log::info!("=== Dry-Run Complete ===");
    log::info!("========================================");
    log::info!("");
    log::info!("📋 Summary of simulated orders:");
    
    let all_orders = client.get_all_orders();
    log::info!("  Total orders placed: {}", all_orders.len());
    
    let buy_orders: Vec<_> = all_orders.iter()
        .filter(|o| matches!(o.side, market_maker_core::marketcore::domain::order::OrderSide::BUY))
        .collect();
    let sell_orders: Vec<_> = all_orders.iter()
        .filter(|o| matches!(o.side, market_maker_core::marketcore::domain::order::OrderSide::SELL))
        .collect();
    
    log::info!("  Buy orders: {}", buy_orders.len());
    log::info!("  Sell orders: {}", sell_orders.len());
    log::info!("");
    
    if !all_orders.is_empty() {
        log::info!("Recent orders:");
        for (i, order) in all_orders.iter().rev().take(10).enumerate() {
            log::info!("  {}. {} {} @ ${} (size: {}, status: {:?})",
                i + 1,
                match order.side {
                    market_maker_core::marketcore::domain::order::OrderSide::BUY => "BUY ",
                    market_maker_core::marketcore::domain::order::OrderSide::SELL => "SELL",
                },
                order.token_id,
                order.price,
                order.size,
                order.status
            );
        }
    }
    
    log::info!("");
    log::info!("✅ Dry-run completed successfully!");
    log::info!("📄 Full logs saved to: app.log");
    log::info!("");
    
    Ok(())
}
