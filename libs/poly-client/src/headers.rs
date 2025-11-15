use crate::signer::PolySigner;
use crate::types::{ApiCreds, ClobAuth, RequestArgs};
use chrono::Utc;
use hmac::{Hmac, Mac};
use log::info;
use sha2::Sha256;
use alloy_primitives::U256;
use alloy_sol_types::SolStruct;

type HmacSha256 = Hmac<Sha256>;
const CLOB_DOMAIN_NAME: &str = "ClobAuthDomain";
const CLOB_VERSION: &str = "1";
const MSG_TO_SIGN: &str = "This message attests that I control the given wallet";


pub async fn create_level_1_headers(signer: &PolySigner, nonce: Option<u64>) -> Vec<(String, String)> {
    let timestamp = Utc::now().timestamp();
    let signature = sign_clob_auth_message(signer, timestamp, nonce.unwrap_or(0)).await;

    log::info!("Level 1 Signature: {}", signature);

    let headers = vec![
        ("POLY_ADDRESS".to_string(), signer.address().to_checksum(None)),
        ("POLY_SIGNATURE".to_string(), format!("{}{}", "0x", signature)),
        ("POLY_TIMESTAMP".to_string(), timestamp.to_string()),
        ("POLY_NONCE".to_string(), nonce.unwrap_or(0).to_string()),
    ];

    log::info!("Level 1 Headers: {:?}", headers);
    headers
}

pub fn create_level_2_headers(
    signer: &PolySigner,
    creds: &ApiCreds,
    request_args: &RequestArgs,
) -> Vec<(String, String)> {
    let timestamp = Utc::now().timestamp().to_string();
    let signature = build_hmac_signature(
        &creds.api_secret.as_str(),
        &timestamp.as_str(),
        &request_args.method.as_str(),
        &request_args.request_path.as_str(),
        request_args.body.as_deref(),
    );

    vec![
        ("POLY_ADDRESS".to_string(), signer.address().to_checksum(None)),
        ("POLY_SIGNATURE".to_string(), signature),
        ("POLY_TIMESTAMP".to_string(), timestamp),
        ("POLY_API_KEY".to_string(), creds.api_key.as_str().to_string()),
        ("POLY_PASSPHRASE".to_string(), creds.api_passphrase.as_str().to_string()),
    ]
}

fn build_hmac_signature(
    secret: &str,
    timestamp: &str,
    method: &str,
    request_path: &str,
    body: Option<&str>,
) -> String {
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).unwrap();
    let mut message = format!("{}{}{}", timestamp, method, request_path);
    if let Some(b) = body {
        message.push_str(b);
    }
    mac.update(message.as_bytes());
    base64::encode(mac.finalize().into_bytes())
}

async fn sign_clob_auth_message(signer: &PolySigner, timestamp: i64, nonce: u64) -> String {
    let domain = alloy_sol_types::eip712_domain!(
        name: CLOB_DOMAIN_NAME.to_string(),
        version: CLOB_VERSION.to_string(),
        chain_id: signer.get_chain_id(),
    );

    info!("address: {:?}", signer.address());
    let clob_auth_message = ClobAuth {
        address: signer.address(),
        timestamp: timestamp.to_string(),
        nonce: U256::from(nonce),
        message: MSG_TO_SIGN.to_string(),
    };

    info!("domain.hash_struct(): {:?}", domain.hash_struct());
    let auth_struct_hash = &clob_auth_message.eip712_signing_hash(&domain);
    info!("auth_struct_hash: {:?}", auth_struct_hash);
    let signature = signer.sign_typed_data::<ClobAuth>(auth_struct_hash).await.unwrap();
    info!("Signature: {:?}", signature);

    hex::encode(signature.as_bytes())
}