use std::sync::Arc;

use crate::adaptors::bank::JsonBank;
use crate::adaptors::http::build_router;
use crate::adaptors::memory::MemorySessionStore;
use crate::adaptors::svg::SvgRenderer;
use crate::application::Application;
use crate::config::Config;
use crate::infra;
use crate::ports::Bank;

pub async fn run() -> Result<(), Box<dyn std::error::Error>> {
    infra::init_tracing();

    let config = Config::from_env();
    let bank = Arc::new(JsonBank::load());
    tracing::info!(items = bank.len(), "loaded item bank");

    let sessions = Arc::new(MemorySessionStore::new());
    let renderer = Arc::new(SvgRenderer);
    let application = Arc::new(Application::new(bank, sessions, renderer));

    let app = build_router(application);

    let listener = tokio::net::TcpListener::bind(&config.bind_addr).await?;
    tracing::info!(addr = %config.bind_addr, "listening");

    axum::serve(listener, app).await?;
    Ok(())
}
