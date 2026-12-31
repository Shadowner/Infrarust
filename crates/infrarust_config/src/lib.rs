//! Configuration types for the Infrarust Minecraft proxy.

pub mod defaults;
pub mod domain;
pub mod duration;
pub mod error;
pub mod migrate;
pub mod provider;
pub mod proxy;
pub mod secrets;
pub mod server;
pub mod types;
pub mod validation;

// Main re-exports for ergonomics
pub use domain::DomainIndex;
pub use error::{ConfigError, ProxyValidationError, ServerValidationError, WasmValidationError};
pub use provider::{ConfigChange, ConfigProvider};
pub use proxy::{ProxyConfig, UnknownDomainBehavior};
pub use server::ServerConfig;
pub use types::*;
pub use validation::{
    ConfigWarnings, MAX_IDENTIFIER_LEN, balance_warnings, validate_proxy_config,
    validate_proxy_document, validate_server_config, validate_server_configs,
    validate_server_forwarding, validate_wasm_config, wasm_warnings,
};
