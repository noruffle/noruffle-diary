use crate::domain::Trade;
use chrono::{ TimeZone, Utc};
use std::fs::{create_dir_all, OpenOptions};
use std::io::Write;

pub struct TradeStore;

impl TradeStore {
    pub fn save_by_days(trades: Vec<Trade>) -> Result<(), Box<dyn std::error::Error>> {
        let mut buckets: std::collections::HashMap<String, Vec<Trade>> = std::collections::HashMap::new();

        for t in trades {
            let dt = Utc
                .timestamp_millis_opt(t.exec_time)
                .single()
                .unwrap_or_else(|| Utc::now());

            let day = dt.format("%Y-%m-%d").to_string();
            buckets.entry(day).or_default().push(t);
        }

        create_dir_all("data")?;

        for (day, trades) in buckets {
            let json_path = format!("data/{}.json", day);
            let csv_path = format!("data/{}.csv", day);

            // JSON
            std::fs::write(
                &json_path,
                serde_json::to_string_pretty(&trades)?,
            )?;

            // CSV
            let mut file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&csv_path)?;

            for t in trades {
                writeln!(
                    file,
                    "{},{},{},{},{},{}",
                    t.exec_id, t.symbol, t.side, t.price, t.qty, t.exec_time
                )?;
            }
        }
        
        Ok(())
    }
}
