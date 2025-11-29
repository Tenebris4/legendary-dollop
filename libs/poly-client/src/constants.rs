use alloy_primitives::Address;

pub const L0: u8 = 0;
pub const L1: u8 = 1;
pub const L2: u8 = 2;

pub const CREDENTIAL_CREATION_WARNING: &str = "🚨🚨🚨
Your credentials CANNOT be recovered after they've been created.
Be sure to store them safely!
🚨🚨🚨";

pub const L1_AUTH_UNAVAILABLE: &str = "A private key is needed to interact with this endpoint!";
pub const L2_AUTH_UNAVAILABLE: &str = "API Credentials are needed to interact with this endpoint!";
pub const BUILDER_AUTH_UNAVAILABLE: &str =
    "Builder API Credentials needed to interact with this endpoint!";

pub const ZERO_ADDRESS: Address = Address::ZERO;

pub const AMOY: u64 = 80002;
pub const POLYGON: u64 = 137;

pub const END_CURSOR: &str = "LTE=";

pub const BUY: &str = "BUY";
pub const SELL: &str = "SELL";
