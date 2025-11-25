use crate::signer::PolySigner;
use crate::types::{ApiCreds, ClobAuth, RequestArgs};
use chrono::Utc;
use hmac::{Hmac, Mac};
use log::{debug, info};
use sha2::Sha256;
use alloy_primitives::U256;
use alloy_sol_types::SolStruct;
use base64::{decode_config, encode_config, URL_SAFE};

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
    debug!("Creating level 2 headers with timestamp: {}\n", timestamp);
    debug!("Request Args method: {:?}", request_args.method);
    debug!("Request Args req path: {:?}", request_args.request_path);
    debug!("API Creds: {:?}", creds);
    debug!("Body for signature: {:?}\n", request_args.body);
    let signature = build_hmac_signature(
        &creds.secret.as_str(),
        &timestamp.as_str(),
        &request_args.method.as_str(),
        &request_args.request_path.as_str(),
        request_args.body.as_deref(),
    ).expect("Failed to build HMAC signature");

    println!("SIGNATURE FOR CREATING LEVEL 2 HEADRS: {:?}", signature);

    vec![
        ("POLY_ADDRESS".to_string(), signer.address().to_checksum(None)),
        ("POLY_SIGNATURE".to_string(), signature),
        ("POLY_TIMESTAMP".to_string(), timestamp.to_string()),
        ("POLY_API_KEY".to_string(), creds.api_key.as_str().to_string()),
        ("POLY_PASSPHRASE".to_string(), creds.passphrase.as_str().to_string()),
    ]
}

fn build_hmac_signature(
    secret: &str,
    timestamp: &str,
    method: &str,
    request_path: &str,
    body: Option<&str>,
) -> Result<String, anyhow::Error> {
    debug!("Building HMAC signature with: {}, {}, {}, {:?}",
        timestamp, method, request_path, body);
    // 1. Decode the Secret (Base64 URL Safe)
    // Python: base64.urlsafe_b64decode(secret)
    let decoded_secret = decode_config(secret, URL_SAFE)?;

    // 2. Construct the Message
    // Python: str(timestamp) + str(method) + str(requestPath)
    let mut message = format!("{}{}{}", timestamp, method, request_path);
    
    if body.is_some() {
        message.push_str(body.unwrap());
    }
    debug!("HMAC Message: {}", message);
    let mut mac = HmacSha256::new_from_slice(&decoded_secret)?;
    mac.update(message.as_bytes());
    let result = mac.finalize();
    let signature = encode_config(result.into_bytes(), URL_SAFE);

    Ok(signature)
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