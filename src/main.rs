#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    iq_pmr::cmd::run().await
}
