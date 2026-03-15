//! Covil Core

#![deny(unsafe_code)]
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const PROD_MODE: bool = false;

pub mod sys {
    pub mod metrics;
    pub mod monitor;
    pub mod services;
    pub mod network;
    pub mod logger;
    pub mod config;
}
pub mod ipc {
    pub mod ipc;
    pub mod gate;
}