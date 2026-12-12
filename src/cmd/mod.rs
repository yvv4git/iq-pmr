mod gen_bank;
mod server;

const USAGE: &str = "usage: iq-pmr [serve|gen-bank]";

pub async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let command = std::env::args().nth(1);

    match command.as_deref() {
        None | Some("serve") => server::run().await,
        Some("gen-bank") => gen_bank::run(),
        Some(other) => {
            eprintln!("unknown command `{other}`");
            eprintln!("{USAGE}");
            std::process::exit(2);
        }
    }
}
