// current positions, fund, last_rebalance_price
pub struct Inventory {
    position: f64, // current position size
    fund: f64,     // current cash available
    last_rebalance_price: Option<f64>,
}

impl Inventory {
    pub fn new(position: f64, fund: f64, last_rebalance_price: Option<f64>) -> Self {
        Self {
            position,
            fund,
            last_rebalance_price,
        }
    }

    pub fn update_position(&mut self, position_loss: f64, position_gain: f64) {
        self.position = self.position - position_loss + position_gain;
    }

    pub fn update_fund(&mut self, fund: f64) {
        self.fund = fund;
    }

    pub fn position(&self) -> f64 {
        self.position
    }

    pub fn fund(&self) -> f64 {
        self.fund
    }

    pub fn last_rebalance_price(&self) -> Option<f64> {
        self.last_rebalance_price
    }

    pub fn update_last_rebalance_price(&mut self, price: Option<f64>) {
        self.last_rebalance_price = price;
    }
}
