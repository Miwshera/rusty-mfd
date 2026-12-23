//! The state of RSI's services on the standby screen, from the public status page
//! <https://status.robertsspaceindustries.com>.

use serde::{Deserialize, Deserializer, Serialize};

/// The small summary behind the status page (its RSS feed only lists past incidents).
pub const URL: &str = "https://status.robertsspaceindustries.com/index.json";

/// More than the page has ever listed; a broken answer must not flood the screen.
const MAX_SERVICES: usize = 12;
const MAX_ISSUES: usize = 5;
const MAX_TEXT: usize = 200;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RsiStatusConfig {
    /// Show the services on the standby screen. Off: the status page is never asked.
    pub show: bool,
}

impl Default for RsiStatusConfig {
    fn default() -> Self {
        Self { show: true }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    Operational,
    Maintenance,
    Degraded,
    Partial,
    Major,
    /// A word this version does not know.
    Unknown,
}

impl<'de> Deserialize<'de> for Level {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        // RSI's words, and those of cState, the software behind the page.
        Ok(match String::deserialize(d)?.as_str() {
            "operational" | "ok" => Self::Operational,
            "maintenance" | "notice" => Self::Maintenance,
            "degraded" | "disrupted" => Self::Degraded,
            "partial" => Self::Partial,
            "major" | "down" => Self::Major,
            _ => Self::Unknown,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Service {
    pub name: String,
    pub level: Level,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Report {
    pub services: Vec<Service>,
    /// Titles of the open incidents, in English.
    pub issues: Vec<String>,
}

#[derive(Deserialize)]
struct Page {
    systems: Vec<System>,
}

#[derive(Deserialize)]
struct System {
    name: String,
    status: Level,
    #[serde(default, rename = "unresolvedIssues")]
    issues: Vec<Issue>,
}

#[derive(Deserialize)]
struct Issue {
    #[serde(default)]
    title: String,
}

/// The page does not escape the texts it puts into the JSON, so a title with quotes breaks it, of
/// all times during an incident. Each value has its own line: escapes what is inside.
fn repair(text: &str) -> String {
    let fix = |line: &str| -> Option<String> {
        let (key, rest) = line.split_once("\": \"")?;
        let end = rest.rfind('"')?;
        let (value, tail) = rest.split_at(end);
        let value = value.replace('\\', "\\\\").replace('"', "\\\"");
        Some(format!("{key}\": \"{value}{tail}"))
    };
    text.lines()
        .map(|l| fix(l).unwrap_or_else(|| l.to_owned()) + "\n")
        .collect()
}

fn short(text: &str) -> String {
    text.trim().chars().take(MAX_TEXT).collect()
}

impl Report {
    /// Reads the status page's `index.json`.
    ///
    /// # Errors
    /// What is wrong with the answer.
    pub fn parse(text: &str) -> Result<Self, String> {
        let page: Page = serde_json::from_str(text)
            .or_else(|_| serde_json::from_str(&repair(text)))
            .map_err(|e| format!("unexpected answer from the status page: {e}"))?;
        if page.systems.is_empty() {
            return Err("the status page lists no services".to_owned());
        }
        let mut issues: Vec<String> = Vec::new();
        for issue in page.systems.iter().flat_map(|s| &s.issues) {
            // One incident can affect several services.
            let title = short(&issue.title);
            if !title.is_empty() && !issues.contains(&title) && issues.len() < MAX_ISSUES {
                issues.push(title);
            }
        }
        let services = page
            .systems
            .into_iter()
            .take(MAX_SERVICES)
            .map(|s| Service {
                name: short(&s.name),
                level: s.status,
            })
            .collect();
        Ok(Self { services, issues })
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct RsiStatus {
    /// A request is on its way.
    pub loading: bool,
    /// The last answer. Gone when a later request fails: an old "operational" could be wrong.
    pub report: Option<Report>,
    /// The last request failed.
    pub failed: bool,
}

/// What the web server asks of the app. Returns at once; a request runs in the background and
/// shows in a later `get`.
pub trait RsiStatusSource: Send + Sync {
    fn get(&self) -> RsiStatus;
}

/// The answer of `/api/rsi-status`.
#[derive(Serialize)]
pub struct RsiStatusView {
    pub show: bool,
    #[serde(flatten)]
    pub status: RsiStatus,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The layout of the real page (2026-12-23), blank lines included.
    fn page(status: &str, issues: &str) -> String {
        format!(
            r#"

{{
  "is": "index",
  "description": "We monitor our services.",
  "summaryStatus": "operational",
  "categories": [
      {{
        "name": "Uncategorized",
        "hideTitle": true
      }}
  ],
  "systems": [
      {{
        "name": "Platform",
        "category": "Uncategorized", 

        "status": "operational",
        "unresolvedIssues": []
      }},
      {{
        "name": "Persistent Universe",
        "category": "Uncategorized", 
        "status": "{status}",
        "unresolvedIssues": [{issues}]
      }},
      {{
        "name": "Arena Commander",
        "status": "{status}",
        "unresolvedIssues": [{issues}]
      }}
  ],
  "buildDate": "2026-12-22"
}}
"#
        )
    }

    fn issue(title: &str) -> String {
        format!(
            "\n            {{\n              \"is\": \"issue\",\n              \"title\": \"{title}\",\n              \"resolved\": false,\n              \"affected\": [\"Persistent Universe\", \"Arena Commander\"]\n            }}\n"
        )
    }

    #[test]
    fn reads_the_page() {
        let report = Report::parse(&page("operational", "")).unwrap();
        let names: Vec<_> = report.services.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(
            names,
            ["Platform", "Persistent Universe", "Arena Commander"]
        );
        assert!(
            report
                .services
                .iter()
                .all(|s| s.level == Level::Operational)
        );
        assert!(report.issues.is_empty());
    }

    #[test]
    fn knows_the_levels() {
        for (word, level) in [
            ("maintenance", Level::Maintenance),
            ("degraded", Level::Degraded),
            ("partial", Level::Partial),
            ("major", Level::Major),
            ("down", Level::Major),
            ("something new", Level::Unknown),
        ] {
            let report = Report::parse(&page(word, "")).unwrap();
            assert_eq!(report.services[1].level, level, "{word}");
        }
    }

    #[test]
    fn an_incident_counts_once_and_may_contain_quotes() {
        for title in ["Live Services Disruption", r#"Error "30k" on C:\live"#] {
            let report = Report::parse(&page("major", &issue(title))).unwrap();
            assert_eq!(report.issues, [title]);
            assert_eq!(report.services[2].level, Level::Major);
        }
    }

    #[test]
    fn refuses_other_answers() {
        for text in ["", "<html></html>", "{}", r#"{"systems": []}"#] {
            assert!(Report::parse(text).is_err(), "{text}");
        }
    }
}
