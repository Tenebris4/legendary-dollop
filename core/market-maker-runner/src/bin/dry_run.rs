use anyhow::Result;
use market_maker_runner::polymarket_client::PolymarketClient;
use poly_client::ClobClient;
use market_maker_core::ports::client_port::PolyClientTrait;

#[tokio::main]
async fn main() -> Result<()> {
    // Load .env file
    dotenv::dotenv().ok();
    
    // Initialize logging
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .init();
    
    log::info!("=== Polymarket Orderbook Dry Run Test ===");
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
    
    // Create CLOB client
    let clob_client = ClobClient::new(
        host,
        Some(chain_id),
        Some(private_key),
        None,  // API creds will be derived if needed
        None,  // Default signature type
        funder,
    );
    
    // Create Polymarket client adapter
    let client = PolymarketClient::new(clob_client, token_id.clone());
    
    log::info!("Fetching orderbook...");
    
    // Fetch orderbook
    match client.get_orderbook().await {
        Ok(orderbook) => {
            log::info!("✅ Successfully fetched orderbook!");
            log::info!("");
            log::info!("=== Orderbook Summary ===");
            
            // Best bid and ask
            if let Some(best_bid) = orderbook.best_bid() {
                log::info!("Best Bid: {}", best_bid);
            } else {
                log::warn!("No bids in orderbook");
            }
            
            if let Some(best_ask) = orderbook.best_ask() {
                log::info!("Best Ask: {}", best_ask);
            } else {
                log::warn!("No asks in orderbook");
            }
            
            // Spread
            if let (Some(bid), Some(ask)) = (orderbook.best_bid(), orderbook.best_ask()) {
                let spread = ask - bid;
                let mid = (bid + ask) / rust_decimal::Decimal::from(2);
                log::info!("Mid Price: {}", mid);
                log::info!("Spread: {} ({:.2}%)", spread, (spread / mid * rust_decimal::Decimal::from(100)));
            }
            
            log::info!("");
            log::info!("=== Top 5 Bids ===");
            for (i, (price, size)) in orderbook.bids.iter().rev().take(5).enumerate() {
                log::info!("  {}. Price: {} | Size: {}", i + 1, price, size);
            }
            
            log::info!("");
            log::info!("=== Top 5 Asks ===");
            for (i, (price, size)) in orderbook.asks.iter().take(5).enumerate() {
                log::info!("  {}. Price: {} | Size: {}", i + 1, price, size);
            }
            
            log::info!("");
            log::info!("Total bids: {}", orderbook.bids.len());
            log::info!("Total asks: {}", orderbook.asks.len());
        }
        Err(e) => {
            log::error!("❌ Failed to fetch orderbook: {}", e);
            log::error!("");
            log::error!("Possible reasons:");
            log::error!("  1. Invalid token_id");
            log::error!("  2. Network connectivity issues");
            log::error!("  3. Polymarket API is down");
            log::error!("");
            log::error!("Please verify the token_id and try again.");
            return Err(e.into());
        }
    }
    
    log::info!("");
    log::info!("=== Test Complete ===");
    
    Ok(())
}
