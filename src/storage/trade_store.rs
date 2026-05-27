use {
    crate::domain::Order,
    chrono::{TimeZone, Utc},
    std::{
        fs::{create_dir_all, OpenOptions},
        io::Write,
        collections::HashMap,
    },
};

pub struct Storage;

impl Storage {
    pub fn save_and_sort_by_days(
        orders: Vec<Order>
    ) -> Result<(), Box<dyn std::error::Error>> 
    {
        let mut buckets: HashMap<
            String,
            Vec<Order>
        > = HashMap::new();

        for order in orders {
            let utc = Utc
                .timestamp_millis_opt(
                    order.exec_time
                )
                .single()
                .unwrap_or_else(|| Utc::now());

            let day = utc
                .format("%Y-%m-%d")
                .to_string();
            buckets.entry(day)
                .or_default()
                .push(order);
        }

        create_dir_all("data")?;

        for (day, orders) in buckets {
            let json_path = format!(
                "data/json/{}.json",
                day
            );
            let csv_path = format!(
                "data/csv/{}.csv",
                day
            );

            // JSON
            std::fs::write(
                &json_path,
                serde_json::to_string_pretty(
                    &orders
                )?,
            )?;

            // CSV
            let mut file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&csv_path)?;

            for order in orders {
                writeln!(
                    file,
                    "{},{},{},{},{},{}",
                    order.id,
                    order.symbol, 
                    order.side, 
                    order.price, 
                    order.qty, 
                    order.exec_time,
                )?;
            }
        }
        
        Ok(())
    }
}
