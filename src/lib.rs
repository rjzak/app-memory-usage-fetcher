// SPDX-License-Identifier: Apache-2.0

#![doc = include_str!("../readme.md")]
#![deny(clippy::all)]
#![deny(clippy::cargo)]
#![deny(clippy::pedantic)]
#![allow(clippy::doc_markdown)] // Clippy has issues with some names in the OS list
#![deny(missing_docs)]

use std::num::NonZeroU64;

extern "C" {
    fn getMemoryUsage() -> i64;
}

const KILOBYTE: f64 = 1024.0f64;
const MEGABYTE: f64 = 1024.0f64 * 1024.0f64;
const GIGABYTE: f64 = 1024.0f64 * 1024.0f64 * 1024.0f64;
const TERABYTE: f64 = 1024.0f64 * 1024.0f64 * 1024.0f64 * 1024.0f64;

/// Application memory usage in bytes
///
/// Returns `None` if the operating system is not supported.
///
/// ```
///  if let Some(bytes) = app_memory_usage_fetcher::get_memory_usage_bytes() {
///      println!("Memory usage: {} bytes", bytes.get());
///  }
/// ```
#[inline]
#[must_use]
pub fn get_memory_usage_bytes() -> Option<NonZeroU64> {
    let bytes = unsafe { getMemoryUsage() };
    if bytes <= 0 {
        None
    } else {
        NonZeroU64::new(bytes.cast_unsigned())
    }
}

/// Application memory usage in kilobytes (KiB)
///
/// ```
/// if let Some(kb) = app_memory_usage_fetcher::get_memory_usage_kbytes() {
///     println!("Memory usage: {} KiB", kb);
/// }
/// ```
#[inline]
#[must_use]
pub fn get_memory_usage_kbytes() -> Option<f64> {
    #[allow(clippy::cast_precision_loss)]
    get_memory_usage_bytes().map(|m| m.get() as f64 / KILOBYTE)
}

/// Application memory usage in megabytes (MiB)
///
/// ```
/// if let Some(mb) = app_memory_usage_fetcher::get_memory_usage_mbytes() {
///     println!("Memory usage: {} MiB", mb);
/// }
/// ```
#[inline]
#[must_use]
pub fn get_memory_usage_mbytes() -> Option<f64> {
    #[allow(clippy::cast_precision_loss)]
    get_memory_usage_bytes().map(|m| m.get() as f64 / MEGABYTE)
}

/// Application memory usage in gigabytes (GiB)
///
/// ```
/// if let Some(gb) = app_memory_usage_fetcher::get_memory_usage_gbytes() {
///     println!("Memory usage: {} GiB", gb);
/// }
/// ```
#[inline]
#[must_use]
pub fn get_memory_usage_gbytes() -> Option<f64> {
    #[allow(clippy::cast_precision_loss)]
    get_memory_usage_bytes().map(|m| m.get() as f64 / GIGABYTE)
}

/// Application memory usage in terabytes (TiB)
///
/// ```
/// if let Some(tb) = app_memory_usage_fetcher::get_memory_usage_tbytes() {
///     println!("Memory usage: {} TiB", tb);
/// }
/// ```
#[inline]
#[must_use]
pub fn get_memory_usage_tbytes() -> Option<f64> {
    #[allow(clippy::cast_precision_loss)]
    get_memory_usage_bytes().map(|m| m.get() as f64 / TERABYTE)
}

/// Application memory usage with unit
///
/// ```
/// if let Some(usage) = app_memory_usage_fetcher::get_memory_usage_string() {
///     println!("Memory usage: {usage}");
/// }
/// ```
#[inline]
#[must_use]
pub fn get_memory_usage_string() -> Option<String> {
    get_memory_usage_bytes().map(|bytes| format_bytes(bytes.get()))
}

/// Format a byte count using the largest binary unit that keeps the value at least 1.
#[inline]
fn format_bytes(bytes: u64) -> String {
    const KIB: u64 = 1 << 10;
    const MIB: u64 = 1 << 20;
    const GIB: u64 = 1 << 30;
    const TIB: u64 = 1 << 40;

    // Choose the unit with exact integer comparisons; only the displayed value uses floats.
    let (divisor, unit) = match bytes {
        0..KIB => return format!("{bytes} bytes"),
        KIB..MIB => (KILOBYTE, "KiB"),
        MIB..GIB => (MEGABYTE, "MiB"),
        GIB..TIB => (GIGABYTE, "GiB"),
        _ => (TERABYTE, "TiB"),
    };
    #[allow(clippy::cast_precision_loss)]
    let value = bytes as f64 / divisor;
    format!("{value:.2} {unit}")
}

#[cfg(test)]
mod tests {
    use super::format_bytes;

    #[test]
    fn bytes_are_whole_numbers() {
        assert_eq!(format_bytes(0), "0 bytes");
        assert_eq!(format_bytes(1), "1 bytes");
        assert_eq!(format_bytes(1023), "1023 bytes");
    }

    #[test]
    fn unit_boundaries_switch_at_exact_powers_of_1024() {
        assert_eq!(format_bytes(1 << 10), "1.00 KiB");
        assert_eq!(format_bytes((1 << 20) - 1), "1024.00 KiB");
        assert_eq!(format_bytes(1 << 20), "1.00 MiB");
        assert_eq!(format_bytes(1 << 30), "1.00 GiB");
        assert_eq!(format_bytes(1 << 40), "1.00 TiB");
        assert_eq!(format_bytes(1536), "1.50 KiB");
    }

    #[test]
    fn huge_values_stay_in_tib() {
        assert_eq!(format_bytes(1 << 50), "1024.00 TiB");
        assert!(format_bytes(u64::MAX).ends_with(" TiB"));
    }
}
