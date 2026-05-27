mod api;
mod collector;
mod domain;
mod storage;

use {
    api::Bybit, 
    collector::Orders, 
    storage::Storage,
};

fn main() -> Result<
    (), 
    Box<dyn std::error::Error>
> 
{
    println!("\nI. Fetching API_KEY...");
    let client = Bybit::new(
        dotenv::var("API_KEY")
            .expect("API_KEY incorrect"),
        dotenv::var("API_SECRET")
            .expect("API_SECRET incorrect"),
        dotenv::var("BASE_URL")
            .expect("BASE_URL incorrect"),
    );
    println!("I.I. API_KEY has been fetched");

    println!("\nII. Connecting to Bybit...");
    let mut collector = Orders::connect_client(
        client
    );
    println!("II.I. Bybit API connected");

    println!("\nIII. Collecting an orders...");
    let trades = collector.collect()?;
    Storage::save_and_sort_by_days(trades)?;
    println!("III.I. Orders has been collected");

    println!("\nEverything is done.");

    Ok(())
}
