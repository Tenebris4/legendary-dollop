use std::fmt::{Display, Formatter};

pub struct LogEntry {
    unrealized_pnl: f64,
    cash: f64,
    position: f64
}

impl Display for LogEntry {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "Unrealized PnL: {}, Cash: {}, Position: {}", self.cash, self.unrealized_pnl, self.position)
    }
}

impl LogEntry {
    pub fn new(unrealized_pnl: f64, cash: f64, position: f64) -> Self {
        Self {
            unrealized_pnl,
            cash,
            position
        }
    }
}
