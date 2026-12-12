#[derive(Debug, Clone)]
pub struct Config {
    pub bind_addr: String,
}

impl Config {
    pub fn from_env() -> Self {
        let bind_addr =
            std::env::var("PMR_BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".to_string());

        Self { bind_addr }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            bind_addr: "127.0.0.1:8080".to_string(),
        }
    }
}
