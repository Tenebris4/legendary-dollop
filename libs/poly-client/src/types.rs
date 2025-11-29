use alloy_primitives::Address;
use serde::{Deserialize, Serialize};
use alloy_sol_types::sol;

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ApiCreds {
    pub api_key: String,
    pub secret: String,
    pub passphrase: String,
}

impl ApiCreds {
    pub fn get_api_key(&self) -> String {
        self.api_key.clone()
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RequestArgs {
    pub method: String,
    pub request_path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct BookParams {
    pub token_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub side: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct OrderArgs {
    pub token_id: String,
    pub price: f64,
    pub size: f64,
    pub side: String,
    #[serde(default)]
    #[serde(skip_serializing_if = "is_zero")]
    pub fee_rate_bps: u64,
    #[serde(default)]
    #[serde(skip_serializing_if = "is_zero")]
    pub nonce: u64,
    #[serde(default)]
    #[serde(skip_serializing_if = "is_zero")]
    pub expiration: u64,
    #[serde(default)]
    #[serde(skip_serializing_if = "is_zero_address")]
    pub taker: Address,
}

fn is_zero(num: &u64) -> bool {
    *num == 0
}

fn is_zero_address(addr: &Address) -> bool {
    *addr == Address::ZERO
}


#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MarketOrderArgs {
    pub token_id: String,
    pub amount: f64,
    pub side: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<f64>,
    #[serde(default)]
    #[serde(skip_serializing_if = "is_zero")]
    pub fee_rate_bps: u64,
    #[serde(default)]
    #[serde(skip_serializing_if = "is_zero")]
    pub nonce: u64,
    #[serde(default)]
    #[serde(skip_serializing_if = "is_zero_address")]
    pub taker: Address,
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_type: Option<OrderType>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "UPPERCASE")]
pub enum OrderType {
    #[default]
    Gtc,
    Fok,
    Gtd,
    Fak,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TradeParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maker_address: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<u64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct OpenOrderParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset_id: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DropNotificationParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ids: Option<Vec<String>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct OrderSummary {
    pub price: String,
    pub size: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct OrderBookSummary {
    pub market: String,
    pub asset_id: String,
    pub timestamp: String,
    pub bids: Vec<OrderSummary>,
    pub asks: Vec<OrderSummary>,
    pub min_order_size: String,
    pub neg_risk: bool,
    pub tick_size: String,
    pub hash: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum AssetType {
    #[serde(rename = "COLLATERAL")]
    Collateral,
    #[serde(rename = "CONDITIONAL")]
    Conditional,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct BalanceAllowanceParams {
    pub asset_type: AssetType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_id: Option<String>,
    #[serde(default = "default_signature_type")]
    pub signature_type: i32,
}

fn default_signature_type() -> i32 {
    -1
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct OrderScoringParams {
    pub order_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct OrdersScoringParams {
    pub order_ids: Vec<String>,
}

pub type TickSize = String;

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct CreateOrderOptions {
    pub tick_size: TickSize,
    pub neg_risk: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct PartialCreateOrderOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tick_size: Option<TickSize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub neg_risk: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RoundConfig {
    pub price: f64,
    pub size: f64,
    pub amount: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ContractConfig {
    pub exchange: String,
    pub collateral: String,
    pub conditional_tokens: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PostOrdersArgs {
    pub order: SignedOrder,
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_type: Option<OrderType>,
}

// This is a placeholder for py_order_utils.model.SignedOrder
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SignedOrder {
    #[serde(flatten)]
    pub order: Order,
    pub signature: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct OrderData {
    pub maker: Address,
    pub taker: Address,
    pub token_id: String,
    pub maker_amount: u64,
    pub taker_amount: u64,
    pub side: u8,
    #[serde(default)]
    #[serde(skip_serializing_if = "is_zero")]
    pub fee_rate_bps: u64,
    #[serde(default)]
    #[serde(skip_serializing_if = "is_zero")]
    pub nonce: u64,
    pub signer: Address,
    #[serde(default)]
    #[serde(skip_serializing_if = "is_zero")]
    pub expiration: u64,
    pub signature_type: u8,
}

sol! {
    #[derive(Serialize, Deserialize, Debug)]
    #[serde(rename_all = "camelCase")]
    struct Order {
        uint256 salt;
        address maker;
        address signer;
        address taker;
        uint256 tokenId;
        uint256 makerAmount;
        uint256 takerAmount;
        uint256 expiration;
        uint256 nonce;
        uint256 feeRateBps;
        uint8 side;
        uint8 signatureType;
    }
}

// automatically implement EIP712 hash
sol! {
    #[derive(Serialize, Deserialize, Debug)]
    struct ClobAuth {
        address address;
        string timestamp;
        uint256 nonce;
        string message;
    }
}