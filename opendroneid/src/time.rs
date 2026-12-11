//! Conversion of the Auth and System timestamps to and from `chrono` and `jiff` times.

use crate::error::Error;

/// Number of seconds from 1970-01-01 to 2019-01-01, the epoch of the Auth and System timestamps.
const ODID_EPOCH_OFFSET: i64 = 1546300800;

/// Converts seconds since the Unix epoch to seconds since 2019-01-01 00:00:00 UTC.
///
/// Returns an error, which shows `time`, for a time before 2019 or after the range of a `u32`.
fn unix_to_odid_epoch(unix_seconds: i64, time: impl FnOnce() -> String) -> Result<u32, Error> {
    u32::try_from(unix_seconds - ODID_EPOCH_OFFSET).map_err(|_| Error::InvalidValue {
        field: "timestamp",
        value: time(),
    })
}

/// Converts seconds since 2019-01-01 00:00:00 UTC to seconds since the Unix epoch.
fn odid_epoch_to_unix(seconds: u32) -> i64 {
    i64::from(seconds) + ODID_EPOCH_OFFSET
}

/// Returns the error for `seconds` since 2019-01-01 00:00:00 UTC that the time library cannot
/// represent.
fn out_of_range(seconds: u32) -> Error {
    Error::InvalidValue {
        field: "timestamp",
        value: seconds.to_string(),
    }
}

/// Converts seconds since 2019-01-01 00:00:00 UTC, the timestamp of an [`AuthPage::First`](crate::AuthPage::First) and of
/// a [`System`](crate::System) message, to a `chrono::DateTime<Utc>`.
///
/// Returns an error if `chrono` cannot represent the time, which does not happen for any `u32`.
#[cfg(feature = "chrono")]
pub fn chrono_from_odid_epoch(seconds: u32) -> Result<chrono::DateTime<chrono::Utc>, Error> {
    chrono::DateTime::from_timestamp(odid_epoch_to_unix(seconds), 0)
        .ok_or_else(|| out_of_range(seconds))
}

/// Converts a `chrono::DateTime<Utc>` to whole seconds since 2019-01-01 00:00:00 UTC, the timestamp
/// of an [`AuthPage::First`](crate::AuthPage::First) and of a [`System`](crate::System) message.
///
/// Returns an error for a time before 2019 or after the range of a `u32`.
#[cfg(feature = "chrono")]
pub fn chrono_to_odid_epoch(time: chrono::DateTime<chrono::Utc>) -> Result<u32, Error> {
    unix_to_odid_epoch(time.timestamp(), || time.to_rfc3339())
}

/// Converts seconds since 2019-01-01 00:00:00 UTC, the timestamp of an [`AuthPage::First`](crate::AuthPage::First) and of
/// a [`System`](crate::System) message, to a `jiff::Timestamp`.
///
/// Returns an error if `jiff` cannot represent the time, which does not happen for any `u32`.
#[cfg(feature = "jiff")]
pub fn jiff_from_odid_epoch(seconds: u32) -> Result<jiff::Timestamp, Error> {
    jiff::Timestamp::from_second(odid_epoch_to_unix(seconds)).map_err(|_| out_of_range(seconds))
}

/// Converts a `jiff::Timestamp` to whole seconds since 2019-01-01 00:00:00 UTC, the timestamp of
/// an [`AuthPage::First`](crate::AuthPage::First) and of a [`System`](crate::System) message.
///
/// Returns an error for a time before 2019 or after the range of a `u32`.
#[cfg(feature = "jiff")]
pub fn jiff_to_odid_epoch(time: jiff::Timestamp) -> Result<u32, Error> {
    unix_to_odid_epoch(time.as_second(), || time.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(feature = "chrono")]
    use crate::testing::*;

    #[cfg(feature = "chrono")]
    #[test]
    fn chrono_odid_epoch_conversions() {
        let time = utc("2026-11-10T15:00:00Z");
        let seconds = chrono_to_odid_epoch(time).unwrap();

        assert_eq!(chrono_from_odid_epoch(seconds).unwrap(), time);
        assert_eq!(
            chrono_from_odid_epoch(0).unwrap().to_rfc3339(),
            "2019-01-01T00:00:00+00:00"
        );
        assert!(chrono_to_odid_epoch(utc("2018-12-31T23:59:59Z")).is_err());
    }

    #[cfg(feature = "jiff")]
    #[test]
    fn jiff_odid_epoch_conversions() {
        let time = "2026-11-10T15:00:00Z".parse().unwrap();
        let seconds = jiff_to_odid_epoch(time).unwrap();

        assert_eq!(jiff_from_odid_epoch(seconds).unwrap(), time);
        assert_eq!(
            jiff_from_odid_epoch(0).unwrap().to_string(),
            "2019-01-01T00:00:00Z"
        );
        assert_eq!(
            jiff_to_odid_epoch("2019-01-01T00:00:00.9Z".parse().unwrap()).unwrap(),
            0
        );
        assert!(jiff_to_odid_epoch("2018-12-31T23:59:59Z".parse().unwrap()).is_err());
    }

    #[cfg(all(feature = "chrono", feature = "jiff"))]
    #[test]
    fn chrono_and_jiff_agree() {
        let seconds = chrono_to_odid_epoch(utc("2026-11-10T15:42:17.9Z")).unwrap();

        assert_eq!(
            jiff_to_odid_epoch("2026-11-10T15:42:17.9Z".parse().unwrap()).unwrap(),
            seconds
        );
    }
}
