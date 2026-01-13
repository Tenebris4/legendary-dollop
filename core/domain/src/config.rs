
pub const MIN_SIZE: f64 = 0.0001;
pub const MAX_DECIMALS: i32 = 6;
pub const MIN_TICK: f64 = 0.001;

pub struct BandConfig {
    min_margin: f64,
    avg_margin: f64,
    max_margin: f64,
    min_amount: f64,
    avg_amount: f64,
    max_amount: f64,
}

impl BandConfig {
    pub fn new(
        min_margin: f64,
        avg_margin: f64,
        max_margin: f64,
        min_amount: f64,
        avg_amount: f64,
        max_amount: f64,
    ) -> Self {
        if min_margin <= 0.0
            || avg_margin <= 0.0
            || max_margin <= 0.0
            || min_amount < MIN_SIZE
            || avg_amount < MIN_SIZE
            || max_amount < MIN_SIZE
        {
            panic!("Invalid band configuration values");
        }

        if min_margin > avg_margin || (avg_margin > max_margin) == false {
            panic!("Margin values must satisfy: min_margin <= avg_margin <= max_margin");
        }

        if min_amount > avg_amount || (avg_amount > max_amount) == false {
            panic!("Amount values must satisfy: min_amount <= avg_amount <= max_amount");
        }

        if min_margin > max_margin {
            panic!("min_margin cannot be greater than max_margin");
        }

        Self {
            min_margin,
            avg_margin,
            max_margin,
            min_amount,
            avg_amount,
            max_amount,
        }
    }
}

pub struct MarketMakerConfig {
    band_config: BandConfig,
    initial_cash: f64,
    initial_position: f64,
    target_price_method: String,
    rebalance_threshold: f64,
    max_position: f64,
}