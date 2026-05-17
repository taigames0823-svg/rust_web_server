use std::{net::SocketAddr, sync::Arc};

use anyhow::Context;
use axum::{
    extract::State,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tracing::info;

#[derive(Clone)]
struct AppState {
    hal: Arc<dyn HalProvider + Send + Sync>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "rust_web_server=info,tower_http=info".into()),
        )
        .init();

    let state = AppState {
        hal: Arc::new(AndroidHalProvider::new()),
    };

    let app = Router::new()
        .route("/api/v1/health", get(health))
        .route("/api/v1/echo", post(echo))
        .route("/api/v1/hal/status", get(hal_status))
        .with_state(state);

    let http_addr: SocketAddr = "0.0.0.0:8080".parse().unwrap();
    let https_addr: SocketAddr = "0.0.0.0:8443".parse().unwrap();

    let tls = load_rustls_config("certs/server.crt", "certs/server.key")?;

    info!("HTTP server listening on {http_addr}");
    info!("HTTPS server listening on {https_addr}");

    tokio::try_join!(
        async { axum_server::bind(http_addr).serve(app.clone().into_make_service()).await },
        async {
            axum_server::bind_rustls(https_addr, tls)
                .serve(app.into_make_service())
                .await
        }
    )
    .context("failed to run server")?;

    Ok(())
}

fn load_rustls_config(cert_path: &str, key_path: &str) -> anyhow::Result<axum_server::tls_rustls::RustlsConfig> {
    axum_server::tls_rustls::RustlsConfig::from_pem_file(cert_path, key_path)
        .map_err(|e| anyhow::anyhow!(e))
}

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    timestamp: DateTime<Utc>,
}

async fn health() -> impl IntoResponse {
    Json(HealthResponse {
        status: "ok",
        timestamp: Utc::now(),
    })
}

#[derive(Deserialize)]
struct EchoRequest {
    message: String,
}

#[derive(Serialize)]
struct EchoResponse {
    echoed_message: String,
    timestamp: DateTime<Utc>,
}

async fn echo(Json(req): Json<EchoRequest>) -> impl IntoResponse {
    Json(EchoResponse {
        echoed_message: req.message,
        timestamp: Utc::now(),
    })
}

#[derive(Serialize)]
struct HalStatusResponse {
    provider: String,
    details: String,
    timestamp: DateTime<Utc>,
}

async fn hal_status(State(state): State<AppState>) -> impl IntoResponse {
    let (provider, details) = state.hal.read_status();
    Json(HalStatusResponse {
        provider,
        details,
        timestamp: Utc::now(),
    })
}

trait HalProvider {
    fn read_status(&self) -> (String, String);
}

struct AndroidHalProvider;

impl AndroidHalProvider {
    fn new() -> Self {
        Self
    }
}

impl HalProvider for AndroidHalProvider {
    fn read_status(&self) -> (String, String) {
        #[cfg(target_os = "android")]
        {
            // 在 Android 上可透過 JNI 呼叫 Java/Kotlin 再接到 HAL 或 system service。
            ("android-hal-jni".into(), android_hal_bridge::query_hal_status())
        }

        #[cfg(not(target_os = "android"))]
        {
            (
                "mock-hal".into(),
                "Not running on Android. HAL access mocked for local development.".into(),
            )
        }
    }
}

#[cfg(target_os = "android")]
mod android_hal_bridge {
    pub fn query_hal_status() -> String {
        // 實務上可在這裡接 JNI 呼叫，例如：
        // com.example.hal.HalManager.getStatusJson()
        "JNI bridge ready; connect to Android HAL manager implementation.".to_string()
    }
}
