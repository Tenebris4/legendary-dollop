use std::env;
use env_logger::init;
use crate::client::ClobClient;

#[tokio::test]
async fn test_create_api_key() {
    dotenvy::dotenv().ok();
    let _ = init();

    let private_key = env::var("PRIVATE_KEY").expect("PRIVATE_KEY must be set");

    let host = env::var("CLOB_API_URL").unwrap_or("https://clob.polymarket.com".to_string());
    let chain_id = Some(137);
    let funder = "0x0000000000000000000000000000000000000000".to_string();
    let signature_type = 1;

    let mut client = ClobClient::new(host, chain_id, Some(private_key), None, Some(signature_type), Some(funder));

    println!("{}", crate::constants::CREDENTIAL_CREATION_WARNING);

    let creds = client.create_or_derive_api_key(0).await;
    
    println!("Successfully created API credentials: {:?}", creds);
}
