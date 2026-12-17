pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

pub mod schema;

pub mod device;
pub mod config;