use anyhow::Result;
use market_maker_runner::polymarket_client::PolymarketClient;
use market_maker_core::ports::client_port::PolyClientTrait;
use poly_client::ClobClient;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .init();
    
    // Load .env file
    dotenv::dotenv().ok();
    
    log::info!("========================================");
    log::info!("=== get_trades() API Integration Test ===");
    log::info!("========================================");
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
    
    // Create Polymarket client
    let client = PolymarketClient::new(clob_client, token_id.clone());
    
    log::info!("🔍 Testing get_trades() API call...");
    log::info!("");
    
    // Test 1: Call get_trades
    match client.get_trades().await {
        Ok(trades) => {
            log::info!("✅ get_trades() call successful!");
            log::info!("");
            log::info!("📊 Trades Summary:");
            log::info!("  Total trades fetched: {}", trades.len());
            log::info!("");
            
            if trades.is_empty() {
                log::info!("ℹ️  No recent trades found for this token");
                log::info!("   This is normal if:");
                log::info!("   - The market is inactive");
                log::info!("   - No trades have occurred recently");
                log::info!("   - You haven't placed any orders yet");
            } else {
                log::info!("📋 Recent Trades (showing up to 10):");
                log::info!("");
                
                for (i, trade) in trades.iter().take(10).enumerate() {
                    log::info!("  {}. Order ID: {}", i + 1, trade.order_id);
                    log::info!("     Side: {:?}", trade.side);
                    log::info!("     Token: {}", trade.token_id);
                    log::info!("     Price: ${}", trade.price);
                    log::info!("     Size: {}", trade.size);
                    log::info!("     Timestamp: {}", trade.timestamp);
                    log::info!("");
                }
                
                if trades.len() > 10 {
                    log::info!("  ... and {} more trades", trades.len() - 10);
                    log::info!("");
                }
            }
            
            log::info!("========================================");
            log::info!("=== Test Complete ===");
            log::info!("========================================");
            log::info!("");
            log::info!("✅ get_trades() integration verified!");
            log::info!("   The API call works correctly and parses responses.");
            log::info!("");
        }
        Err(e) => {
            log::error!("❌ get_trades() call failed!");
            log::error!("");
            log::error!("Error: {}", e);
            log::error!("");
            log::error!("Troubleshooting:");
            log::error!("  1. Check if TOKEN_ID is correct");
            log::error!("  2. Verify API endpoint is accessible");
            log::error!("  3. Check network connectivity");
            log::error!("  4. Review error message above for details");
            log::error!("");
            
            return Err(e.into());
        }
    }
    
    Ok(())
}
