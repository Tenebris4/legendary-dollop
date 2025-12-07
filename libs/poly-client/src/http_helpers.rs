use anyhow::Result;
use log::info;
use reqwest::{Client, Response};
use serde::de::DeserializeOwned;
use crate::TradeParams;

pub async fn get<T: DeserializeOwned>(client: &Client, url: &str, headers: Vec<(String, String)>) -> Result<T> {
    let mut request_builder = client.get(url);
    for (key, value) in headers {
        request_builder = request_builder.header(&key, &value);
    }
    let response = request_builder.send().await?;
    handle_response(response).await
}

pub async fn post<T: DeserializeOwned>(
    client: &Client,
    url: &str,
    headers: Vec<(String, String)>,
    body: Option<String>,
) -> Result<T> {
    let mut request_builder = client.post(url);
    for (key, value) in headers {
        request_builder = request_builder.header(&key, &value);
    }
    if let Some(b) = body {
        request_builder = request_builder.body(b);
    }
    
    info!("Sending request {:?}", request_builder);
    let response = request_builder.send().await?;
    
    info!("Got the response {:?}", response);
    handle_response(response).await
}

pub async fn delete<T: DeserializeOwned>(
    client: &Client,
    url: &str,
    headers: Vec<(String, String)>,
) -> Result<T> {
    let mut request_builder = client.delete(url);
    for (key, value) in headers {
        request_builder = request_builder.header(&key, &value);
    }
    let response = request_builder.send().await?;
    handle_response(response).await
}

async fn handle_response<T: DeserializeOwned>(response: Response) -> Result<T> {
    let status = response.status();
    let response_text = response.text().await?;
    info!("Response body: {}", response_text);
    if status.is_success() {
        let json: T = serde_json::from_str(&response_text)
            .map_err(|e| anyhow::anyhow!("Failed to parse JSON: {}. Response: {}", e, response_text))?;
        Ok(json)
    } else {
        Err(anyhow::anyhow!("API Error: {}", response_text))
    }
}

pub fn add_query_trade_params(base_url: String, params: Option<TradeParams>, next_cursor: Option<&str>) -> String {
    let mut url = base_url.to_string();

    if let Some(p) = params {
        url += "?";
        if let Some(trade_type) = p.market {
            build_query_params(&mut url, "market".to_string(), trade_type);
        }
        if let Some(marketplace) = p.asset_id {
            build_query_params(&mut url, "asset_id".to_string(), marketplace);
        }
        if let Some(limit) = p.after {
            build_query_params(&mut url, "after".to_string(), limit.to_string());
        }
        if let Some(limit) = p.before {
            build_query_params(&mut url, "before".to_string(), limit.to_string());
        }
        if let Some(maker) = p.maker_address {
            build_query_params(&mut url, "maker".to_string(), maker.to_string());
        }
        if let Some(id) = p.id {
            build_query_params(&mut url, "id".to_string(), id.to_string());
        }
        if let Some(next_cursor) = next_cursor {
            build_query_params(&mut url, "next_cursor".to_string(), next_cursor.to_string());
        } else {
            build_query_params(&mut url, "next_cursor".to_string(), "MA==".to_string());
        }
    }

    url
}

pub fn build_query_params(url: &mut String, params: String, value: String) -> String{
    let last = url[url.len() - 1..].to_string();
    let url_with_params : String;

    if last == "?" {
        url_with_params = format!("{}{}={}", url, params, value);
    } else {
        url_with_params = format!("{}&{}={}", url, params, value);
    }

    url_with_params
}