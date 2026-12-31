//! Server manager configuration (auto start/stop).

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::defaults;

/// Server manager configuration (auto start/stop).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerManagerConfig {
    Local(LocalManagerConfig),
    Pterodactyl(PterodactylManagerConfig),
    Crafty(CraftyManagerConfig),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ManagerLifecycle {
    pub shutdown_after: Option<Duration>,
    pub start_timeout: Duration,
    pub poll_interval: Duration,
}

impl ServerManagerConfig {
    pub const fn lifecycle(&self) -> ManagerLifecycle {
        macro_rules! lifecycle {
            ($cfg:expr) => {
                ManagerLifecycle {
                    shutdown_after: $cfg.shutdown_after,
                    start_timeout: $cfg.start_timeout,
                    poll_interval: $cfg.poll_interval,
                }
            };
        }
        match self {
            Self::Local(cfg) => lifecycle!(cfg),
            Self::Pterodactyl(cfg) => lifecycle!(cfg),
            Self::Crafty(cfg) => lifecycle!(cfg),
        }
    }
}

/// Local provider: launches a local Java process.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LocalManagerConfig {
    /// Command to execute (e.g., "java")
    pub command: String,
    /// Working directory
    pub working_dir: std::path::PathBuf,
    /// Arguments (ex: `["-Xmx4G", "-jar", "server.jar", "nogui"]`)
    #[serde(default)]
    pub args: Vec<String>,
    /// Pattern in stdout indicating the server is ready
    #[serde(default = "defaults::ready_pattern")]
    pub ready_pattern: String,
    /// Timeout for graceful shutdown
    #[serde(default = "defaults::shutdown_timeout")]
    #[serde(with = "crate::duration")]
    pub shutdown_timeout: Duration,
    /// Idle duration before automatic shutdown (None = disabled)
    #[serde(default)]
    #[serde(with = "crate::duration::option")]
    pub shutdown_after: Option<Duration>,
    /// Timeout for server startup
    #[serde(default = "defaults::start_timeout")]
    #[serde(with = "crate::duration")]
    pub start_timeout: Duration,
    #[serde(default = "defaults::poll_interval")]
    #[serde(with = "crate::duration")]
    pub poll_interval: Duration,
}

macro_rules! rest_manager_config {
    ($name:ident) => {
        #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(deny_unknown_fields)]
        pub struct $name {
            pub api_url: String,
            pub api_key: String,
            pub server_id: String,
            #[serde(default)]
            #[serde(with = "crate::duration::option")]
            pub shutdown_after: Option<Duration>,
            #[serde(default = "defaults::start_timeout")]
            #[serde(with = "crate::duration")]
            pub start_timeout: Duration,
            #[serde(default = "defaults::poll_interval")]
            #[serde(with = "crate::duration")]
            pub poll_interval: Duration,
        }
    };
}

rest_manager_config!(PterodactylManagerConfig);
rest_manager_config!(CraftyManagerConfig);
