use anyhow::Result;
use reqwest::{header, Client};

pub fn build_client(api_key: &str) -> Result<Client> {
    let mut headers = header::HeaderMap::new();
    headers.insert("X-Api-Key", header::HeaderValue::from_str(api_key)?);

    Ok(Client::builder().default_headers(headers).build()?)
}

pub fn build_url(url: &str, port: Option<u64>) -> String {
    let base = url.trim().to_owned();
    match port {
        Some(p) => format!("{}:{}", base, p),
        None => base,
    }
}
