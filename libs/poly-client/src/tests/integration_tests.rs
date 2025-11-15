use crate::client::ClobClient;
use crate::types::ApiCreds;
use dotenvy::dotenv;
use std::env;

async fn setup_client() -> ClobClient {
    dotenv().ok();
    env_logger::init(); // Initialize logger

    let host = env::var("DEV_URL").expect("DEV_URL not set");
    let private_key = env::var("PRIVATE_KEY").expect("PRIVATE_KEY not set");
    let chain_id = env::var("CHAIN_ID")
        .expect("CHAIN_ID not set")
        .parse::<u64>()
        .expect("CHAIN_ID is not a valid u64");

    ClobClient::new(host, Some(chain_id), Some(private_key), None, None, None)
}

#[tokio::test]
async fn test_create_api_key() {
    let mut client = setup_client().await;

    // Use a random nonce for each test to avoid conflicts if the API doesn't handle repeated nonces well
    let nonce = rand::random::<u64>();
    log::info!("Using nonce: {}", nonce);

    let result = client.create_api_key(nonce).await;

    assert!(result.is_ok(), "create_api_key failed: {:?}", result.err());

    let creds = client.creds.expect("API credentials should be set");
    log::info!("Received API Credentials: {:?}", creds);

    assert!(!creds.key.is_empty(), "API key should not be empty");
    assert!(!creds.secret.is_empty(), "API secret should not be empty");
}

// You can add more integration tests here
