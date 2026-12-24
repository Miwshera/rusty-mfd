//! Core of rusty-mfd: the telemetry connection, context detection, snapshots for the UI,
//! config and display profiles.

pub mod actions;
pub mod alerts;
pub mod config;
pub mod context;
pub mod hub;
pub mod last_place;
pub mod launcher;
pub mod mock_scenarios;
pub mod names;
pub mod profiles;
pub mod rsi_status;
pub mod seat;
pub mod secret;
pub mod snapshot;
pub mod units;
pub mod update;
pub mod weather;

pub use sc_telemetry_client::{ConnectionStatus, PASSPHRASE_HINT, Passphrase};
pub use sc_telemetry_mock as mock;
