use rust_decimal::Decimal;
use rust_decimal_macros::dec;

/// Minimum order size in contracts
pub const MIN_SIZE: Decimal = dec!(100.0);

/// Maximum decimal places for rounding
pub const MAX_DECIMALS: u8 = 6;

/// Minimum price increment (tick size)
pub const MIN_TICK: Decimal = dec!(0.001);
