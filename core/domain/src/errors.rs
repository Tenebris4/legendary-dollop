use std::fmt;

#[derive(Debug)]
pub enum EngineError {
    InvalidConfiguration(String),
    ExecutionError(String),
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            EngineError::InvalidConfiguration(msg) => {
                write!(f, "EngineError: InvalidConfiguration({})", msg)
            }
            EngineError::ExecutionError(msg) => write!(f, "EngineError: ExecutionError({})", msg),
        }
    }
}

#[derive(Debug)]
pub enum TradingError {
    OrderPlacementError(String),
    OrderRejectedError(String),
    OrderNotFoundError(String),
    OrderCancelledError(String),
    InvalidOrderError(String),
    MarketplaceUnavailableError(String),
}

impl fmt::Display for TradingError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TradingError::OrderPlacementError(msg) => write!(f, "OrderPlacementError({})", msg),
            TradingError::OrderRejectedError(msg) => {
                write!(f, "OrderRejectedError({})", msg)
            }
            TradingError::OrderNotFoundError(msg) => {
                write!(f, "OrderNotFoundError({})", msg)
            }
            TradingError::OrderCancelledError(msg) => {
                write!(f, "OrderCancelledError({})", msg)
            }
            TradingError::InvalidOrderError(msg) => {
                write!(f, "InvalidOrderError({})", msg)
            }
            TradingError::MarketplaceUnavailableError(msg) => {
                write!(f, "MarketplaceUnavailableError({})", msg)
            }
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
pub enum StrategyError {
    InvalidParameters(String),
    ExecutionFailure(String),
    OrderBookError(String),
}

impl fmt::Display for StrategyError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            StrategyError::InvalidParameters(msg) => {
                write!(f, "StrategyError: InvalidParameters({})", msg)
            }
            StrategyError::ExecutionFailure(msg) => {
                write!(f, "StrategyError: ExecutionFailure({})", msg)
            }
            StrategyError::OrderBookError(msg) => {
                write!(f, "StrategyError: OrderBookError({})", msg)
            }
        }
    }
}

impl From<TradingError> for EngineError {
    fn from(error: TradingError) -> Self {
        match error {
            TradingError::OrderPlacementError(msg) => EngineError::ExecutionError(msg),
            TradingError::OrderRejectedError(msg) => EngineError::ExecutionError(msg),
            TradingError::OrderNotFoundError(msg) => EngineError::ExecutionError(msg),
            TradingError::OrderCancelledError(msg) => EngineError::ExecutionError(msg),
            TradingError::InvalidOrderError(msg) => EngineError::InvalidConfiguration(msg),
            TradingError::MarketplaceUnavailableError(msg) => EngineError::ExecutionError(msg),
        }
    }
}
