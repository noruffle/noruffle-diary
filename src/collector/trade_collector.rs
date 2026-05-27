use{
    std::collections::HashSet,
    crate::api::Bybit,
    crate::domain::Order,
};

pub struct Orders {
    client: Bybit,
    seen: HashSet<String>,
}

impl Orders {
    pub fn connect_client(
        client: Bybit
    ) -> Self 

    {
        Self {
            client,
            seen: HashSet::new(),
        }
    }

    pub fn collect(
        &mut self,
    ) -> Result<Vec<Order>, Box<dyn std::error::Error>> 
    {
        let mut result = vec![];
        let mut end_time = chrono::Utc::now()
            .timestamp_millis();
        let window = 7 * 24 * 60 * 60 * 1000;

        loop {
            let start_time = end_time - window;
            let json = self.client.fetch_page(
                start_time, 
                end_time
            )?;

            if json["retCode"] != 0 {
                break;
            }

            let list = json["result"]["list"]
                .as_array()
                .cloned()
                .unwrap_or_default();

            if list.is_empty() {
                break;
            }

            let mut min_time: Option<i64> = None;
            // TODO 
            for item in list {
                let id = item["execId"]
                    .as_str()
                    .unwrap_or("")
                    .to_string();

                if self.seen.contains(&id) {
                    continue;
                }

                self.seen.insert(id.clone());

                let exec_time = item["execTime"]
                    .as_str()
                    .unwrap_or("0")
                    .parse::<i64>()
                    .unwrap_or(0);

                if min_time
                    .map_or(
                        true, 
                        |t| exec_time < t
                    ) 
                {
                    min_time = Some(exec_time);
                }

                result.push(
                    Order {
                        id,
                        symbol: item["symbol"]
                            .as_str()
                            .unwrap_or("")
                            .to_string(),
                        side: item["side"]
                            .as_str()
                            .unwrap_or("")
                            .to_string(),
                        price: item["execPrice"]
                            .as_str()
                            .unwrap_or("")
                            .to_string(),
                        qty: item["execQty"]
                            .as_str()
                            .unwrap_or("")
                            .to_string(),
                        exec_time,
                });
            }

            match min_time {
                Some(t) if t > 0 => end_time = t,
                _ => break,
            }
        }

        Ok(result)
    }
}
