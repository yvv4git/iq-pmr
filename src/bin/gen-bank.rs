use std::fs;

use iq_pmr::adaptors::bank::JsonBank;
use iq_pmr::ports::Bank;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bank = JsonBank::generate();
    let json = bank.to_json();

    fs::create_dir_all("assets")?;
    fs::write("assets/bank.json", json)?;

    println!("wrote {} items to assets/bank.json", bank.len());
    Ok(())
}
