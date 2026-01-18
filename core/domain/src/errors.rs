use std::fmt;

#[derive(Debug)]
pub enum EngineError {
    InvalidConfiguration(String),
    ExecutionError(String),
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            EngineError::InvalidConfiguration(msg) => write!(f, "EngineError: InvalidConfiguration({})", msg),
            EngineError::ExecutionError(msg) => write!(f, "EngineError: ExecutionError({})", msg),
        }
    }
}

#[derive(Debug)]
pub enum ClientError {
    ConnectionError(String),
    OrderPlacementError(String),
}

impl fmt::Display for ClientError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ClientError::ConnectionError(msg) => write!(f, "ClientError: ConnectionError({})", msg),
            ClientError::OrderPlacementError(msg) => write!(f, "ClientError: OrderPlacementError({})", msg),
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
            StrategyError::InvalidParameters(msg) => write!(f, "StrategyError: InvalidParameters({})", msg),
            StrategyError::ExecutionFailure(msg) => write!(f, "StrategyError: ExecutionFailure({})", msg),
            StrategyError::OrderBookError(msg) => write!(f, "StrategyError: OrderBookError({})", msg),
        }
    }
}

impl From<ClientError> for EngineError {
    fn from(error: ClientError) -> Self {
        match error {
            ClientError::ConnectionError(msg) => EngineError::ExecutionError(msg),
            ClientError::OrderPlacementError(msg) => EngineError::ExecutionError(msg),
        }
    }
}