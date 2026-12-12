use std::fs;

use crate::adaptors::bank::JsonBank;
use crate::ports::Bank;

pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let bank = JsonBank::generate();
    let json = bank.to_json();

    fs::create_dir_all("assets")?;
    fs::write("assets/bank.json", json)?;

    println!("wrote {} items to assets/bank.json", bank.len());
    Ok(())
}
