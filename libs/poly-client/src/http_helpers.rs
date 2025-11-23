use anyhow::Result;
use log::info;
use reqwest::{Client, Response};
use serde::de::DeserializeOwned;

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
