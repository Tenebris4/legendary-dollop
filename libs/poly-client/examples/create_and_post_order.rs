use alloy_primitives::Address;
use dotenvy::dotenv;
use log::{debug, info};
use poly_client::client::ClobClient;
use poly_client::types::{OrderArgs, PartialCreateOrderOptions};
use std::env;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv().ok();
    env_logger::init();

    info!("Starting create_and_post_order example");

    let host = env::var("POLY_HOST").expect("POLY_HOST must be set");
    let chain_id = env::var("CHAIN_ID")
        .map(|s| s.parse::<u64>().ok())
        .ok()
        .flatten();
    let key = env::var("PRIVATE_KEY").expect("PRIVATE_KEY must be set");

    // Optional: Funder address if different from signer
    let funder = env::var("POLY_FUNDER").ok();

    let mut client = ClobClient::new(
        host,
        chain_id,
        Some(key),
        None,
        Some(1), // Signature type 1 (EIP-712)
        funder,
    );

    // Authenticate
    info!("Authenticating...");
    let creds = client.create_or_derive_api_key(0).await?;
    client.set_api_creds(Some(creds));
    debug!("API credentials set");

    // Order parameters
    // You can change these or make them command line arguments
    let token_id = env::var("POLY_TOKEN_ID").unwrap_or_else(|_| {
        "16419649354067298412736919830777830730026677464626899811394461690794060330642".to_string()
    });
    let price = 0.01;
    let size = 5.0;
    let side = "BUY".to_string();

    let order_args = OrderArgs {
        token_id,
        price,
        size,
        side,
        taker: Address::ZERO,
        expiration: 0,
        nonce: 0,
        fee_rate_bps: 0,
    };

    let options = PartialCreateOrderOptions {
        tick_size: None,
        neg_risk: Some(true),
    };

    info!("Creating and posting order...");
    match client
        .create_and_post_order(order_args, Some(options))
        .await
    {
        Ok(response) => {
            info!("Order posted successfully: {:?}", response);
        }
        Err(e) => {
            // It's expected to fail if using dummy keys or insufficient funds
            info!(
                "Order post returned error (this might be expected): {:?}",
                e
            );
        }
    }

    Ok(())
}
