use std::sync::Arc;

use tokio::signal;

use crate::adaptors::bank::JsonBank;
use crate::adaptors::http::build_router;
use crate::adaptors::i18n::Catalog;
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
    let translator = Arc::new(Catalog::load());

    let app = build_router(application, translator);

    let listener = tokio::net::TcpListener::bind(&config.bind_addr).await?;
    tracing::info!(addr = %config.bind_addr, "listening");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    tracing::info!("server stopped");
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {}
        _ = terminate => {}
    }

    tracing::info!("shutdown signal received");
}
