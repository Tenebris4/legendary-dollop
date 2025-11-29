use log::{debug, info};
use crate::{
    client::ClobClient,
    constants::AMOY,
    types::{OrderArgs, PartialCreateOrderOptions, ApiCreds},
};
use std::env;
use alloy_primitives::Address;

#[tokio::test]
async fn test_create_and_post_order() {
    // We use try_init() so it doesn't crash if another test already started it.
    dotenvy::dotenv().ok();
    let _ = env_logger::try_init();

    info!("The test has started!");
    // THIS IS A DUMMY PRIVATE KEY
    let key = env::var("PRIVATE_KEY").expect("PRIVATE_KEY must be set");
    let token_id = "16419649354067298412736919830777830730026677464626899811394461690794060330642".to_string();
    let funder = "0xF6205AEb0f169328525c112A240B6b0f778c75cD";

    let host = "https://clob.polymarket.com".to_string();
    let chain_id = Some(137);
    let mut client = ClobClient::new(host, chain_id, Some(key), None, Some(1), Some(funder.to_string()));
    let creds = client.create_or_derive_api_key(0).await.expect("Expect getting creds");
    client.set_api_creds(Some(creds));
    debug!("API credentials set in client.: {:?}", client.get_api_creds());

    let order_args = OrderArgs {
        token_id,
        price: 0.01,
        size: 5.0,
        side: "BUY".to_string(),
        taker: Address::ZERO,
        expiration: 0,
        nonce: 0,
        fee_rate_bps: 0,
    };

    let options = PartialCreateOrderOptions {
        tick_size: None,
        neg_risk: Some(true),
    };

    let result = client.create_and_post_order(order_args, Some(options)).await;

    // This assertion expects the call to fail because the API credentials are dummy.
    // The purpose of this test is to see the logs for the request, not for a successful API call.
    assert!(result.is_err());
    info!("Expected error when posting order with dummy credentials: {:?}", result.err());
}
