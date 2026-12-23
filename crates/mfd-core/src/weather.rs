//! The weather on the standby screen, from <https://wttr.in>.
//!
//! Off until the user enters a place. Only that place is sent, never telemetry. This module holds
//! what needs no network: the check of the place, the parser and the units; the app fetches.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::units::{SpeedUnit, TemperatureUnit, Units};

/// The place to show the weather for. Empty: no weather, and no requests.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherConfig {
    pub location: String,
}

/// Checks and trims a place entered by the user. Empty is fine: it switches the weather off.
///
/// # Errors
/// A message for the user when wttr.in would not read the text as a place.
pub fn clean_location(text: &str) -> Result<String, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(String::new());
    }
    if text.chars().count() > 100 || text.chars().any(char::is_control) {
        return Err("a place has at most 100 characters".to_owned());
    }
    // wttr.in's special pages (`:help`, `moon`), domain lookups (`@host`) and searches (`~`).
    let lower = text.to_lowercase();
    let special = text.starts_with([':', '@', '~', '^'])
        || lower == "moon"
        || lower.starts_with("moon@")
        || !text.chars().any(char::is_alphanumeric);
    if special {
        return Err(format!("`{text}` is not a place"));
    }
    Ok(text.to_owned())
}

/// The address of the forecast for a place (as returned by [`clean_location`]).
#[must_use]
pub fn url(location: &str) -> String {
    use std::fmt::Write as _;
    let mut url = String::from("https://wttr.in/");
    for b in location.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b',') {
            url.push(char::from(b));
        } else {
            let _ = write!(url, "%{b:02X}");
        }
    }
    url.push_str("?format=j1");
    url
}

/// The weather in a few groups, so that the UI has an icon and a translation for each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Condition {
    Clear,
    PartlyCloudy,
    Cloudy,
    Fog,
    LightRain,
    Rain,
    Sleet,
    Snow,
    Thunder,
}

impl Condition {
    /// From the World Weather Online code that wttr.in passes on.
    fn from_code(code: i64) -> Self {
        match code {
            113 => Self::Clear,
            116 => Self::PartlyCloudy,
            143 | 248 | 260 => Self::Fog,
            176 | 263 | 266 | 293 | 296 | 353 => Self::LightRain,
            299 | 302 | 305 | 308 | 356 | 359 => Self::Rain,
            182 | 185 | 281 | 284 | 311 | 314 | 317 | 320 | 350 | 362 | 365 | 374 | 377 => {
                Self::Sleet
            }
            179 | 227 | 230 | 323 | 326 | 329 | 332 | 335 | 338 | 368 | 371 => Self::Snow,
            200 | 386 | 389 | 392 | 395 => Self::Thunder,
            _ => Self::Cloudy,
        }
    }
}

/// One day of the forecast, in °C.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Day {
    pub condition: Condition,
    pub max_c: f64,
    pub min_c: f64,
}

/// What wttr.in reported, in metric units.
#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    /// The place wttr.in found, with its country: a wrong match shows.
    pub place: String,
    pub condition: Condition,
    pub temp_c: f64,
    pub feels_c: f64,
    pub wind_kmh: f64,
    /// 16-point compass direction the wind comes from (`WSW`).
    pub wind_dir: String,
    pub humidity: f64,
    pub pressure_hpa: f64,
    pub precip_mm: f64,
    /// Local times `HH:MM`, for the sun or moon in the icon.
    pub sunrise: Option<String>,
    pub sunset: Option<String>,
    pub today: Day,
    pub tonight_c: f64,
    pub tonight: Condition,
    pub tomorrow: Day,
}

fn number(v: &Value, key: &str) -> Result<f64, String> {
    let field = &v[key];
    field
        .as_f64()
        .or_else(|| field.as_str()?.trim().parse().ok())
        .filter(|n: &f64| n.is_finite())
        .ok_or_else(|| format!("no `{key}` in the answer"))
}

fn condition(v: &Value) -> Result<Condition, String> {
    #[allow(clippy::cast_possible_truncation)]
    number(v, "weatherCode").map(|n| Condition::from_code(n as i64))
}

/// `08:16 AM` as `08:16`, `03:55 PM` as `15:55`.
fn clock24(text: &str) -> Option<String> {
    let (time, half) = text.trim().split_once(' ')?;
    let (h, m) = time.split_once(':')?;
    let (h, m): (u32, u32) = (h.parse().ok()?, m.parse().ok()?);
    if !(1..=12).contains(&h) || m > 59 {
        return None;
    }
    let h = h % 12
        + if half.eq_ignore_ascii_case("PM") {
            12
        } else {
            0
        };
    Some(format!("{h:02}:{m:02}"))
}

/// The forecast for the hour `time` (`0`, `300` … `2100`).
fn hour<'a>(day: &'a Value, time: &str) -> Result<&'a Value, String> {
    day["hourly"]
        .as_array()
        .and_then(|hours| hours.iter().find(|h| h["time"] == time))
        .ok_or_else(|| format!("no hour `{time}` in the answer"))
}

fn day(v: &Value) -> Result<Day, String> {
    Ok(Day {
        condition: condition(hour(v, "1200")?)?,
        max_c: number(v, "maxtempC")?,
        min_c: number(v, "mintempC")?,
    })
}

impl Report {
    /// Reads wttr.in's `format=j1`.
    ///
    /// # Errors
    /// What is missing from the answer.
    pub fn parse(text: &str) -> Result<Self, String> {
        let v: Value = serde_json::from_str(text).map_err(|e| format!("not JSON: {e}"))?;
        // Some versions of the service wrap the answer.
        let v = if v["data"].is_object() {
            &v["data"]
        } else {
            &v
        };
        let now = &v["current_condition"][0];
        let (today, tomorrow) = (&v["weather"][0], &v["weather"][1]);
        let area = &v["nearest_area"][0];
        let name = |key: &str| area[key][0]["value"].as_str().unwrap_or("").trim();
        let place = [name("areaName"), name("country")]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(", ");
        let sun = |key: &str| today["astronomy"][0][key].as_str().and_then(clock24);

        // Tonight: the coldest of the hours around midnight.
        let midnight = hour(tomorrow, "0")?;
        let mut tonight_c = number(midnight, "tempC")?;
        for h in [hour(today, "2100")?, hour(tomorrow, "300")?] {
            tonight_c = tonight_c.min(number(h, "tempC")?);
        }
        Ok(Self {
            place,
            condition: condition(now)?,
            temp_c: number(now, "temp_C")?,
            feels_c: number(now, "FeelsLikeC")?,
            wind_kmh: number(now, "windspeedKmph")?,
            wind_dir: now["winddir16Point"].as_str().unwrap_or("").to_owned(),
            humidity: number(now, "humidity")?,
            pressure_hpa: number(now, "pressure")?,
            precip_mm: number(now, "precipMM")?,
            sunrise: sun("sunrise"),
            sunset: sun("sunset"),
            today: day(today)?,
            tonight_c,
            tonight: condition(midnight)?,
            tomorrow: day(tomorrow)?,
        })
    }
}

/// Why there is no (newer) report.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WeatherError {
    /// wttr.in does not know the place.
    NotFound,
    /// No answer, or none that makes sense.
    Unavailable,
}

/// What the app knows about the weather at a place.
#[derive(Clone, Debug, Default)]
pub struct WeatherStatus {
    /// A request is on its way.
    pub loading: bool,
    /// The last good report, also while newer requests fail.
    pub report: Option<Report>,
    /// When `report` arrived, in seconds since 1970.
    pub updated: Option<u64>,
    /// The last request failed.
    pub error: Option<WeatherError>,
}

/// What the web server asks of the app's weather service. Each call returns at once; a request
/// runs in the background and shows in a later `get`.
pub trait WeatherSource: Send + Sync {
    /// The weather at a place; asks wttr.in if the last report is old.
    fn get(&self, location: &str) -> WeatherStatus;
    /// Asks again now, unless the last request was a moment ago.
    fn refresh(&self, location: &str) -> WeatherStatus;
}

#[derive(Serialize)]
struct DayView {
    condition: Condition,
    max: f64,
    min: f64,
}

#[derive(Serialize)]
struct NightView {
    condition: Condition,
    temp: f64,
}

/// A report in the units of the settings.
#[derive(Serialize)]
struct ReportView {
    place: String,
    condition: Condition,
    temp: f64,
    feels: f64,
    wind: f64,
    wind_unit: &'static str,
    wind_dir: String,
    humidity: f64,
    pressure: f64,
    precip: f64,
    sunrise: Option<String>,
    sunset: Option<String>,
    today: DayView,
    tonight: NightView,
    tomorrow: DayView,
}

/// `/api/weather`.
#[derive(Serialize)]
pub struct WeatherView {
    /// The place from the settings; empty: the weather is off.
    location: String,
    loading: bool,
    temp_unit: &'static str,
    updated: Option<u64>,
    error: Option<WeatherError>,
    report: Option<ReportView>,
}

impl WeatherView {
    #[must_use]
    pub fn new(location: String, status: WeatherStatus, units: Units) -> Self {
        let fahrenheit = units.temperature == TemperatureUnit::Fahrenheit;
        // Whole degrees, and never "-0".
        let temp = |c: f64| if fahrenheit { c * 9.0 / 5.0 + 32.0 } else { c }.round() + 0.0;
        let (wind_factor, wind_unit) = match units.speed {
            SpeedUnit::Kmh => (1.0, "km/h"),
            SpeedUnit::Mph => (1.0 / 1.609_344, "mph"),
            SpeedUnit::Ms => (1.0 / 3.6, "m/s"),
        };
        let day = |d: Day| DayView {
            condition: d.condition,
            max: temp(d.max_c),
            min: temp(d.min_c),
        };
        Self {
            location,
            loading: status.loading,
            temp_unit: if fahrenheit { "°F" } else { "°C" },
            updated: status.updated,
            error: status.error,
            report: status.report.map(|r| ReportView {
                condition: r.condition,
                temp: temp(r.temp_c),
                feels: temp(r.feels_c),
                wind: (r.wind_kmh * wind_factor).round(),
                wind_unit,
                wind_dir: r.wind_dir,
                humidity: r.humidity,
                pressure: r.pressure_hpa,
                precip: r.precip_mm,
                sunrise: r.sunrise,
                sunset: r.sunset,
                today: day(r.today),
                tonight: NightView {
                    condition: r.tonight,
                    temp: temp(r.tonight_c),
                },
                tomorrow: day(r.tomorrow),
                place: r.place,
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> String {
        let hours = |temps: [i32; 8], code: &str| {
            temps
                .iter()
                .enumerate()
                .map(|(i, t)| {
                    serde_json::json!({
                        "time": (i * 300).to_string(), "tempC": t.to_string(), "weatherCode": code,
                    })
                })
                .collect::<Vec<_>>()
        };
        serde_json::json!({
            "current_condition": [{
                "FeelsLikeC": "0", "humidity": "90", "precipMM": "0.2", "pressure": "1019",
                "temp_C": "3", "weatherCode": "122", "winddir16Point": "SSW", "windspeedKmph": "9",
            }],
            "nearest_area": [{
                "areaName": [{"value": "Berlin"}], "country": [{"value": "Germany"}],
            }],
            "weather": [
                {
                    "astronomy": [{"sunrise": "08:16 AM", "sunset": "03:55 PM"}],
                    "maxtempC": "5", "mintempC": "1",
                    "hourly": hours([2, 2, 1, 1, 2, 3, 4, 5], "176"),
                },
                {
                    "maxtempC": "9", "mintempC": "-3",
                    "hourly": hours([-1, -3, 7, 8, 8, 8, 7, 6], "113"),
                },
            ],
        })
        .to_string()
    }

    #[test]
    fn reads_an_answer() {
        let r = Report::parse(&sample()).unwrap();
        assert_eq!(r.place, "Berlin, Germany");
        assert_eq!(r.condition, Condition::Cloudy);
        assert_eq!((r.temp_c, r.feels_c, r.precip_mm), (3.0, 0.0, 0.2));
        assert_eq!(r.sunrise.as_deref(), Some("08:16"));
        assert_eq!(r.sunset.as_deref(), Some("15:55"));
        assert_eq!(r.today.condition, Condition::LightRain);
        assert_eq!((r.tonight, r.tonight_c), (Condition::Clear, -3.0));
        assert_eq!((r.tomorrow.max_c, r.tomorrow.min_c), (9.0, -3.0));
    }

    #[test]
    fn rejects_what_is_no_forecast() {
        assert!(Report::parse("location not found").is_err());
        assert!(Report::parse("{}").is_err());
        assert!(Report::parse(&sample().replace("temp_C", "x")).is_err());
    }

    #[test]
    fn midnight_and_noon() {
        assert_eq!(clock24("12:05 AM").as_deref(), Some("00:05"));
        assert_eq!(clock24("12:05 PM").as_deref(), Some("12:05"));
        assert_eq!(clock24("No sunrise"), None);
    }

    #[test]
    fn places() {
        assert_eq!(clean_location("  Bad Homburg ").unwrap(), "Bad Homburg");
        assert_eq!(clean_location(" ").unwrap(), "");
        for bad in [":help", "@example.com", "Moon", "~x", "..", "?"] {
            assert!(clean_location(bad).is_err(), "{bad}");
        }
        assert!(clean_location(&"a".repeat(101)).is_err());
        assert_eq!(
            url("Köln/a?b"),
            "https://wttr.in/K%C3%B6ln%2Fa%3Fb?format=j1"
        );
    }

    #[test]
    fn follows_the_units() {
        let status = WeatherStatus {
            report: Some(Report::parse(&sample()).unwrap()),
            ..WeatherStatus::default()
        };
        let units = Units {
            speed: SpeedUnit::Mph,
            temperature: TemperatureUnit::Fahrenheit,
        };
        let v = serde_json::to_value(WeatherView::new("Berlin".into(), status, units)).unwrap();
        assert_eq!(v["temp_unit"], "°F");
        assert_eq!(v["report"]["temp"], 37.0);
        assert_eq!(v["report"]["wind"], 6.0);
        assert_eq!(v["report"]["wind_unit"], "mph");
    }
}
