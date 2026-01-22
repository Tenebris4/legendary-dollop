use dotenvy::dotenv;
use poly_client::client::ClobClient;
use poly_client::types::{MarketOrderArgs, OrderType};
use std::env;
use alloy_primitives::Address;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    env_logger::init();
    dotenv().ok();

    let host = env::var("CLOB_HOST").unwrap_or_else(|_| "https://clob.polymarket.com".to_string());
    let chain_id = env::var("CHAIN_ID")
        .unwrap_or_else(|_| "137".to_string())
        .parse::<u64>()?;
    let private_key = env::var("PRIVATE_KEY").expect("PRIVATE_KEY must be set");
    let funder = env::var("FUNDER").ok();

    // Initialize client
    let mut client = ClobClient::new(
        host,
        Some(chain_id),
        Some(private_key),
        None,
        Some(1), // signature_type: 1 for email/Magic wallet
        funder,
    );

    // Create or derive API credentials
    let creds = client.create_or_derive_api_key(0).await?;
    client.set_api_creds(Some(creds));

    println!("✓ Client initialized");

    // Example 1: Market order with auto-calculated price
    let token_id = env::var("TOKEN_ID").expect("TOKEN_ID must be set for testing");
    
    println!("\n=== Example 1: Market Order with Auto-Calculated Price ===");
    let market_order_args = MarketOrderArgs {
        token_id: token_id.clone(),
        amount: 1.0, // $10 worth
        side: "BUY".to_string(),
        price: None, // Let the client calculate the price
        fee_rate_bps: 0, // Will be auto-resolved
        nonce: 0,
        taker: Address::ZERO,
        order_type: Some(OrderType::Fok), // Fill-or-Kill
    };

    match client.create_market_order(market_order_args, None).await {
        Ok(signed_order) => {
            println!("✓ Market order created successfully");
            println!("  Order ID: {}", signed_order.order.salt);
            println!("  Maker Amount: {}", signed_order.order.makerAmount);
            println!("  Taker Amount: {}", signed_order.order.takerAmount);
            println!("  Signature: {}", signed_order.signature);

            // Post the order
            match client.post_order(signed_order, OrderType::Fok).await {
                Ok(response) => {
                    println!("✓ Order posted successfully");
                    println!("  Response: {}", serde_json::to_string_pretty(&response)?);
                }
                Err(e) => {
                    eprintln!("✗ Failed to post order: {}", e);
                }
            }
        }
        Err(e) => {
            eprintln!("✗ Failed to create market order: {}", e);
        }
    }

    // Example 2: Market order with explicit price
    println!("\n=== Example 2: Market Order with Explicit Price ===");
    let market_order_args_explicit = MarketOrderArgs {
        token_id: token_id.clone(),
        amount: 1.0,
        side: "SELL".to_string(),
        price: Some(0.55), // Explicit price
        fee_rate_bps: 0,
        nonce: 0,
        taker: Address::ZERO,
        order_type: Some(OrderType::Fok),
    };

    match client.create_market_order(market_order_args_explicit, None).await {
        Ok(signed_order) => {
            println!("✓ Market order with explicit price created");
            println!("  Order ID: {}", signed_order.order.salt);
            println!("  Price used: 0.55");
        }
        Err(e) => {
            eprintln!("✗ Failed to create market order: {}", e);
        }
    }

    Ok(())
}
