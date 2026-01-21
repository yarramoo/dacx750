//! Configuration management for DAC7750/DAC8750
//!
//! This module tracks the device configuration state, enabling features like
//! current conversion and configuration queries.

use crate::registers::{DacVariant, OutputRange};

/// Device configuration state
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Config {
    /// DAC variant (12-bit or 16-bit)
    pub variant: DacVariant,
    /// Current output range (if configured)
    pub output_range: Option<OutputRange>,
    /// Reference selection (true = internal, false = external)
    pub internal_ref: bool,
    /// Output enable state
    pub output_enabled: bool,
    /// Over-current protection enabled
    pub overcurrent_protection: bool,
    /// Thermal alarm enabled
    pub thermal_alarm: bool,
    /// CRC checking enabled
    pub crc_enabled: bool,
    /// Watchdog timer enabled
    pub watchdog_enabled: bool,
    /// Last DAC code written (for readback)
    pub last_dac_code: Option<u16>,
}

impl Config {
    /// Create a new configuration with default values
    pub const fn new(variant: DacVariant) -> Self {
        Self {
            variant,
            output_range: None,
            internal_ref: true,
            output_enabled: false,
            overcurrent_protection: false,
            thermal_alarm: false,
            crc_enabled: false,
            watchdog_enabled: false,
            last_dac_code: None,
        }
    }

    /// Check if the device is fully configured
    pub const fn is_configured(&self) -> bool {
        self.output_range.is_some()
    }

    /// Get the current output range
    pub const fn output_range(&self) -> Option<OutputRange> {
        self.output_range
    }

    /// Set the output range
    pub fn set_output_range(&mut self, range: OutputRange) {
        self.output_range = Some(range);
    }

    /// Check if output is enabled
    pub const fn is_output_enabled(&self) -> bool {
        self.output_enabled
    }

    /// Get the last DAC code written
    pub const fn last_dac_code(&self) -> Option<u16> {
        self.last_dac_code
    }

    /// Update the last DAC code
    pub fn set_last_dac_code(&mut self, code: u16) {
        self.last_dac_code = Some(code);
    }

    /// Get the current output in milliamps (if available)
    ///
    /// Returns None if output range is not configured or no value has been set
    pub fn current_output_milliamps(&self) -> Option<f32> {
        use crate::convert::dac_code_to_milliamps;

        match (self.last_dac_code, self.output_range) {
            (Some(code), Some(range)) => Some(dac_code_to_milliamps(code, range, self.variant)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_new() {
        let config = Config::new(DacVariant::Dac8750);
        assert_eq!(config.variant, DacVariant::Dac8750);
        assert!(!config.is_configured());
        assert!(!config.is_output_enabled());
        assert_eq!(config.last_dac_code(), None);
    }

    #[test]
    fn test_config_set_range() {
        let mut config = Config::new(DacVariant::Dac8750);
        assert!(!config.is_configured());

        config.set_output_range(OutputRange::FourTo20mA);
        assert!(config.is_configured());
        assert_eq!(config.output_range(), Some(OutputRange::FourTo20mA));
    }

    #[test]
    fn test_config_current_output() {
        let mut config = Config::new(DacVariant::Dac8750);

        // No output available initially
        assert_eq!(config.current_output_milliamps(), None);

        // Set range and code
        config.set_output_range(OutputRange::FourTo20mA);
        config.set_last_dac_code(0x8000);

        // Should now return current
        let current = config.current_output_milliamps();
        assert!(current.is_some());
        assert!((current.unwrap() - 12.0).abs() < 0.01);
    }

    #[test]
    fn test_config_flags() {
        let mut config = Config::new(DacVariant::Dac7750);

        config.output_enabled = true;
        assert!(config.is_output_enabled());

        config.overcurrent_protection = true;
        assert!(config.overcurrent_protection);
    }
}
