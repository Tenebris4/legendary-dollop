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
}