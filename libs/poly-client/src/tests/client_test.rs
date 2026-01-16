use std::env;
use log::{info, logger, Log};
use crate::client::ClobClient;

#[tokio::test]
async fn test_get_ok() {
    let client = ClobClient::new("https://clob.polymarket.com".to_string(), None, None, None, None, None);
    let result = client.get_ok().await;
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), r#""OK""#);
}

#[tokio::test]
async fn test_get_server_time() {
    let client = ClobClient::new("https://clob.polymarket.com".to_string(), None, None, None, None, None);
    let result = client.get_server_time().await;
    println!("Server time: {:?}", result);
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_get_midpoint() {
    let client = ClobClient::new("https://clob.polymarket.com".to_string(), None, None, None, None, None);
    // Yes on Trump winning 2024 election
    let token_id = "9000000000000000000000000000000000000000000000000000000000000000";
    let result = client.get_midpoint(token_id).await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_get_order_book() {
    let client = ClobClient::new("https://clob.polymarket.com".to_string(), None, None, None, None, None);
    // Yes on Trump winning 2024 election
    let token_id = "9000000000000000000000000000000000000000000000000000000000000000";
    let result = client.get_order_book(token_id).await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_get_markets() {
    let mut client = ClobClient::new("https://clob.polymarket.com".to_string(), None, None, None, None, None);
    let creds = client.create_or_derive_api_key(0).await.expect("Expect getting creds");
    client.set_api_creds(Some(creds));
    let result = client.get_markets(None).await;
    println!("Markets: {:?}", result);
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_get_trades() {
    dotenvy::dotenv().ok();
    let key = env::var("PRIVATE_KEY").expect("PRIVATE_KEY must be set");

    let host = "https://clob.polymarket.com".to_string();
    let chain_id = Some(137);
    let mut client = ClobClient::new(host, chain_id, Some(key), None, None, None);
    let creds = client.create_or_derive_api_key(0).await.expect("Expect getting creds");
    client.set_api_creds(Some(creds));
    println!("API credentials set in client.: {:?}", client.get_api_creds());
    let params = crate::types::TradeParams {
        id: None,
        maker_address: None,
        market: None,
        asset_id: None,
        before: None,
        after: None,
    };
    let result = client.get_trades(params, None).await.unwrap();
    println!("Trades: {}", serde_json::json!(result).to_string());
}
