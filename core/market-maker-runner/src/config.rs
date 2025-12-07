use market_maker_core::marketcore::domain::{
    band_config::BandConfig,
    config::TargetPriceMethod,
};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunnerConfig {
    pub strategy: StrategyConfig,
    pub band: BandConfigToml,
    pub risk: RiskConfig,
    pub execution: ExecutionConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyConfig {
    pub initial_cash: f64,
    pub target_price_method: String, // "mid" or "microprice"
    pub rebalance_threshold: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BandConfigToml {
    pub min_margin: f64,
    pub avg_margin: f64,
    pub max_margin: f64,
    pub min_amount: f64,
    pub avg_amount: f64,
    pub max_amount: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskConfig {
    pub max_position: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionConfig {
    pub tick_interval_ms: u64,
    pub max_ticks: Option<usize>,
}

impl RunnerConfig {
    pub fn from_file(path: &str) -> anyhow::Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config: RunnerConfig = toml::from_str(&content)?;
        Ok(config)
    }
    
    pub fn to_band_config(&self) -> anyhow::Result<BandConfig> {
        BandConfig::new(
            Decimal::from_f64_retain(self.band.min_margin).unwrap(),
            Decimal::from_f64_retain(self.band.avg_margin).unwrap(),
            Decimal::from_f64_retain(self.band.max_margin).unwrap(),
            Decimal::from_f64_retain(self.band.min_amount).unwrap(),
            Decimal::from_f64_retain(self.band.avg_amount).unwrap(),
            Decimal::from_f64_retain(self.band.max_amount).unwrap(),
        )
        .map_err(|e| anyhow::anyhow!(e))
    }
    
    pub fn to_target_price_method(&self) -> TargetPriceMethod {
        match self.strategy.target_price_method.to_lowercase().as_str() {
            "microprice" => TargetPriceMethod::Microprice,
            _ => TargetPriceMethod::Mid,
        }
    }
}

impl Default for RunnerConfig {
    fn default() -> Self {
        Self {
            strategy: StrategyConfig {
                initial_cash: 1000.0,
                target_price_method: "mid".to_string(),
                rebalance_threshold: 0.01,
            },
            band: BandConfigToml {
                min_margin: 0.001,
                avg_margin: 0.002,
                max_margin: 0.004,
                min_amount: 200.0,
                avg_amount: 500.0,
                max_amount: 1000.0,
            },
            risk: RiskConfig {
                max_position: 1000.0,
            },
            execution: ExecutionConfig {
                tick_interval_ms: 1000,
                max_ticks: Some(100),
            },
        }
    }
}
