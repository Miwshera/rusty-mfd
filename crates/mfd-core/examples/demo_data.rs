//! Writes the data of the demo on the website: one round of the generated `tour` scenario as the
//! snapshots a page would get, with the field catalog, the display profiles and the actions.
//! Generated values only, nothing from a real session.
//!
//! ```sh
//! cargo run -p mfd-core --example demo_data -- target/site/demo/demo.json
//! ```

use std::path::PathBuf;
use std::time::{Duration, Instant};

use mfd_core::ConnectionStatus;
use mfd_core::actions::mock_list;
use mfd_core::mock_scenarios::scenario;
use mfd_core::profiles::{DisplayProfile, ProfileStore};
use mfd_core::snapshot::{Snapshotter, field_defs};
use sc_telemetry_client::ContractLatch;
use serde_json::{Value, json};

/// The scenario repeats its round this often.
const ROUNDS: usize = 5;
/// Frames of the scenario are 1/20 s apart; every fourth is plenty to look at.
const FRAME_MS: u64 = 50;
const KEEP_EVERY: usize = 4;

/// What changed from `old` to `new`, for objects key by key: a changed value, or `null` for one
/// that is gone. Values that are `null` themselves are left out of the snapshots beforehand.
fn changes(old: &Value, new: &Value) -> Option<Value> {
    if old == new {
        return None;
    }
    let (Value::Object(a), Value::Object(b)) = (old, new) else {
        return Some(new.clone());
    };
    let mut out = serde_json::Map::new();
    for (key, value) in b {
        if let Some(change) = changes(a.get(key).unwrap_or(&Value::Null), value) {
            out.insert(key.clone(), change);
        }
    }
    for key in a.keys().filter(|key| !b.contains_key(*key)) {
        out.insert(key.clone(), Value::Null);
    }
    Some(Value::Object(out))
}

/// Leaves out `null`: the page treats a missing value the same way.
fn without_nulls(value: Value) -> Value {
    match value {
        Value::Object(map) => map
            .into_iter()
            .filter(|(_, v)| !v.is_null())
            .map(|(k, v)| (k, without_nulls(v)))
            .collect(),
        other => other,
    }
}

fn main() -> anyhow::Result<()> {
    let path: PathBuf = std::env::args_os()
        .nth(1)
        .expect("usage: demo_data <output file>")
        .into();
    let frames = scenario("tour").expect("the scenario exists");
    let round = frames.len() / ROUNDS;

    let mut snapshotter = Snapshotter::new();
    let mut contract = ContractLatch::default();
    let start = Instant::now();
    let mut last = Value::Null;
    let mut steps = Vec::new();
    for (i, frame) in frames.iter().take(round).enumerate() {
        contract.absorb(frame);
        let now = start + Duration::from_millis(FRAME_MS * i as u64);
        let snap = snapshotter.build(
            &ConnectionStatus::Connected,
            Some(frame),
            contract.current(),
            now,
        );
        if i % KEEP_EVERY == 0 {
            let snap = without_nulls(serde_json::to_value(&snap)?);
            // The first step holds everything, so a new round can start from nothing.
            steps.push(changes(&last, &snap).unwrap_or_else(|| json!({})));
            last = snap;
        }
    }

    // No profiles of the user who builds the site.
    let profiles = ProfileStore::load(None, DisplayProfile::default_custom());
    let actions: Vec<Value> = mock_list()
        .into_iter()
        .map(|a| json!({ "name": a.action_name, "holdable": a.holdable }))
        .collect();
    let data = json!({
        "version": env!("CARGO_PKG_VERSION"),
        "step_ms": FRAME_MS * KEEP_EVERY as u64,
        "catalog": field_defs(),
        "profiles": profiles.entries().collect::<Vec<_>>(),
        "actions": actions,
        "steps": steps,
    });
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(&path, serde_json::to_vec(&data)?)?;
    println!("{} steps written to {}", steps.len(), path.display());
    Ok(())
}
