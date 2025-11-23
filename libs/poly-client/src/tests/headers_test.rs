use crate::headers::create_level_1_headers;
use crate::signer::PolySigner;
use chrono::Utc;
use std::collections::HashMap;
use std::env;

// publicly known private keys from python tests
const CHAIN_ID: u64 = 137;

const POLY_ADDRESS: &str = "POLY_ADDRESS";
const POLY_NONCE: &str = "POLY_NONCE";
const POLY_SIGNATURE: &str = "POLY_SIGNATURE";
const POLY_TIMESTAMP: &str = "POLY_TIMESTAMP";

#[tokio::test]
async fn test_create_level_1_headers_with_different_signer() {
    dotenvy::dotenv().ok();
    let _ = env_logger::try_init();

    let private_key_1 = env::var("PRIVATE_KEY").expect("PRIVATE_KEY must be set");
    let signer_1 = PolySigner::new(&private_key_1, CHAIN_ID);

    // Test with the first signer
    let l1_headers_1 = create_level_1_headers(&signer_1, None).await;

    log::info!("Level 1 Headers from Signer 1: {:?}", l1_headers_1);
}

