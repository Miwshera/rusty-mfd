//! Asks RSI's public status page how its services are, for the standby screen.
//!
//! One answer serves every device. The page is asked only while a standby screen (or the
//! settings) is open, so not during the game.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::{Duration, Instant};

use mfd_core::rsi_status::{Report, RsiStatus, RsiStatusSource, URL};

/// The page itself may be cached for this long: asking more often brings nothing new.
const MAX_AGE: Duration = Duration::from_secs(5 * 60);
const TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Default)]
struct Entry {
    status: RsiStatus,
    /// When the last request ended.
    asked: Option<Instant>,
    /// Failed requests since the last good one.
    failures: u32,
}

impl Entry {
    fn due(&self) -> bool {
        let wait = match self.failures {
            0 => MAX_AGE,
            n => crate::weather::quick_retry(n).min(MAX_AGE),
        };
        !self.status.loading && self.asked.is_none_or(|t| t.elapsed() >= wait)
    }

    fn finish(&mut self, result: Result<Report, String>) {
        self.asked = Some(Instant::now());
        self.failures = match result {
            Ok(_) => 0,
            Err(_) => self.failures.saturating_add(1),
        };
        self.status = RsiStatus {
            loading: false,
            failed: result.is_err(),
            report: result.ok(),
        };
    }
}

pub struct StatusPage {
    me: Weak<StatusPage>,
    client: reqwest::Client,
    runtime: tokio::runtime::Handle,
    entry: Mutex<Entry>,
}

impl StatusPage {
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

    async fn fetch(&self) -> Result<Report, String> {
        // For tests of the screen: another address with the same kind of file.
        let url = std::env::var("RUSTY_MFD_RSI_STATUS_URL").unwrap_or_else(|_| URL.to_owned());
        let response = self
            .client
            .get(url)
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(|e| e.to_string())?;
        Report::parse(&response.text().await.map_err(|e| e.to_string())?)
    }
}

impl RsiStatusSource for StatusPage {
    fn get(&self) -> RsiStatus {
        let mut entry = self.lock();
        if entry.due()
            && let Some(me) = self.me.upgrade()
        {
            entry.status.loading = true;
            self.runtime.spawn(async move {
                let result = me.fetch().await;
                if let Err(e) = &result {
                    tracing::warn!("RSI status: {e}");
                }
                me.lock().finish(result);
            });
        }
        entry.status.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asks_rarely_and_forgets_after_a_failure() {
        let mut entry = Entry::default();
        assert!(entry.due(), "never asked");
        let report = Report {
            services: Vec::new(),
            issues: Vec::new(),
        };
        entry.finish(Ok(report));
        assert!(!entry.due());
        assert!(entry.status.report.is_some());

        let ago = |s| Instant::now().checked_sub(Duration::from_secs(s));
        if let Some(t) = ago(299) {
            entry.asked = Some(t);
            assert!(!entry.due());
        }
        if let Some(t) = ago(301) {
            entry.asked = Some(t);
            assert!(entry.due());
        }

        entry.finish(Err("no answer".to_owned()));
        assert!(
            entry.status.report.is_none(),
            "an old report could be wrong"
        );
        assert!(entry.status.failed && !entry.due());
        if let Some(t) = ago(11) {
            entry.asked = Some(t);
            assert!(entry.due(), "the first retry comes soon");
        }
    }
}
