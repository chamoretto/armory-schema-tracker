const REFRESH_UTC_SECS: u64 = 17 * 60 * 60;
const DAY_SECS: u64 = 24 * 60 * 60;

/// Returns the system/browser wall clock in milliseconds since the Unix epoch.
pub(super) fn now_unix_millis() -> u64 {
    #[cfg(target_family = "wasm")]
    {
        js_sys::Date::now().max(0.0) as u64
    }
    #[cfg(not(target_family = "wasm"))]
    {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_millis() as u64)
            .unwrap_or(0)
    }
}

/// Seconds until the next daily 20:00 UTC+3 (MSK, 17:00 UTC) Arsenal refresh.
pub(super) fn remaining_secs(unix_secs: u64) -> u64 {
    let day_secs = unix_secs % DAY_SECS;
    if day_secs <= REFRESH_UTC_SECS {
        REFRESH_UTC_SECS - day_secs
    } else {
        DAY_SECS - day_secs + REFRESH_UTC_SECS
    }
}

pub(super) fn format_countdown(secs: u64) -> String {
    format!("{:02}:{:02}:{:02}", secs / 3600, (secs % 3600) / 60, secs % 60)
}

pub(super) fn millis_until_next_second(now_ms: u64) -> u64 {
    1000 - now_ms % 1000
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn countdown_targets_daily_msk_refresh() {
        let day = 24 * 60 * 60;
        assert_eq!(remaining_secs(0), 17 * 60 * 60);
        assert_eq!(remaining_secs(16 * 60 * 60 + 59 * 60 + 59), 1);
        assert_eq!(remaining_secs(17 * 60 * 60), 0);
        assert_eq!(remaining_secs(17 * 60 * 60 + 1), day - 1);
        assert_eq!(remaining_secs(day - 1), 17 * 60 * 60 + 1);
        assert_eq!(remaining_secs(day), 17 * 60 * 60);
    }

    #[test]
    fn countdown_formats_hours_minutes_seconds() {
        assert_eq!(format_countdown(0), "00:00:00");
        assert_eq!(format_countdown(1), "00:00:01");
        assert_eq!(format_countdown(59 * 60 + 59), "00:59:59");
        assert_eq!(format_countdown(17 * 60 * 60), "17:00:00");
        assert_eq!(format_countdown(24 * 60 * 60), "24:00:00");
    }

    #[test]
    fn tick_delay_aligns_to_next_second() {
        assert_eq!(millis_until_next_second(0), 1000);
        assert_eq!(millis_until_next_second(1), 999);
        assert_eq!(millis_until_next_second(999), 1);
        assert_eq!(millis_until_next_second(1000), 1000);
    }
}
