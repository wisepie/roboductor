extern crate google_sheets4 as sheets;
use anyhow::{anyhow, Result};
use hyper_rustls::{HttpsConnector, HttpsConnectorBuilder};
use hyper_util::{client::legacy::Client, rt::TokioExecutor};
use sheets::yup_oauth2::{read_service_account_key, ServiceAccountAuthenticator};
use sheets::{hyper_rustls, hyper_util, Sheets};

use crate::extract_title;

const MOVIESHEET_URL: &str =
    "https://docs.google.com/spreadsheets/d/1WZmBfmoHCZgMUgCALcReaWDfOb3u5XHy6GC2c7T5fmQ/edit";

pub struct SheetsClient {
    pub hub: Sheets<HttpsConnector<hyper_util::client::legacy::connect::HttpConnector>>,
    pub spreadsheet_id: String,
    pub sheet_names: Vec<String>,
}
impl SheetsClient {
    pub async fn new_movie_client(creds_path: &str) -> Result<Self> {
        let client = SheetsClient::new(creds_path, MOVIESHEET_URL).await?;
        Ok(client)
    }

    async fn new(creds_path: &str, sheet_url: &str) -> Result<Self> {
        let sa_key = read_service_account_key(creds_path).await?;

        let auth = ServiceAccountAuthenticator::builder(sa_key).build().await?;
        let client = Client::builder(TokioExecutor::new()).build(
            HttpsConnectorBuilder::new()
                .with_native_roots()?
                .https_or_http()
                .enable_http2()
                .build(),
        );
        let hub = Sheets::new(client, auth);

        let spreadsheet_id = sheet_url
            .split("/d/")
            .nth(1)
            .and_then(|s| s.split('/').next())
            .ok_or_else(|| anyhow::anyhow!("Invalid sheet URL"))?
            .to_string();
        let mut client = Self {
            hub,
            spreadsheet_id,
            sheet_names: Vec::new(),
        };

        client.sheet_names = client.get_sheet_names().await?;

        Ok(client)
    }
    pub async fn get_sheet_names(&self) -> Result<Vec<String>> {
        let (_, spreadsheet) = self
            .hub
            .spreadsheets()
            .get(&self.spreadsheet_id)
            .doit()
            .await?;
        let names: Vec<String> = spreadsheet
            .sheets
            .unwrap_or_default()
            .into_iter()
            .filter_map(|sheet| sheet.properties?.title)
            .collect();
        Ok(names)
    }
    pub fn get_sheet_name(&self, index: usize) -> Result<&String> {
        let name = self
            .sheet_names
            .get(index)
            .ok_or_else(|| anyhow!("No sheet names saved"))?;

        Ok(name)
    }

    pub async fn get_all_values(&self, sheet_index: usize) -> Result<Vec<Vec<String>>> {
        let sheet_name = self.get_sheet_name(sheet_index)?;
        let range = format!("{}!A:Z", sheet_name);

        let (_, result) = self
            .hub
            .spreadsheets()
            .values_get(&self.spreadsheet_id, &range)
            .doit()
            .await?;

        let rows = result
            .values
            .unwrap_or_default()
            .into_iter()
            .map(|row| {
                row.into_iter()
                    .map(|cell| cell.as_str().unwrap_or("").to_string())
                    .collect()
            })
            .collect();

        Ok(rows)
    }
    pub async fn check_sort(&self) -> Result<()> {
        let sheet_name = self.get_sheet_name(0)?;
        let range = format!("{}!A:A", sheet_name);
        let (_, result) = self
            .hub
            .spreadsheets()
            .values_get(&self.spreadsheet_id, &range)
            .doit()
            .await?;
        let rows: Vec<String> = result
            .values
            .unwrap_or_default()
            .into_iter()
            .map(|row| {
                row.into_iter()
                    .next() // first cell
                    .and_then(|v| v.as_str().map(|s| s.to_string()))
                    .unwrap_or_default()
            })
            .collect();

        let data_rows = &rows[2..];
        for i in 1..data_rows.len() {
            let prev = extract_title(&data_rows[i - 1]);
            let curr = extract_title(&data_rows[i]);

            if curr < prev {
                println!(
                    "Row {} '{}' should come before row {} '{}'",
                    i + 2,
                    curr,
                    i + 1,
                    prev
                );
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;
    use std::env;

    #[tokio::test]
    async fn test_names() -> Result<()> {
        rustls::crypto::aws_lc_rs::default_provider()
            .install_default()
            .ok();
        dotenvy::dotenv().ok();

        let creds_path = env::var("CREDS_PATH")?;
        let client = SheetsClient::new_movie_client(&creds_path).await?;

        let names = client.get_sheet_names().await?;
        println!("{:?}", names);
        //let values = client.get_all_values(0).await?;
        //println!("{:?}", values);
        client.check_sort().await?;

        Ok(())
    }
}
