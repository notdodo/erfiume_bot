use jiff::Timestamp;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::UNKNOWN_THRESHOLD;

pub fn current_time_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

pub fn format_station_message(
    station_name: &str,
    value: Option<f64>,
    threshold_yellow: f64,
    threshold_orange: f64,
    threshold_red: f64,
    timestamp_millis: Option<i64>,
) -> String {
    let timestamp_formatted = timestamp_millis
        .and_then(|timestamp| {
            let timestamp_secs = timestamp / 1000;
            let datetime_in_tz = Timestamp::from_second(timestamp_secs)
                .ok()?
                .to_zoned_datetime(jiff::tz::get!("Europe/Rome"));
            Some(datetime_in_tz.strftime("%d-%m-%Y %H:%M").to_string())
        })
        .unwrap_or_else(|| "non disponibile".to_string());

    let value = value.unwrap_or(UNKNOWN_THRESHOLD);
    let thresholds_available = threshold_yellow != UNKNOWN_THRESHOLD
        && threshold_orange != UNKNOWN_THRESHOLD
        && threshold_red != UNKNOWN_THRESHOLD;

    let mut alarm = if thresholds_available {
        if value <= threshold_yellow {
            "🟢"
        } else if value > threshold_yellow && value <= threshold_orange {
            "🟡"
        } else if value >= threshold_orange && value <= threshold_red {
            "🟠"
        } else {
            "🔴"
        }
    } else {
        ""
    };

    let mut value_str = format!("{value:.2}");
    if value == UNKNOWN_THRESHOLD {
        value_str = "non disponibile".to_string();
        alarm = "";
    }

    let mut lines = Vec::with_capacity(6);
    lines.push(format!("Stazione: {}", station_name));
    lines.push(format!("Valore: {} {}", value_str, alarm));
    if threshold_yellow != UNKNOWN_THRESHOLD {
        let yellow_str = format_threshold(threshold_yellow);
        lines.push(format!("Soglia Gialla: {}", yellow_str));
    }
    if threshold_orange != UNKNOWN_THRESHOLD {
        let orange_str = format_threshold(threshold_orange);
        lines.push(format!("Soglia Arancione: {}", orange_str));
    }
    if threshold_red != UNKNOWN_THRESHOLD {
        let red_str = format_threshold(threshold_red);
        lines.push(format!("Soglia Rossa: {}", red_str));
    }
    lines.push(format!("Ultimo rilevamento: {}", timestamp_formatted));

    lines.join("\n")
}

fn format_threshold(value: f64) -> String {
    if value == UNKNOWN_THRESHOLD {
        "non disponibile".to_string()
    } else {
        format!("{value:.2}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_timestamp_in_rome_timezone() {
        // 2024-01-15 12:00:00 UTC -> 13:00 CET
        let msg = format_station_message("X", Some(1.0), 2.0, 3.0, 4.0, Some(1_705_320_000_000));
        assert!(
            msg.ends_with("Ultimo rilevamento: 15-01-2024 13:00"),
            "{msg}"
        );
        // 2024-07-15 12:00:00 UTC -> 14:00 CEST
        let msg = format_station_message("X", Some(1.0), 2.0, 3.0, 4.0, Some(1_721_044_800_000));
        assert!(
            msg.ends_with("Ultimo rilevamento: 15-07-2024 14:00"),
            "{msg}"
        );
        let msg = format_station_message("X", None, 2.0, 3.0, 4.0, None);
        assert!(
            msg.ends_with("Ultimo rilevamento: non disponibile"),
            "{msg}"
        );
    }
}
