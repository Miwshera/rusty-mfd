//! Fetches the weather for the standby screen from wttr.in.
//!
//! One report serves every device. It is fetched only while a standby screen asks for it, so
//! nothing is sent during the game, and nothing at all until the user has entered a place.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use mfd_core::weather::{Report, WeatherError, WeatherSource, WeatherStatus, url};

/// wttr.in is a free service: ask rarely.
const MAX_AGE: Duration = Duration::from_secs(30 * 60);
/// The longest wait after a failure; sooner at first (see `quick_retry`).
const RETRY: Duration = Duration::from_secs(5 * 60);
const TIMEOUT: Duration = Duration::from_secs(20);

/// How long to wait after `failures` failures in a row. Right after the computer has started, the
/// network may take a moment: the first retries come quickly, later ones rarely.
pub fn quick_retry(failures: u32) -> Duration {
    Duration::from_secs(10 << failures.saturating_sub(1).min(5)).min(RETRY)
}

/// `None`: do not ask again. wttr.in does not know the place, and Setup says so; only another
/// place helps. `known`: wttr.in has sent a report for this place before, so it does exist.
fn retry_after(error: WeatherError, failures: u32, known: bool) -> Option<Duration> {
    match error {
        WeatherError::NotFound if !known => None,
        _ => Some(quick_retry(failures)),
    }
}

#[derive(Default)]
struct Entry {
    location: String,
    status: WeatherStatus,
    /// When the last request ended.
    asked: Option<Instant>,
    /// Failed requests since the last good one.
    failures: u32,
}

pub struct Weather {
    me: Weak<Weather>,
    client: reqwest::Client,
    runtime: tokio::runtime::Handle,
    entry: Mutex<Entry>,
}

impl Weather {
    pub fn new(runtime: &tokio::runtime::Handle) -> Arc<Self> {
        let client = crate::update::http_client(TIMEOUT);
        Arc::new_cyclic(|me| Self {
            me: me.clone(),
            client,
            runtime: runtime.clone(),
            entry: Mutex::default(),
        })
    }

    fn lock(&self) -> MutexGuard<'_, Entry> {
        self.entry.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn ask(&self, location: &str) -> WeatherStatus {
        let mut entry = self.lock();
        if entry.location != location {
            *entry = Entry {
                location: location.to_owned(),
                ..Entry::default()
            };
        }
        let wait = match entry.status.error {
            Some(e) => retry_after(e, entry.failures, entry.status.report.is_some()),
            None => Some(MAX_AGE),
        };
        let due = entry
            .asked
            .is_none_or(|t| wait.is_some_and(|wait| t.elapsed() >= wait));
        if due
            && !entry.status.loading
            && !location.is_empty()
            && let Some(me) = self.me.upgrade()
        {
            entry.status.loading = true;
            let location = location.to_owned();
            self.runtime.spawn(async move {
                let result = me.fetch(&location).await;
                me.finish(&location, result);
            });
        }
        entry.status.clone()
    }

    async fn fetch(&self, location: &str) -> Result<Report, WeatherError> {
        let failed = |e: &dyn std::fmt::Display| {
            tracing::warn!("weather: {e}");
            WeatherError::Unavailable
        };
        // Errors without their URL: the place stays out of the log.
        let response = self
            .client
            .get(url(location))
            .send()
            .await
            .map_err(|e| failed(&e.without_url()))?;
        let status = response.status();
        let text = response
            .text()
            .await
            .map_err(|e| failed(&e.without_url()))?;
        if status == reqwest::StatusCode::NOT_FOUND || text.starts_with("location not found") {
            tracing::warn!("weather: wttr.in does not know the place");
            return Err(WeatherError::NotFound);
        }
        if !status.is_success() {
            return Err(failed(&format!("wttr.in answered {status}")));
        }
        Report::parse(&text).map_err(|e| failed(&e))
    }

    fn finish(&self, location: &str, result: Result<Report, WeatherError>) {
        let mut entry = self.lock();
        // The place changed in the meantime.
        if entry.location != location {
            return;
        }
        entry.asked = Some(Instant::now());
        entry.status.loading = false;
        match result {
            Ok(report) => {
                entry.status.report = Some(report);
                entry.status.updated = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .ok()
                    .map(|d| d.as_secs());
                entry.status.error = None;
                entry.failures = 0;
            }
            Err(e) => {
                entry.status.error = Some(e);
                entry.failures = entry.failures.saturating_add(1);
            }
        }
    }
}

impl WeatherSource for Weather {
    fn get(&self, location: &str) -> WeatherStatus {
        self.ask(location)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retries_quickly_at_first_and_then_rarely() {
        let waits: Vec<u64> = (1..=8).map(|n| quick_retry(n).as_secs()).collect();
        assert_eq!(waits, [10, 20, 40, 80, 160, 300, 300, 300]);
    }

    #[test]
    fn an_unknown_place_is_not_asked_for_again() {
        assert_eq!(retry_after(WeatherError::NotFound, 1, false), None);
        // Known places and missing answers are retried.
        let soon = Some(quick_retry(1));
        assert_eq!(retry_after(WeatherError::NotFound, 1, true), soon);
        assert_eq!(retry_after(WeatherError::Unavailable, 1, false), soon);
    }
}
