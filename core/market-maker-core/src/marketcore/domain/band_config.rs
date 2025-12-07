use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BandConfig {
    /// Upper bound - closest to target price
    pub min_margin: Decimal,
    /// Average margin for order placement
    pub avg_margin: Decimal,
    /// Lower bound - farthest from target price
    pub max_margin: Decimal,
    
    /// Minimum total volume in band
    pub min_amount: Decimal,
    /// Target volume to maintain
    pub avg_amount: Decimal,
    /// Maximum total volume in band
    pub max_amount: Decimal,
}

impl BandConfig {
    pub fn new(
        min_margin: Decimal,
        avg_margin: Decimal,
        max_margin: Decimal,
        min_amount: Decimal,
        avg_amount: Decimal,
        max_amount: Decimal,
    ) -> Result<Self, String> {
        let config = Self {
            min_margin,
            avg_margin,
            max_margin,
            min_amount,
            avg_amount,
            max_amount,
        };
        
        config.validate()?;
        Ok(config)
    }
    
    fn validate(&self) -> Result<(), String> {
        use rust_decimal::prelude::Zero;
        
        // Validate margins
        if self.min_margin <= Decimal::ZERO || self.avg_margin <= Decimal::ZERO || self.max_margin <= Decimal::ZERO {
            return Err("All margins must be positive".to_string());
        }
        
        if !(self.min_margin < self.avg_margin && self.avg_margin < self.max_margin) {
            return Err("Margins must satisfy: min_margin < avg_margin < max_margin".to_string());
        }
        
        // Validate amounts
        if self.min_amount <= Decimal::ZERO || self.avg_amount <= Decimal::ZERO || self.max_amount <= Decimal::ZERO {
            return Err("All amounts must be positive".to_string());
        }
        
        if !(self.min_amount < self.avg_amount && self.avg_amount < self.max_amount) {
            return Err("Amounts must satisfy: min_amount < avg_amount < max_amount".to_string());
        }
        
        Ok(())
    }
}
