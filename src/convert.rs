//! Current conversion utilities for DAC7750/DAC8750
//!
//! This module provides functions to convert between DAC codes and actual
//! current output values in milliamps.

use crate::error::Error;
use crate::registers::{DacVariant, OutputRange};

/// Current range specification in milliamps
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurrentRange {
    /// Minimum current in mA
    pub min_ma: f32,
    /// Maximum current in mA
    pub max_ma: f32,
}

impl CurrentRange {
    /// Get the current range for a given output range configuration
    pub const fn from_output_range(range: OutputRange) -> Self {
        match range {
            OutputRange::FourTo20mA => Self {
                min_ma: 4.0,
                max_ma: 20.0,
            },
            OutputRange::ZeroTo20mA => Self {
                min_ma: 0.0,
                max_ma: 20.0,
            },
            OutputRange::ZeroTo24mA => Self {
                min_ma: 0.0,
                max_ma: 24.0,
            },
            OutputRange::PlusMinus20mA => Self {
                min_ma: -20.0,
                max_ma: 20.0,
            },
            OutputRange::PlusMinus24mA => Self {
                min_ma: -24.0,
                max_ma: 24.0,
            },
            OutputRange::ThreeSevenFiveTo21mA => Self {
                min_ma: 3.75,
                max_ma: 21.0,
            },
        }
    }

    /// Get the span of the current range
    pub const fn span(&self) -> f32 {
        self.max_ma - self.min_ma
    }
}

/// Convert a DAC code to milliamps
///
/// # Arguments
///
/// * `code` - DAC code (0 to max_value for the variant)
/// * `range` - Output current range configuration
/// * `variant` - DAC variant (determines resolution)
///
/// # Returns
///
/// Current output in milliamps
///
/// # Example
///
/// ```
/// use dacx750::convert::{dac_code_to_milliamps};
/// use dacx750::{DacVariant, OutputRange};
///
/// // For DAC8750 with 4-20mA range:
/// // Mid-scale (0x8000) should give 12mA
/// let current = dac_code_to_milliamps(0x8000, OutputRange::FourTo20mA, DacVariant::Dac8750);
/// assert!((current - 12.0).abs() < 0.01);
/// ```
pub fn dac_code_to_milliamps(code: u16, range: OutputRange, variant: DacVariant) -> f32 {
    let max_code = variant.max_value() as f32;
    let normalized = code as f32 / max_code;

    let current_range = CurrentRange::from_output_range(range);
    current_range.min_ma + (normalized * current_range.span())
}

/// Convert milliamps to a DAC code
///
/// # Arguments
///
/// * `milliamps` - Desired current output in mA
/// * `range` - Output current range configuration
/// * `variant` - DAC variant (determines resolution)
///
/// # Returns
///
/// DAC code to achieve the desired current, or Error::InvalidValue if out of range
///
/// # Example
///
/// ```
/// use dacx750::convert::milliamps_to_dac_code;
/// use dacx750::{DacVariant, OutputRange, Error};
///
/// // For 4-20mA range, 12mA should be approximately mid-scale
/// let code: Result<u16, Error<()>> = milliamps_to_dac_code(12.0, OutputRange::FourTo20mA, DacVariant::Dac8750);
/// assert_eq!(code.unwrap(), 0x8000);
/// ```
pub fn milliamps_to_dac_code<E>(
    milliamps: f32,
    range: OutputRange,
    variant: DacVariant,
) -> Result<u16, Error<E>> {
    let current_range = CurrentRange::from_output_range(range);

    // Validate range
    if milliamps < current_range.min_ma || milliamps > current_range.max_ma {
        return Err(Error::InvalidValue);
    }

    let normalized = (milliamps - current_range.min_ma) / current_range.span();
    let max_code = variant.max_value() as f32;
    let code = libm::roundf(normalized * max_code) as u16;

    // Clamp to valid range
    Ok(code.min(variant.max_value()))
}

/// Convert a percentage (0.0-100.0) to DAC code for a given range
///
/// This is useful for ranges like 4-20mA where 0% = 4mA and 100% = 20mA
///
/// # Example
///
/// ```
/// use dacx750::convert::percent_to_dac_code;
/// use dacx750::{DacVariant, OutputRange, Error};
///
/// // For 4-20mA: 0% should give minimum output (4mA)
/// let code: Result<u16, Error<()>> = percent_to_dac_code(0.0, OutputRange::FourTo20mA, DacVariant::Dac8750);
/// assert_eq!(code.unwrap(), 0);
///
/// // 100% should give maximum output (20mA)
/// let code: Result<u16, Error<()>> = percent_to_dac_code(100.0, OutputRange::FourTo20mA, DacVariant::Dac8750);
/// assert_eq!(code.unwrap(), 0xFFFF);
/// ```
pub fn percent_to_dac_code<E>(
    percentage: f32,
    _range: OutputRange,
    variant: DacVariant,
) -> Result<u16, Error<E>> {
    if !(0.0..=100.0).contains(&percentage) {
        return Err(Error::InvalidValue);
    }

    let max_code = variant.max_value() as f32;
    let code = libm::roundf(percentage / 100.0 * max_code) as u16;

    Ok(code.min(variant.max_value()))
}

/// Convert DAC code to percentage (0.0-100.0)
///
/// # Example
///
/// ```
/// use dacx750::convert::dac_code_to_percent;
/// use dacx750::DacVariant;
///
/// let percent = dac_code_to_percent(0x8000, DacVariant::Dac8750);
/// assert!((percent - 50.0).abs() < 0.1);
/// ```
pub fn dac_code_to_percent(code: u16, variant: DacVariant) -> f32 {
    let max_code = variant.max_value() as f32;
    (code as f32 / max_code) * 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_current_range_4_20ma() {
        let range = CurrentRange::from_output_range(OutputRange::FourTo20mA);
        assert_eq!(range.min_ma, 4.0);
        assert_eq!(range.max_ma, 20.0);
        assert_eq!(range.span(), 16.0);
    }

    #[test]
    fn test_dac_code_to_milliamps_dac8750() {
        // Test 4-20mA range with DAC8750
        let range = OutputRange::FourTo20mA;
        let variant = DacVariant::Dac8750;

        // Minimum code (0) should give 4mA
        let current = dac_code_to_milliamps(0, range, variant);
        assert!((current - 4.0).abs() < 0.01);

        // Mid-scale should give 12mA
        let current = dac_code_to_milliamps(0x8000, range, variant);
        assert!((current - 12.0).abs() < 0.01);

        // Maximum code should give 20mA
        let current = dac_code_to_milliamps(0xFFFF, range, variant);
        assert!((current - 20.0).abs() < 0.01);
    }

    #[test]
    fn test_dac_code_to_milliamps_dac7750() {
        // Test with 12-bit DAC
        let range = OutputRange::ZeroTo20mA;
        let variant = DacVariant::Dac7750;

        let current = dac_code_to_milliamps(0, range, variant);
        assert!((current - 0.0).abs() < 0.01);

        let current = dac_code_to_milliamps(0x0FFF, range, variant);
        assert!((current - 20.0).abs() < 0.01);
    }

    #[test]
    fn test_milliamps_to_dac_code() {
        let range = OutputRange::FourTo20mA;
        let variant = DacVariant::Dac8750;

        // Test 4mA (minimum)
        let code: Result<u16, Error<()>> = milliamps_to_dac_code(4.0, range, variant);
        assert_eq!(code.unwrap(), 0);

        // Test 12mA (mid-scale)
        let code: Result<u16, Error<()>> = milliamps_to_dac_code(12.0, range, variant);
        assert_eq!(code.unwrap(), 0x8000);

        // Test 20mA (maximum)
        let code: Result<u16, Error<()>> = milliamps_to_dac_code(20.0, range, variant);
        assert_eq!(code.unwrap(), 0xFFFF);
    }

    #[test]
    fn test_milliamps_to_dac_code_out_of_range() {
        let range = OutputRange::FourTo20mA;
        let variant = DacVariant::Dac8750;

        // Test below minimum
        let code: Result<u16, Error<()>> = milliamps_to_dac_code(3.0, range, variant);
        assert!(code.is_err());

        // Test above maximum
        let code: Result<u16, Error<()>> = milliamps_to_dac_code(21.0, range, variant);
        assert!(code.is_err());
    }

    #[test]
    fn test_bipolar_range() {
        let range = OutputRange::PlusMinus20mA;
        let variant = DacVariant::Dac8750;

        // Test -20mA (minimum)
        let current = dac_code_to_milliamps(0, range, variant);
        assert!((current - (-20.0)).abs() < 0.01);

        // Test 0mA (mid-scale)
        let current = dac_code_to_milliamps(0x8000, range, variant);
        assert!((current - 0.0).abs() < 0.01);

        // Test +20mA (maximum)
        let current = dac_code_to_milliamps(0xFFFF, range, variant);
        assert!((current - 20.0).abs() < 0.01);
    }

    #[test]
    fn test_percent_conversions() {
        let variant = DacVariant::Dac8750;

        // 0% should be code 0
        let code: Result<u16, Error<()>> = percent_to_dac_code(0.0, OutputRange::FourTo20mA, variant);
        assert_eq!(code.unwrap(), 0);

        // 50% should be mid-scale
        let code: Result<u16, Error<()>> = percent_to_dac_code(50.0, OutputRange::FourTo20mA, variant);
        assert_eq!(code.unwrap(), 0x8000);

        // 100% should be max
        let code: Result<u16, Error<()>> = percent_to_dac_code(100.0, OutputRange::FourTo20mA, variant);
        assert_eq!(code.unwrap(), 0xFFFF);

        // Test reverse conversion
        let percent = dac_code_to_percent(0x8000, variant);
        assert!((percent - 50.0).abs() < 0.1);
    }

    #[test]
    fn test_roundtrip_conversion() {
        let range = OutputRange::ZeroTo24mA;
        let variant = DacVariant::Dac8750;

        // Test round-trip conversion
        let original_ma = 15.5;
        let code: Result<u16, Error<()>> = milliamps_to_dac_code(original_ma, range, variant);
        let code = code.unwrap();
        let converted_ma = dac_code_to_milliamps(code, range, variant);

        // Should be within 0.01mA due to rounding
        assert!((converted_ma - original_ma).abs() < 0.01);
    }
}
