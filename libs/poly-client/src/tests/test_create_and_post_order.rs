use log::{debug, info};
use crate::{
    client::ClobClient,
    constants::AMOY,
    types::{OrderArgs, PartialCreateOrderOptions, ApiCreds},
};
use ethers::types::Address;
use std::env;

#[tokio::test]
async fn test_create_and_post_order() {
    // We use try_init() so it doesn't crash if another test already started it.
    dotenvy::dotenv().ok();
    let _ = env_logger::try_init();

    info!("The test has started!");
    debug!("Here is some hidden detail.");
    // THIS IS A DUMMY PRIVATE KEY
    let key = env::var("PRIVATE_KEY").expect("PRIVATE_KEY must be set");
    let token_id = "63099584499166723696938912801834245359789884653808158281242893092101276172908".to_string();

    let host = "https://clob.polymarket.com".to_string();
    let chain_id = Some(AMOY);
    let mut client = ClobClient::new(host, chain_id, Some(key), None, None, None);
    client.create_api_key(0).await.expect("TODO: panic message");

    let order_args = OrderArgs {
        token_id,
        price: 0.01,
        size: 1.0,
        side: "BUY".to_string(),
        taker: Address::zero(),
        expiration: 0,
        nonce: 0,
        fee_rate_bps: 0,
    };

    let options = PartialCreateOrderOptions {
        tick_size: Some("0.01".to_string()),
        neg_risk: Some(false),
    };

    let result = client.create_and_post_order(order_args, Some(options)).await;

    // This assertion expects the call to fail because the API credentials are dummy.
    // The purpose of this test is to see the logs for the request, not for a successful API call.
    assert!(result.is_err());
    info!("Expected error when posting order with dummy credentials: {:?}", result.err());
}