use log::error;

pub const MIN_SIZE: f64 = 100.0;
pub const MAX_DECIMALS: i32 = 6;
pub const MIN_TICK: f64 = 0.001;

#[derive(Clone, Debug)]
pub struct BandConfig {
    pub min_margin: f64,
    pub avg_margin: f64,
    pub max_margin: f64,
    pub min_amount: f64,
    pub avg_amount: f64,
    pub max_amount: f64,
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
        {
            error!("Invalid band configuration values: min_margin: {}, avg_margin: {}, max_margin: {}, min_amount: {}, avg_amount: {}, max_amount: {}",
                min_margin, avg_margin, max_margin, min_amount, avg_amount, max_amount);
            panic!("Invalid band configuration values");
        }

        if min_margin > avg_margin || avg_margin > max_margin {
            panic!("Margin values must satisfy: min_margin <= avg_margin <= max_margin");
        }

        if min_amount > avg_amount || avg_amount > max_amount {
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

#[derive(Debug)]
pub enum PriceMethod {
    MidPrice,
    MicroPrice,
}

#[derive(Debug)]
pub struct MarketMakerConfig {
    pub band_config: BandConfig,
    pub initial_cash: f64,
    pub initial_position: f64,
    pub target_price_method: PriceMethod,
    pub rebalance_threshold: f64,
    pub max_position: f64,
}
