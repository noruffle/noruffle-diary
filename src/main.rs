mod api;
mod collector;
mod domain;
mod storage;

use {api::BybitClient, collector::TradeCollector, storage::TradeStore};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("\nI. Fetching API_KEY...");
    let client = BybitClient::new(
    dotenv::var("API_KEY").expect("API_KEY incorrect"),
    dotenv::var("API_SECRET").expect("API_SECRET incorrect"),
  );
  println!("I.I. API_KEY has been fetched");

  println!("\nII. Connecting to Bybit...");
  let mut collector = TradeCollector::new(client);
  println!("II.I. Bybit API connected");

  println!("\nIII. Collecting an orders...");
  let trades = collector.fetch_all_trades()?;
  TradeStore::save_by_days(trades)?;
  println!("III.I. Orders has been collected");

  println!("done");

  Ok(())
}
