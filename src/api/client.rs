use reqwest::blocking::Client;
use serde_json::Value;

use super::signature::generate_signature;

pub struct BybitClient {
    pub api_key: String,
    pub api_secret: String,
    pub base_url: String,
}

impl BybitClient {
    pub fn new(api_key: String, api_secret: String) -> Self {
        Self {
            api_key,
            api_secret,
            base_url: "https://api.bybit.com".to_string(),
        }
    }

    pub fn fetch_page(
        &self,
        start_time: i64,
        end_time: i64,
    ) -> Result<Value, Box<dyn std::error::Error>> {
        let client = Client::new();

        let query = format!(
            "category=linear&limit=50&startTime={}&endTime={}",
            start_time, end_time
        );

        let timestamp = chrono::Utc::now().timestamp_millis().to_string();

        let signature = generate_signature(
            &self.api_secret,
            &timestamp,
            &self.api_key,
            "5000",
            &query,
        );

        let url = format!("{}/v5/execution/list?{}", self.base_url, query);

        let res = client
            .get(url)
            .header("X-BAPI-API-KEY", &self.api_key)
            .header("X-BAPI-SIGN", signature)
            .header("X-BAPI-TIMESTAMP", timestamp)
            .header("X-BAPI-RECV-WINDOW", "5000")
            .send()?
            .json::<Value>()?;

        Ok(res)
    }
}