use domain::traits::clients::ClobClient as ClobClientTrait;
use poly_client::ClobClient;
use domain::errors::TradingError;
use domain::orderbook::LimitOrderBook;

pub struct PolyMarketClient {
    client: ClobClient,
}

impl PolyMarketClient {
    pub fn new(key: Option<String>, host: String, chain_id: Option<u64>) -> Self {
        Self {
            client: ClobClient::new(host, chain_id, key, None, None, None),
        }
    }
}

impl ClobClientTrait for PolyMarketClient {
    fn place_order(
        &self,
        _order: domain::orderbook::Order,
    ) -> Result<(), TradingError> {
        todo!()
    }

    fn cancel_order(&self, _order_id: u64) -> Result<(), TradingError> {
        todo!()
    }

    fn get_live_orderbook(
        &self,
        token_id: &str,
    ) -> Result<LimitOrderBook, TradingError> {
        todo!()
    }
}