pub enum EngineError {
    InvalidConfiguration(String),
    ExecutionError(String),
}

#[derive(Debug)]
pub enum ClientError {
    ConnectionError(String),
    OrderPlacementError(String),
}

#[derive(Debug)]
pub enum StrategyError {
    InvalidParameters(String),
    ExecutionFailure(String),
    OrderBookError(String),
}

impl From<ClientError> for EngineError {
    fn from(error: ClientError) -> Self {
        match error {
            ClientError::ConnectionError(msg) => EngineError::ExecutionError(msg),
            ClientError::OrderPlacementError(msg) => EngineError::ExecutionError(msg),
        }
    }
}