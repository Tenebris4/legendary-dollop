use crate::order_builder::OrderBuilder;
use crate::signer::PolySigner;
use crate::types::{ApiCreds, BalanceAllowanceParams, BookParams, DropNotificationParams, MarketOrderArgs, OpenOrderParams, OrderArgs, OrderBookSummary, OrderScoringParams, OrderType, OrdersScoringParams, PartialCreateOrderOptions, PostOrdersArgs, RequestArgs, SignedOrder, TradeParams};
use anyhow::{Result, anyhow};
use log::{debug, info, warn};
use reqwest::Client;
use crate::constants::END_CURSOR;
use crate::headers::create_level_2_headers;
use crate::http_helpers::add_query_trade_params;

enum AuthLevel {
    L0,
    L1,
    L2,
}

pub struct ClobClient {
    host: String,
    chain_id: Option<u64>,
    signer: Option<PolySigner>,
    creds: Option<ApiCreds>,
    builder: Option<OrderBuilder>,
    _mode: AuthLevel,
    http_client: Client,
}

fn signed_order_to_json_value(
    signed_order: SignedOrder,
    owner: String,
    order_type: String,
) -> serde_json::Value {
    let side_str = if signed_order.order.side == 0 {
        "BUY".to_string()
    } else {
        "SELL".to_string()
    };

    serde_json::json!({
        "order": {
            "salt": signed_order.order.salt.to::<u64>(),
            "maker": signed_order.order.maker.to_checksum(None),
            "signer": signed_order.order.signer.to_checksum(None),
            "taker": signed_order.order.taker.to_checksum(None),
            "tokenId": signed_order.order.tokenId.to_string(),
            "makerAmount": signed_order.order.makerAmount.to_string(),
            "takerAmount": signed_order.order.takerAmount.to_string(),
            "expiration": signed_order.order.expiration.to_string(),
            "nonce": signed_order.order.nonce.to_string(),
            "feeRateBps": signed_order.order.feeRateBps.to_string(),
            "side": side_str,
            "signatureType": signed_order.order.signatureType,
            "signature": signed_order.signature,
        },
        "owner": owner,
        "orderType": order_type,
    })
}

impl ClobClient {
    pub fn new(
        host: String,
        chain_id: Option<u64>,
        key: Option<String>,
        creds: Option<ApiCreds>,
        signature_type: Option<u8>,
        funder: Option<String>,
    ) -> Self {
        let signer = match (key, chain_id) {
            (Some(k), Some(c)) => Some(PolySigner::new(&k, c)),
            _ => None,
        };
        let builder = signer.as_ref().map(|s| {
            OrderBuilder::new(
                s.clone(), // Assuming Signer is clonable
                signature_type,
                funder,
            )
        });

        let mode = if signer.is_some() && creds.is_some() {
            AuthLevel::L2
        } else if signer.is_some() {
            AuthLevel::L1
        } else {
            AuthLevel::L0
        };

        Self {
            host: host.trim_end_matches('/').to_string(),
            chain_id,
            signer,
            creds,
            builder,
            _mode: mode,
            http_client: Client::new(),
        }
    }

    pub fn get_address(&self) -> Option<String> {
        self.signer.as_ref().map(|s| s.address().to_checksum(None))
    }

    pub fn get_collateral_address(&self) -> Option<String> {
        self.chain_id.and_then(|id| {
            crate::config::get_contract_config(id, false).map(|config| config.collateral)
        })
    }

    pub fn get_conditional_address(&self) -> Option<String> {
        self.chain_id.and_then(|id| {
            crate::config::get_contract_config(id, false).map(|config| config.conditional_tokens)
        })
    }

    pub fn get_exchange_address(&self, neg_risk: bool) -> Option<String> {
        self.chain_id.and_then(|id| {
            crate::config::get_contract_config(id, neg_risk).map(|config| config.exchange)
        })
    }

    pub async fn get_ok(&self) -> Result<String> {
        let url = format!("{}/", self.host);
        let response = self.http_client.get(&url).send().await?.text().await?;
        Ok(response)
    }

    pub async fn get_server_time(&self) -> Result<u64> {
        let url = format!("{}{}", self.host, crate::endpoints::TIME);
        let response = self.http_client.get(&url).send().await?.text().await?;
        Ok(response.parse::<u64>().unwrap())
    }

    pub async fn get_midpoint(&self, token_id: &str) -> Result<serde_json::Value> {
        let url = format!(
            "{}{}?token_id={}",
            self.host,
            crate::endpoints::MID_POINT,
            token_id
        );
        let response: serde_json::Value = self.http_client.get(&url).send().await?.json().await?;
        Ok(response)
    }

    pub async fn get_midpoints(&self, params: Vec<BookParams>) -> Result<serde_json::Value> {
        let url = format!("{}{}", self.host, crate::endpoints::MID_POINTS);
        let response: serde_json::Value = self
            .http_client
            .post(&url)
            .json(&params)
            .send()
            .await?
            .json()
            .await?;
        Ok(response)
    }

    pub async fn get_price(&self, token_id: &str, side: &str) -> Result<serde_json::Value> {
        let url = format!(
            "{}{}?token_id={}&side={}",
            self.host,
            crate::endpoints::PRICE,
            token_id,
            side
        );
        let response: serde_json::Value = self.http_client.get(&url).send().await?.json().await?;
        Ok(response)
    }

    pub async fn get_prices(&self, params: Vec<BookParams>) -> Result<serde_json::Value> {
        let url = format!("{}{}", self.host, crate::endpoints::GET_PRICES);
        let response: serde_json::Value = self
            .http_client
            .post(&url)
            .json(&params)
            .send()
            .await?
            .json()
            .await?;
        Ok(response)
    }

    pub async fn get_spread(&self, token_id: &str) -> Result<serde_json::Value> {
        let url = format!(
            "{}{}?token_id={}",
            self.host,
            crate::endpoints::GET_SPREAD,
            token_id
        );
        let response: serde_json::Value = self.http_client.get(&url).send().await?.json().await?;
        Ok(response)
    }

    pub async fn get_spreads(&self, params: Vec<BookParams>) -> Result<serde_json::Value> {
        let url = format!("{}{}", self.host, crate::endpoints::GET_SPREADS);
        let response: serde_json::Value = self
            .http_client
            .post(&url)
            .json(&params)
            .send()
            .await?
            .json()
            .await?;
        Ok(response)
    }

    pub async fn get_tick_size(&self, token_id: &str) -> Result<String> {
        let url = format!(
            "{}{}?token_id={}",
            self.host,
            crate::endpoints::GET_TICK_SIZE,
            token_id
        );
        let response: serde_json::Value = self.http_client.get(&url).send().await?.json().await?;
        debug!("Tick size response: {:?}", response);
        // 2025-11-26T14:44:25Z DEBUG poly_client::client] Tick size response: Object {"minimum_tick_size": Number(0.001)}
        let tick_size = response["minimum_tick_size"]
            .as_f64()
            .ok_or_else(|| anyhow!("Failed to parse tick size"))?;
        Ok(tick_size.to_string())
    }

    pub async fn get_neg_risk(&self, token_id: &str) -> Result<bool> {
        let url = format!(
            "{}{}?token_id={}",
            self.host,
            crate::endpoints::GET_NEG_RISK,
            token_id
        );
        let response: serde_json::Value = self.http_client.get(&url).send().await?.json().await?;
        Ok(response["neg_risk"].as_bool().unwrap())
    }

    pub async fn get_fee_rate_bps(&self, token_id: &str) -> Result<u64> {
        let url = format!(
            "{}{}?token_id={}",
            self.host,
            crate::endpoints::GET_FEE_RATE,
            token_id
        );
        let response: serde_json::Value = self.http_client.get(&url).send().await?.json().await?;
        Ok(response["fee_rate_bps"].as_u64().unwrap())
    }

    pub async fn create_order(
        &self,
        mut order_args: OrderArgs,
        options: Option<PartialCreateOrderOptions>,
    ) -> Result<SignedOrder> {
        info!("Creating order with args: {:?}", order_args);
        let builder = self
            .builder
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("OrderBuilder not initialized"))?;

        // Resolve tick size
        let tick_size_resolved = if let Some(opts) = &options {
            if let Some(ts) = &opts.tick_size {
                ts.clone()
            } else {
                self.get_tick_size(&order_args.token_id).await?
            }
        } else {
            self.get_tick_size(&order_args.token_id).await?
        };

        // Validate price
        let tick_size_f64: f64 = tick_size_resolved
            .parse()
            .map_err(|_| anyhow::anyhow!("Invalid tick size format"))?;
        if order_args.price < tick_size_f64 || order_args.price > (1.0 - tick_size_f64) {
            return Err(anyhow::anyhow!(
                "Invalid price ({}), must be between {} and {}",
                order_args.price,
                tick_size_f64,
                1.0 - tick_size_f64
            ));
        }

        // Resolve neg_risk
        let neg_risk = if let Some(opts) = &options {
            opts.neg_risk.unwrap_or_else(|| false)
        } else {
            self.get_neg_risk(&order_args.token_id).await?
        };

        // Resolve fee rate
        let fee_rate_bps = self.get_fee_rate_bps(&order_args.token_id).await?;
        if order_args.fee_rate_bps > 0 && order_args.fee_rate_bps != fee_rate_bps {
            return Err(anyhow::anyhow!(
                "Invalid user provided fee rate: ({}), fee rate for the market must be {}",
                order_args.fee_rate_bps,
                fee_rate_bps
            ));
        }
        order_args.fee_rate_bps = fee_rate_bps;

        let create_opts = crate::types::CreateOrderOptions {
            tick_size: tick_size_resolved,
            neg_risk,
        };

        builder.create_order(order_args, create_opts).await
    }

    pub async fn create_market_order(
        &self,
        mut order_args: MarketOrderArgs,
        options: Option<PartialCreateOrderOptions>,
    ) -> Result<SignedOrder> {
        info!("Creating market order with args: {:?}", order_args);
        let builder = self
            .builder
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("OrderBuilder not initialized"))?;

        // Resolve tick size
        let tick_size_resolved = if let Some(opts) = &options {
            if let Some(ts) = &opts.tick_size {
                ts.clone()
            } else {
                self.get_tick_size(&order_args.token_id).await?
            }
        } else {
            self.get_tick_size(&order_args.token_id).await?
        };

        // Auto-calculate price if not provided or invalid
        if order_args.price.is_none() || order_args.price.unwrap_or(0.0) <= 0.0 {
            let calculated_price = self
                .calculate_market_price(&order_args.token_id, &order_args.side, order_args.amount)
                .await?;
            order_args.price = Some(calculated_price);
        }

        let price = order_args.price.unwrap();

        // Validate price
        let tick_size_f64: f64 = tick_size_resolved
            .parse()
            .map_err(|_| anyhow::anyhow!("Invalid tick size format"))?;
        if price < tick_size_f64 || price > (1.0 - tick_size_f64) {
            return Err(anyhow::anyhow!(
                "Invalid price ({}), must be between {} and {}",
                price,
                tick_size_f64,
                1.0 - tick_size_f64
            ));
        }

        // Resolve neg_risk
        let neg_risk = if let Some(opts) = &options {
            opts.neg_risk.unwrap_or_else(|| false)
        } else {
            self.get_neg_risk(&order_args.token_id).await?
        };

        // Resolve fee rate
        let fee_rate_bps = self.get_fee_rate_bps(&order_args.token_id).await?;
        if order_args.fee_rate_bps > 0 && order_args.fee_rate_bps != fee_rate_bps {
            return Err(anyhow::anyhow!(
                "Invalid user provided fee rate: ({}), fee rate for the market must be {}",
                order_args.fee_rate_bps,
                fee_rate_bps
            ));
        }
        order_args.fee_rate_bps = fee_rate_bps;

        let create_opts = crate::types::CreateOrderOptions {
            tick_size: tick_size_resolved,
            neg_risk,
        };

        builder.create_market_order(order_args, create_opts).await
    }

    pub async fn post_orders(
        &self,
        args: Vec<PostOrdersArgs>,
        order_type: OrderType,
    ) -> Result<serde_json::Value> {
        let signer = self
            .signer
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!(crate::constants::L2_AUTH_UNAVAILABLE))?;
        let creds = self
            .get_api_creds()
            .ok_or_else(|| anyhow::anyhow!(crate::constants::L2_AUTH_UNAVAILABLE))?;

        let orders_json: Vec<serde_json::Value> = args
            .into_iter()
            .map(|arg| {
                let mut order_val = signed_order_to_json_value(
                    arg.order,
                    creds.get_api_key(),
                    serde_plain::to_string(&order_type).unwrap(),
                );
                if let Some(order_type) = arg.order_type {
                    order_val["orderType"] = serde_json::to_value(order_type).unwrap();
                }
                order_val
            })
            .collect();

        let body = serde_json::to_string(&orders_json)?;
        let request_args = crate::types::RequestArgs {
            method: "POST".to_string(),
            request_path: crate::endpoints::POST_ORDERS.to_string(),
            body: Some(body.clone()),
        };
        let headers = crate::headers::create_level_2_headers(signer, creds, &request_args);
        let url = format!("{}{}", self.host, crate::endpoints::POST_ORDERS);
        crate::http_helpers::post(&self.http_client, &url, headers, Some(body)).await
    }

    pub async fn post_order(
        &self,
        order: SignedOrder,
        order_type: OrderType,
    ) -> Result<serde_json::Value> {
        let signer = self
            .signer
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!(crate::constants::L2_AUTH_UNAVAILABLE))?;

        let creds = self
            .creds
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!(crate::constants::L2_AUTH_UNAVAILABLE))?;

        let order_json = signed_order_to_json_value(
            order,
            creds.get_api_key(),
            serde_plain::to_string(&order_type).unwrap(),
        );
        let body = serde_json::to_string(&order_json)?;

        info!("Posting order with body: {}", body);
        let request_args = crate::types::RequestArgs {
            method: "POST".to_string(),
            request_path: crate::endpoints::POST_ORDER.to_string(),
            body: Some(body.clone()),
        };
        let headers = crate::headers::create_level_2_headers(signer, creds, &request_args);
        debug!("Headers for posting order: {:?}", headers);
        let url = format!("{}{}", self.host, crate::endpoints::POST_ORDER);
        crate::http_helpers::post(&self.http_client, &url, headers, Some(body)).await
    }

    pub async fn create_and_post_order(
        &self,
        order_args: OrderArgs,
        options: Option<PartialCreateOrderOptions>,
    ) -> Result<serde_json::Value> {
        let order = self.create_order(order_args, options).await?;
        info!("Created order: {}", serde_json::to_string(&order).unwrap());

        self.post_order(order, OrderType::Gtc).await
    }

    pub async fn cancel(&self, order_id: &str) -> Result<serde_json::Value> {
        let signer = self
            .signer
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!(crate::constants::L2_AUTH_UNAVAILABLE))?;
        let creds = self
            .creds
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!(crate::constants::L2_AUTH_UNAVAILABLE))?;
        let body = serde_json::json!({ "orderID": order_id });
        let request_args = crate::types::RequestArgs {
            method: "DELETE".to_string(),
            request_path: crate::endpoints::CANCEL.to_string(),
            body: Some(body.to_string()),
        };
        let headers = crate::headers::create_level_2_headers(signer, creds, &request_args);
        let url = format!("{}{}", self.host, crate::endpoints::CANCEL);
        crate::http_helpers::delete(&self.http_client, &url, headers).await
    }

    pub async fn cancel_orders(&self, order_ids: Vec<String>) -> Result<serde_json::Value> {
        let signer = self
            .signer
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!(crate::constants::L2_AUTH_UNAVAILABLE))?;
        let creds = self
            .creds
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!(crate::constants::L2_AUTH_UNAVAILABLE))?;
        let body = serde_json::to_string(&order_ids)?;
        let request_args = crate::types::RequestArgs {
            method: "DELETE".to_string(),
            request_path: crate::endpoints::CANCEL_ORDERS.to_string(),
            body: Some(body.clone()),
        };
        let headers = crate::headers::create_level_2_headers(signer, creds, &request_args);
        let url = format!("{}{}", self.host, crate::endpoints::CANCEL_ORDERS);
        let client = &self.http_client;
        let mut req = client.request(reqwest::Method::DELETE, &url);
        for (key, value) in headers {
            req = req.header(&key, &value);
        }
        req = req.body(body);
        let res: serde_json::Value = req.send().await?.json().await?;
        Ok(res)
    }

    pub async fn cancel_all(&self) -> Result<serde_json::Value> {
        let signer = self
            .signer
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!(crate::constants::L2_AUTH_UNAVAILABLE))?;
        let creds = self
            .creds
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!(crate::constants::L2_AUTH_UNAVAILABLE))?;
        let request_args = crate::types::RequestArgs {
            method: "DELETE".to_string(),
            request_path: crate::endpoints::CANCEL_ALL.to_string(),
            body: None,
        };
        let headers = crate::headers::create_level_2_headers(signer, creds, &request_args);
        let url = format!("{}{}", self.host, crate::endpoints::CANCEL_ALL);
        crate::http_helpers::delete(&self.http_client, &url, headers).await
    }

    pub async fn cancel_market_orders(
        &self,
        market: &str,
        asset_id: &str,
    ) -> Result<serde_json::Value> {
        let signer = self
            .signer
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!(crate::constants::L2_AUTH_UNAVAILABLE))?;
        let creds = self
            .creds
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!(crate::constants::L2_AUTH_UNAVAILABLE))?;
        let body = serde_json::json!({ "market": market, "asset_id": asset_id });
        let request_args = crate::types::RequestArgs {
            method: "DELETE".to_string(),
            request_path: crate::endpoints::CANCEL_MARKET_ORDERS.to_string(),
            body: Some(body.to_string()),
        };
        let headers = crate::headers::create_level_2_headers(signer, creds, &request_args);
        let url = format!("{}{}", self.host, crate::endpoints::CANCEL_MARKET_ORDERS);
        let client = &self.http_client;
        let mut req = client.request(reqwest::Method::DELETE, &url);
        for (key, value) in headers {
            req = req.header(&key, &value);
        }
        req = req.body(body.to_string());
        let res: serde_json::Value = req.send().await?.json().await?;
        Ok(res)
    }

    pub async fn get_orders(
        &self,
        params: OpenOrderParams,
        next_cursor: Option<String>,
    ) -> Result<serde_json::Value> {
        let signer = self
            .signer
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!(crate::constants::L2_AUTH_UNAVAILABLE))?;
        let creds = self
            .creds
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!(crate::constants::L2_AUTH_UNAVAILABLE))?;
        let mut query = serde_json::to_string(&params)?;
        if let Some(cursor) = next_cursor {
            query.push_str(&format!("&next_cursor={}", cursor));
        }
        let request_args = crate::types::RequestArgs {
            method: "GET".to_string(),
            request_path: format!("{}?{}", crate::endpoints::ORDERS, query),
            body: None,
        };
        let headers = crate::headers::create_level_2_headers(signer, creds, &request_args);
        let url = format!("{}{}", self.host, request_args.request_path);
        crate::http_helpers::get(&self.http_client, &url, headers).await
    }

    pub async fn get_order_book(&self, token_id: &str) -> Result<serde_json::Value> {
        let url = format!(
            "{}{}?token_id={}",
            self.host,
            crate::endpoints::GET_ORDER_BOOK,
            token_id
        );
        let response: serde_json::Value = self.http_client.get(&url).send().await?.json().await?;
        Ok(response)
    }

    pub async fn get_order_books(&self, params: Vec<BookParams>) -> Result<Vec<OrderBookSummary>> {
        let url = format!("{}{}", self.host, crate::endpoints::GET_ORDER_BOOKS);
        let response: Vec<OrderBookSummary> = self
            .http_client
            .post(&url)
            .json(&params)
            .send()
            .await?
            .json()
            .await?;
        Ok(response)
    }

    pub fn get_order_book_hash(&self, orderbook: &OrderBookSummary) -> String {
        // This is a placeholder. The actual implementation would involve hashing the orderbook.
        orderbook.hash.clone()
    }

    pub async fn get_order(&self, order_id: &str) -> Result<serde_json::Value> {
        let signer = self
            .signer
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!(crate::constants::L2_AUTH_UNAVAILABLE))?;
        let creds = self
            .creds
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!(crate::constants::L2_AUTH_UNAVAILABLE))?;
        let request_args = crate::types::RequestArgs {
            method: "GET".to_string(),
            request_path: format!("{}?id={}", crate::endpoints::GET_ORDER, order_id),
            body: None,
        };
        let headers = crate::headers::create_level_2_headers(signer, creds, &request_args);
        let url = format!("{}{}", self.host, request_args.request_path);
        crate::http_helpers::get(&self.http_client, &url, headers).await
    }

    pub async fn get_trades(
        &self,
        params: TradeParams,
        next_cursor: Option<String>,
    ) -> Result<Vec<serde_json::Value>> {
        let creds = self
            .creds
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!(crate::constants::L2_AUTH_UNAVAILABLE))?;

        let signer = self
            .signer
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!(crate::constants::L2_AUTH_UNAVAILABLE))?;

        let request_args = RequestArgs {
            method: "GET".to_string(),
            request_path: crate::endpoints::TRADES.to_string(),
            body: None,
        };

        let headers = create_level_2_headers(signer, creds, &request_args);

        let mut next_cursor =  next_cursor.unwrap_or("MA==".to_string());

        let mut url: String;
        
        let mut results = vec![];
        while next_cursor != END_CURSOR {
            url = add_query_trade_params(
                format!("{}{}", self.host, crate::endpoints::TRADES),
                Some(params.clone()),
                Some(&next_cursor),
            );
            let response = self
                .http_client
                .get(&url)
                .headers(reqwest::header::HeaderMap::from_iter(
                    headers
                        .iter()
                        .map(|(k, v)| (k.parse().unwrap(), v.parse().unwrap())),
                ))
                .send()
                .await?
                .json::<serde_json::Value>()
                .await?;
            
            next_cursor = response["next_cursor"]
                .as_str()
                .unwrap_or(END_CURSOR)
                .to_string();
            
            results.push(response);
        }
        
        Ok(results)
    }

    pub async fn get_last_trade_price(&self, token_id: &str) -> Result<serde_json::Value> {
        let url = format!(
            "{}{}?token_id={}",
            self.host,
            crate::endpoints::GET_LAST_TRADE_PRICE,
            token_id
        );
        let response: serde_json::Value = self.http_client.get(&url).send().await?.json().await?;
        Ok(response)
    }

    pub async fn get_last_trades_prices(
        &self,
        params: Vec<BookParams>,
    ) -> Result<serde_json::Value> {
        let url = format!("{}{}", self.host, crate::endpoints::GET_LAST_TRADES_PRICES);
        let response: serde_json::Value = self
            .http_client
            .post(&url)
            .json(&params)
            .send()
            .await?
            .json()
            .await?;
        Ok(response)
    }

    pub async fn get_notifications(&self) -> Result<serde_json::Value> {
        let signer = self
            .signer
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!(crate::constants::L2_AUTH_UNAVAILABLE))?;
        let creds = self
            .creds
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!(crate::constants::L2_AUTH_UNAVAILABLE))?;
        let request_args = crate::types::RequestArgs {
            method: "GET".to_string(),
            request_path: crate::endpoints::GET_NOTIFICATIONS.to_string(),
            body: None,
        };
        let headers = crate::headers::create_level_2_headers(signer, creds, &request_args);
        let url = format!("{}{}", self.host, request_args.request_path);
        crate::http_helpers::get(&self.http_client, &url, headers).await
    }

    pub async fn drop_notifications(
        &self,
        params: DropNotificationParams,
    ) -> Result<serde_json::Value> {
        let signer = self
            .signer
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!(crate::constants::L2_AUTH_UNAVAILABLE))?;
        let creds = self
            .creds
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!(crate::constants::L2_AUTH_UNAVAILABLE))?;
        let body = serde_json::to_string(&params)?;
        let request_args = crate::types::RequestArgs {
            method: "POST".to_string(),
            request_path: crate::endpoints::DROP_NOTIFICATIONS.to_string(),
            body: Some(body.clone()),
        };
        let headers = crate::headers::create_level_2_headers(signer, creds, &request_args);
        let url = format!("{}{}", self.host, crate::endpoints::DROP_NOTIFICATIONS);
        crate::http_helpers::post(&self.http_client, &url, headers, Some(body)).await
    }

    pub async fn get_balance_allowance(
        &self,
        params: BalanceAllowanceParams,
    ) -> Result<serde_json::Value> {
        let signer = self
            .signer
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!(crate::constants::L2_AUTH_UNAVAILABLE))?;
        let creds = self
            .creds
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!(crate::constants::L2_AUTH_UNAVAILABLE))?;
        let query = serde_json::to_string(&params)?;
        let request_args = crate::types::RequestArgs {
            method: "GET".to_string(),
            request_path: format!("{}?{}", crate::endpoints::GET_BALANCE_ALLOWANCE, query),
            body: None,
        };
        let headers = crate::headers::create_level_2_headers(signer, creds, &request_args);
        let url = format!("{}{}", self.host, request_args.request_path);
        crate::http_helpers::get(&self.http_client, &url, headers).await
    }

    pub async fn update_balance_allowance(
        &self,
        params: BalanceAllowanceParams,
    ) -> Result<serde_json::Value> {
        let signer = self
            .signer
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!(crate::constants::L2_AUTH_UNAVAILABLE))?;
        let creds = self
            .creds
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!(crate::constants::L2_AUTH_UNAVAILABLE))?;
        let body = serde_json::to_string(&params)?;
        let request_args = crate::types::RequestArgs {
            method: "POST".to_string(),
            request_path: crate::endpoints::UPDATE_BALANCE_ALLOWANCE.to_string(),
            body: Some(body.clone()),
        };
        let headers = crate::headers::create_level_2_headers(signer, creds, &request_args);
        let url = format!(
            "{}{}",
            self.host,
            crate::endpoints::UPDATE_BALANCE_ALLOWANCE
        );
        crate::http_helpers::post(&self.http_client, &url, headers, Some(body)).await
    }

    pub async fn is_order_scoring(&self, params: OrderScoringParams) -> Result<serde_json::Value> {
        let url = format!("{}{}", self.host, crate::endpoints::IS_ORDER_SCORING);
        let response: serde_json::Value = self
            .http_client
            .post(&url)
            .json(&params)
            .send()
            .await?
            .json()
            .await?;
        Ok(response)
    }

    pub async fn are_orders_scoring(
        &self,
        params: OrdersScoringParams,
    ) -> Result<serde_json::Value> {
        let url = format!("{}{}", self.host, crate::endpoints::ARE_ORDERS_SCORING);
        let response: serde_json::Value = self
            .http_client
            .post(&url)
            .json(&params)
            .send()
            .await?
            .json()
            .await?;
        Ok(response)
    }

    pub async fn get_sampling_markets(
        &self,
        next_cursor: Option<String>,
    ) -> Result<serde_json::Value> {
        let mut url = format!("{}{}", self.host, crate::endpoints::GET_SAMPLING_MARKETS);
        if let Some(cursor) = next_cursor {
            url.push_str(&format!("?next_cursor={}", cursor));
        }
        let response: serde_json::Value = self.http_client.get(&url).send().await?.json().await?;
        Ok(response)
    }

    pub async fn get_sampling_simplified_markets(
        &self,
        next_cursor: Option<String>,
    ) -> Result<serde_json::Value> {
        let mut url = format!(
            "{}{}",
            self.host,
            crate::endpoints::GET_SAMPLING_SIMPLIFIED_MARKETS
        );
        if let Some(cursor) = next_cursor {
            url.push_str(&format!("?next_cursor={}", cursor));
        }
        let response: serde_json::Value = self.http_client.get(&url).send().await?.json().await?;
        Ok(response)
    }

    pub async fn get_markets(&self, next_cursor: Option<String>) -> Result<serde_json::Value> {
        let mut url = format!("{}{}", self.host, crate::endpoints::GET_MARKETS);
        if let Some(cursor) = next_cursor {
            url.push_str(&format!("?next_cursor={}", cursor));
        }
        let response: serde_json::Value = self.http_client.get(&url).send().await?.json().await?;
        Ok(response)
    }

    pub async fn get_simplified_markets(
        &self,
        next_cursor: Option<String>,
    ) -> Result<serde_json::Value> {
        let mut url = format!("{}{}", self.host, crate::endpoints::GET_SIMPLIFIED_MARKETS);
        if let Some(cursor) = next_cursor {
            url.push_str(&format!("?next_cursor={}", cursor));
        }
        let response: serde_json::Value = self.http_client.get(&url).send().await?.json().await?;
        Ok(response)
    }

    pub async fn get_market(&self, condition_id: &str) -> Result<serde_json::Value> {
        let url = format!(
            "{}{}?id={}",
            self.host,
            crate::endpoints::GET_MARKET,
            condition_id
        );
        let response: serde_json::Value = self.http_client.get(&url).send().await?.json().await?;
        Ok(response)
    }

    pub async fn get_market_trades_events(&self, condition_id: &str) -> Result<serde_json::Value> {
        let url = format!(
            "{}{}?id={}",
            self.host,
            crate::endpoints::GET_MARKET_TRADES_EVENTS,
            condition_id
        );
        let response: serde_json::Value = self.http_client.get(&url).send().await?.json().await?;
        Ok(response)
    }

    pub async fn get_builder_trades(
        &self,
        params: TradeParams,
        next_cursor: Option<String>,
    ) -> Result<serde_json::Value> {
        let mut query = serde_json::to_string(&params)?;
        if let Some(cursor) = next_cursor {
            query.push_str(&format!("&next_cursor={}", cursor));
        }
        let url = format!(
            "{}{}?{}",
            self.host,
            crate::endpoints::GET_BUILDER_TRADES,
            query
        );
        let response: serde_json::Value = self.http_client.get(&url).send().await?.json().await?;
        Ok(response)
    }

    pub async fn calculate_market_price(
        &self,
        token_id: &str,
        side: &str,
        amount: f64,
    ) -> Result<f64> {
        let url = format!(
            "{}{}?token_id={}&side={}&amount={}",
            self.host,
            crate::endpoints::CALCULATE_MARKET_PRICE,
            token_id,
            side,
            amount
        );
        let response: serde_json::Value = self.http_client.get(&url).send().await?.json().await?;
        Ok(response["price"].as_f64().unwrap())
    }

    pub async fn create_api_key(&mut self, nonce: u64) -> Result<ApiCreds> {
        let signer = self
            .signer
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!(crate::constants::L1_AUTH_UNAVAILABLE))?;
        let endpoint = format!("{}{}", self.host, crate::endpoints::CREATE_API_KEY);
        let headers = crate::headers::create_level_1_headers(signer, Some(nonce)).await;
        let creds: ApiCreds =
            crate::http_helpers::post(&self.http_client, &endpoint, headers, None).await?;

        info!("Got creds: {:?}", self.creds);
        Ok(creds)
    }

    pub async fn derive_api_key(&mut self, nonce: u64) -> Result<ApiCreds> {
        let signer = self
            .signer
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!(crate::constants::L1_AUTH_UNAVAILABLE))?;
        let endpoint = format!("{}{}", self.host, crate::endpoints::DERIVE_API_KEY);
        let headers = crate::headers::create_level_1_headers(signer, Some(nonce)).await;
        let creds: ApiCreds =
            crate::http_helpers::get(&self.http_client, &endpoint, headers).await?;

        info!("Got creds: {:?}", self.creds);

        Ok(creds)
    }
    pub async fn create_or_derive_api_key(&mut self, _nonce: u64) -> Result<ApiCreds> {
        match self.create_api_key(_nonce).await {
            Ok(keys) => {
                info!("Successfully created api key: {:?}", keys);
                return Ok(keys);
            }
            Err(_e) => {
                warn!("Could not create api key, already creating, trying to derive");
            }
        }

        let keys = self.derive_api_key(_nonce).await?;

        info!("Succesfully derived keys: {:?}", keys);

        Ok(keys)
    }

    pub fn get_api_creds(&self) -> Option<&ApiCreds> {
        self.creds.as_ref()
    }

    pub fn set_api_creds(&mut self, creds: Option<ApiCreds>) {
        self.creds = creds;
    }
}
