//! Display units. The game sends SI units (m/s, °C); the field catalog shows speed in km/h like
//! the in-game HUD. These settings convert speed and temperatures for the player's taste.
//!
//! Conversion happens on the finished readings, so warning levels still come from the catalog's
//! limits in its own units.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::snapshot::Reading;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpeedUnit {
    /// Kilometres per hour, like the in-game HUD.
    #[default]
    Kmh,
    /// Miles per hour.
    Mph,
    /// Metres per second, what the game sends.
    Ms,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TemperatureUnit {
    #[default]
    Celsius,
    Fahrenheit,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Units {
    pub speed: SpeedUnit,
    pub temperature: TemperatureUnit,
}

/// Catalog fields in km/h.
const SPEED_FIELDS: &[&str] = &["speed"];
/// Catalog fields in °C.
const TEMPERATURE_FIELDS: &[&str] = &["ext_temp", "body_temp"];

const KM_PER_MILE: f64 = 1.609_344;

/// A conversion from catalog units and the unit text after the number.
type Conversion = (fn(f64) -> f64, &'static str);

impl Units {
    /// Converts the readings that depend on the units. Readings without a number (sentinels such
    /// as `—`) keep their text.
    pub fn apply(&self, fields: &mut BTreeMap<&'static str, Reading>) {
        let speed: Option<Conversion> = match self.speed {
            SpeedUnit::Kmh => None,
            SpeedUnit::Mph => Some((|v| v / KM_PER_MILE, " mph")),
            SpeedUnit::Ms => Some((|v| v / 3.6, " m/s")),
        };
        if let Some((convert, suffix)) = speed {
            for id in SPEED_FIELDS {
                convert_reading(fields, id, convert, suffix);
            }
        }
        if self.temperature == TemperatureUnit::Fahrenheit {
            for id in TEMPERATURE_FIELDS {
                convert_reading(fields, id, |c| c * 9.0 / 5.0 + 32.0, "°F");
            }
        }
    }
}

fn convert_reading(
    fields: &mut BTreeMap<&'static str, Reading>,
    id: &str,
    convert: fn(f64) -> f64,
    suffix: &str,
) {
    let Some(reading) = fields.get_mut(id) else {
        return;
    };
    let Some(value) = reading.value else {
        return;
    };
    let precision = sc_field_catalog::field(id)
        .and_then(|d| d.precision)
        .map_or(1, usize::from);
    let converted = convert(value);
    reading.value = Some(converted);
    reading.max = reading.max.map(convert);
    reading.text = format!("{converted:.precision$}{suffix}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reading(text: &str, value: Option<f64>) -> Reading {
        Reading {
            text: text.to_owned(),
            value,
            max: None,
            on: None,
            level: Some("warning"),
            state: None,
        }
    }

    #[test]
    fn default_keeps_the_catalog_text() {
        let mut fields = BTreeMap::from([("speed", reading("100.0 km/h", Some(100.0)))]);
        Units::default().apply(&mut fields);
        assert_eq!(fields["speed"].text, "100.0 km/h");
    }

    #[test]
    fn converts_speed_and_temperature() {
        let mut fields = BTreeMap::from([
            ("speed", reading("160.9 km/h", Some(160.934_4))),
            ("ext_temp", reading("21.0°C", Some(21.0))),
            ("body_temp", reading("37.0°", Some(37.0))),
        ]);
        Units {
            speed: SpeedUnit::Mph,
            temperature: TemperatureUnit::Fahrenheit,
        }
        .apply(&mut fields);
        assert_eq!(fields["speed"].text, "100.0 mph");
        assert_eq!(fields["ext_temp"].text, "69.8°F");
        assert_eq!(fields["body_temp"].text, "98.6°F");
        assert_eq!(
            fields["speed"].level,
            Some("warning"),
            "levels stay as the catalog set them"
        );

        let mut fields = BTreeMap::from([("speed", reading("36.0 km/h", Some(36.0)))]);
        Units {
            speed: SpeedUnit::Ms,
            ..Units::default()
        }
        .apply(&mut fields);
        assert_eq!(fields["speed"].text, "10.0 m/s");
    }

    #[test]
    fn sentinels_stay() {
        let mut fields = BTreeMap::from([("speed", reading("—", None))]);
        Units {
            speed: SpeedUnit::Mph,
            ..Units::default()
        }
        .apply(&mut fields);
        assert_eq!(fields["speed"].text, "—");
    }
}
