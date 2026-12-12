//! Library for calculating Rokuyo (Six Days)
//!
//! Rokuyo is a calendar system from China that is widely used in Japan.
//! It consists of six types: Sensho, Tomobiki, Senbu, Butsumetsu, Taian, and Shakku,
//! calculated from the lunar month and day.
//!
//! # Example
//!
//! ```
//! use taian::{calculate_rokuyo, Rokuyo};
//! use chrono::NaiveDate;
//!
//! let date = NaiveDate::from_ymd_opt(2026, 2, 17).unwrap();
//! if let Some(rokuyo) = calculate_rokuyo(date) {
//!     println!("Rokuyo: {}", rokuyo);
//! }
//! ```

use chrono::{Datelike, NaiveDate};
use lunar_lite::{SolarDate, solar_to_lunar};

/// Types of Rokuyo
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rokuyo {
    /// Taian - Lucky throughout the day
    Taian,
    /// Shakku - Lucky only at noon, unlucky at other times
    Shakku,
    /// Sensho - Lucky in the morning, unlucky in the afternoon
    Sensho,
    /// Tomobiki - Lucky in the morning and evening, unlucky at noon. Day to avoid funerals
    Tomobiki,
    /// Senbu - Unlucky in the morning, lucky in the afternoon
    Senbu,
    /// Butsumetsu - Unlucky throughout the day
    Butsumetsu,
}

impl Rokuyo {
    /// Create Rokuyo from index (0-5)
    fn from_index(index: u32) -> Self {
        match index % 6 {
            0 => Rokuyo::Sensho,     // Sensho
            1 => Rokuyo::Tomobiki,   // Tomobiki
            2 => Rokuyo::Senbu,      // Senbu
            3 => Rokuyo::Butsumetsu, // Butsumetsu
            4 => Rokuyo::Taian,      // Taian
            5 => Rokuyo::Shakku,     // Shakku
            _ => unreachable!(),
        }
    }

    /// Convert Rokuyo to string representation
    pub fn as_str(&self) -> &str {
        match self {
            Rokuyo::Taian => "大安",
            Rokuyo::Shakku => "赤口",
            Rokuyo::Sensho => "先勝",
            Rokuyo::Tomobiki => "友引",
            Rokuyo::Senbu => "先負",
            Rokuyo::Butsumetsu => "仏滅",
        }
    }
}

impl std::fmt::Display for Rokuyo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Calculate the Rokuyo for the specified date
///
/// # Arguments
///
/// * `date` - The date to calculate Rokuyo for
///
/// # Returns
///
/// * `Some(Rokuyo)` - When calculation succeeds
/// * `None` - When calculation fails (e.g., date out of range)
///
/// # Example
///
/// ```
/// use taian::calculate_rokuyo;
/// use chrono::NaiveDate;
///
/// let date = NaiveDate::from_ymd_opt(2026, 2, 17).unwrap();
/// let rokuyo = calculate_rokuyo(date);
/// assert!(rokuyo.is_some());
/// ```
pub fn calculate_rokuyo(date: NaiveDate) -> Option<Rokuyo> {
    // Convert to the lunar calendar
    let solar_date = SolarDate {
        year: date.year(),
        month: date.month() as u8,
        day: date.day() as u8,
    };
    let lunar_date = solar_to_lunar(solar_date).ok()?;

    // Get lunar month and day
    let lunar_month = u32::from(lunar_date.month);
    let lunar_day = u32::from(lunar_date.day);

    // Calculate Rokuyo
    // First day of each month: Jan→Sensho, Feb→Tomobiki, Mar→Senbu, Apr→Butsumetsu, May→Taian, Jun→Shakku
    // Then in order: Sensho→Tomobiki→Senbu→Butsumetsu→Taian→Shakku
    let index = (lunar_month + lunar_day - 2) % 6;
    Some(Rokuyo::from_index(index))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lunar_new_year_2026() {
        // February 17, 2026 is Lunar New Year (1st day of 1st lunar month), so it's Sensho
        let date = NaiveDate::from_ymd_opt(2026, 2, 17).unwrap();
        let rokuyo = calculate_rokuyo(date);
        assert_eq!(rokuyo, Some(Rokuyo::Sensho));
    }

    #[test]
    fn test_first_day_of_eighth_month_2089() {
        // September 4, 2089 is the 1st day of the 8th lunar month (Hong Kong
        // Observatory), so it's Tomobiki
        let date = NaiveDate::from_ymd_opt(2089, 9, 4).unwrap();
        let rokuyo = calculate_rokuyo(date);
        assert_eq!(rokuyo, Some(Rokuyo::Tomobiki));
    }

    #[test]
    fn test_lunar_new_year_2025() {
        // January 29, 2025 is Lunar New Year (1st day of 1st lunar month), so it's Sensho
        let date = NaiveDate::from_ymd_opt(2025, 1, 29).unwrap();
        let rokuyo = calculate_rokuyo(date);
        assert_eq!(rokuyo, Some(Rokuyo::Sensho));
    }

    #[test]
    fn test_rokuyo_display() {
        assert_eq!(Rokuyo::Taian.to_string(), "大安");
        assert_eq!(Rokuyo::Shakku.to_string(), "赤口");
        assert_eq!(Rokuyo::Sensho.to_string(), "先勝");
        assert_eq!(Rokuyo::Tomobiki.to_string(), "友引");
        assert_eq!(Rokuyo::Senbu.to_string(), "先負");
        assert_eq!(Rokuyo::Butsumetsu.to_string(), "仏滅");
    }
}
