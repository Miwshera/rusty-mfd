//! Summarises a capture file: context timeline, which fields each context carries, value ranges
//! and events. Runs the frames through the same context engine as the app, timed by game time.
//!
//! ```sh
//! cargo run -p mfd-core --example inspect -- session.sccap
//! ```

use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

use mfd_core::ConnectionStatus;
use mfd_core::snapshot::{Snapshotter, field_defs};

#[derive(Default)]
struct Stat {
    frames: u64,
    min: Option<f64>,
    max: Option<f64>,
    texts: BTreeSet<String>,
}

fn mmss(ms: i64) -> String {
    let s = ms.max(0) / 1000;
    format!("{:02}:{:02}", s / 60, s % 60)
}

fn main() -> anyhow::Result<()> {
    let path = std::env::args()
        .nth(1)
        .expect("usage: inspect <capture file>");
    let frames = mfd_core::mock::capture::read_file(&path)?;
    anyhow::ensure!(!frames.is_empty(), "the capture is empty");

    let defs = field_defs();
    // The front end sends no game clock (0); start at the first frame that has one.
    let t0 = frames
        .iter()
        .filter_map(|f| f.header.map(|h| h.game_time_unix_ms))
        .find(|t| *t > 1_000_000_000_000) // a real UTC clock, not the front end's
        .unwrap_or(0);
    let t_end = frames
        .last()
        .unwrap()
        .header
        .map_or(0, |h| h.game_time_unix_ms);
    let seq0 = frames[0].header.map_or(0, |h| h.sequence);
    let seq_end = frames.last().unwrap().header.map_or(0, |h| h.sequence);
    let bytes = std::fs::metadata(&path)?.len();
    println!("# {path}");
    println!(
        "{} frames ({} at 20 Hz), {} game time, game frames {seq0}..{seq_end}, avg {} bytes/frame\n",
        frames.len(),
        mmss(frames.len() as i64 * 50),
        mmss(t_end - t0),
        bytes / frames.len() as u64
    );

    let base = Instant::now();
    let mut snapshotter = Snapshotter::new();
    let mut timeline: Vec<(i64, String)> = Vec::new();
    let mut per_ctx: BTreeMap<String, (u64, BTreeMap<&'static str, Stat>)> = BTreeMap::new();
    let mut raw_events = Vec::new();
    let mut qt_trace: Vec<(i64, String)> = Vec::new();
    let mut air_trace: Vec<(i64, String)> = Vec::new();
    let mut seat_trace: Vec<(i64, String)> = Vec::new();
    let mut weapon_names: BTreeMap<String, u64> = BTreeMap::new();

    for frame in &frames {
        let gt = frame.header.map_or(t0, |h| h.game_time_unix_ms).max(t0);
        if let Some(w) = &frame.weapons {
            for x in &w.weapons {
                *weapon_names.entry(x.name.clone()).or_default() += 1;
            }
        }
        {
            // Who sits where, and which sub-frames come with it.
            let state = frame.actor.as_ref().and_then(|a| a.state.as_ref());
            let vehicle = frame.vehicle.as_ref().and_then(|v| v.state.as_ref());
            let line = format!(
                "loco={} role={} seat={:?} op={} vehicle={} turret={} weapons={}",
                state.map_or(-1, |s| s.locomotion),
                state.map_or(-1, |s| s.crew_role),
                state.map_or("", |s| s.seat_name.as_str()),
                state
                    .and_then(|s| s.operator_mode)
                    .map_or("-".into(), |m| m.to_string()),
                vehicle.map_or("-".into(), |v| format!("type{}:{:?}", v.r#type, v.name)),
                frame.turret.is_some(),
                frame.weapons.is_some(),
            );
            if seat_trace.last().is_none_or(|(_, l)| *l != line) {
                seat_trace.push((gt - t0, line));
            }
        }
        let now = base + Duration::from_millis((gt - t0).max(0) as u64);
        let snap = snapshotter.build(&ConnectionStatus::Connected, Some(frame), None, now);

        let mut label = serde_json::to_value(snap.context)?
            .to_string()
            .replace('"', "");
        if let Some(q) = snap.sub.quantum {
            label.push_str(&format!(" +QT:{q:?}"));
        }
        if let Some(m) = snap.sub.operator_mode {
            label.push_str(&format!(" +op:{m}"));
        }
        if snap.sub.menu_open {
            label.push_str(" +menu");
        }
        if let Some(v) = &snap.data.vehicle {
            label.push_str(&format!(" [{}]", v.name));
        }
        if timeline.last().is_none_or(|(_, l)| *l != label) {
            timeline.push((gt - t0, label));
        }

        let ctx_key = serde_json::to_value(snap.context)?
            .to_string()
            .replace('"', "");
        let entry = per_ctx.entry(ctx_key).or_default();
        entry.0 += 1;
        for (id, r) in &snap.fields {
            let s = entry.1.entry(id).or_default();
            s.frames += 1;
            if let Some(v) = r.value {
                s.min = Some(s.min.map_or(v, |m| m.min(v)));
                s.max = Some(s.max.map_or(v, |m| m.max(v)));
            } else if s.texts.len() < 6 {
                s.texts.insert(r.text.clone());
            }
        }

        if let Some(ev) = &frame.events {
            for e in &ev.events {
                raw_events.push((gt - t0, frame.header.map_or(0, |h| h.sequence), e.r#type));
            }
        }
        if let Some(actor) = &frame.actor {
            let oxygen = actor
                .vitals
                .as_ref()
                .and_then(|v| v.oxygen.as_ref())
                .map(|g| (g.current, g.max));
            let line = format!(
                "oxygen={} hr={:.0} breathable={} pressure={:.2} temp={:.0} locomotion={}",
                oxygen.map_or("-".into(), |(c, m)| format!("{c:.2}/{m:.2}")),
                actor.vitals.as_ref().map_or(0.0, |v| v.heart_rate / 10.0) * 10.0,
                actor
                    .environment
                    .as_ref()
                    .is_some_and(|e| e.breathable_atmosphere),
                actor.vitals.as_ref().map_or(-1.0, |v| v.pressure),
                actor
                    .environment
                    .as_ref()
                    .map_or(-999.0, |e| e.external_temperature),
                actor.state.as_ref().map_or(0, |s| s.locomotion),
            );
            if air_trace.last().is_none_or(|(_, l)| *l != line) {
                air_trace.push((gt - t0, line));
            }
        }
        if let Some(q) = frame
            .vehicle
            .as_ref()
            .and_then(|v| v.state.as_ref())
            .and_then(|s| s.quantum_travel.as_ref())
        {
            let bucket = |r: f32| (r * 10.0).floor() as i32 * 10;
            let line = format!(
                "state={} spool={}% calib={}% dest={} eta={} dist={}",
                q.state,
                bucket(q.spool_ratio),
                bucket(q.calibration_ratio),
                q.destination
                    .as_ref()
                    .map_or("-", |d| d.display_name.as_str()),
                q.eta_seconds
                    // In 10 s steps, so the trace does not get a line per frame.
                    .map_or("-".into(), |e| {
                        let b = (e / 10.0).floor() * 10.0;
                        format!("{b:.0}..{:.0}s", b + 10.0)
                    }),
                q.remaining_distance_m
                    .map_or("-".into(), |d| format!("{:.1e}", d)),
            );
            if qt_trace.last().is_none_or(|(_, l)| *l != line) {
                qt_trace.push((gt - t0, line));
            }
        }
    }

    println!("## Timeline (game time, debounced context)");
    for (i, (t, label)) in timeline.iter().enumerate() {
        let end = timeline.get(i + 1).map_or(t_end - t0, |n| n.0);
        println!("{}  {:>6.1}s  {label}", mmss(*t), (end - t) as f64 / 1000.0);
    }

    println!("\n## Raw events ({})", raw_events.len());
    for (t, seq, kind) in &raw_events {
        println!("{}  #{seq}  type {kind}", mmss(*t));
    }

    println!("\n## Quantum trace (state: 1 OFF, 2 IDLE, 3 ALIGNING, 4 TRAVELING, 5 COOLDOWN)");
    for (t, line) in &qt_trace {
        println!("{}  {line}", mmss(*t));
    }

    println!("\n## Weapon names ({})", weapon_names.len());
    for (name, frames) in &weapon_names {
        println!("{name}  ({frames} frames)");
    }
    println!("\n## Seat trace ({} changes)", seat_trace.len());
    for (t, line) in seat_trace.iter().take(400) {
        println!("{}  {line}", mmss(*t));
    }
    println!("\n## Air trace ({} changes)", air_trace.len());
    for (t, line) in air_trace.iter().take(400) {
        println!("{}  {line}", mmss(*t));
    }

    for (ctx, (n, stats)) in &per_ctx {
        println!(
            "\n## Context {ctx}: {n} frames, {} fields with data",
            stats.len()
        );
        for def in &defs {
            let Some(s) = stats.get(def.id) else { continue };
            let cover = 100 * s.frames / n;
            let range = match (s.min, s.max) {
                (Some(a), Some(b)) if (a - b).abs() < 1e-9 => format!("{a:.3}"),
                (Some(a), Some(b)) => format!("{a:.3} .. {b:.3}"),
                _ => s.texts.iter().cloned().collect::<Vec<_>>().join(" | "),
            };
            println!("  {:<24} {:>3}%  {range}", def.id, cover);
        }
    }

    let never: Vec<_> = defs
        .iter()
        .filter(|d| per_ctx.values().all(|(_, s)| !s.contains_key(d.id)))
        .map(|d| d.id)
        .collect();
    println!("\n## Never present ({})\n{}", never.len(), never.join(", "));
    Ok(())
}
