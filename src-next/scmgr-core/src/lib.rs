pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

mod tools;

mod runners;

pub mod schema;

pub mod device;
pub mod config;
pub mod game;