//! Platform-agnostic Rust driver for DAC7750 and DAC8750
//!
//! This crate provides a driver for the Texas Instruments DAC7750 (12-bit) and
//! DAC8750 (16-bit) digital-to-analog converters with current output.
//!
//! These devices communicate via SPI and support multiple current output ranges
//! including 4-20mA, 0-20mA, and 0-24mA for industrial process control applications.
//!
//! # Example
//!
//! ```no_run
//! use dacx750::{Dacx750, DacVariant, OutputRange};
//! use embedded_hal::spi::SpiDevice;
//!
//! # fn example<SPI: SpiDevice>(spi: SPI) -> Result<(), dacx750::Error<SPI::Error>> {
//! // Create a DAC8750 instance
//! let mut dac = Dacx750::new(spi, DacVariant::Dac8750)?;
//!
//! // Configure for 4-20mA output with internal reference
//! dac.configure(OutputRange::FourTo20mA, true)?;
//!
//! // Set output to mid-scale (12mA for 4-20mA range)
//! dac.set_output(0x8000)?;
//!
//! // Enable output
//! dac.enable_output(true)?;
//! # Ok(())
//! # }
//! ```

#![no_std]
#![deny(missing_docs)]
#![deny(unsafe_code)]

pub mod config;
pub mod convert;
pub mod error;
pub mod registers;

pub use config::Config;
pub use error::Error;
pub use registers::{DacVariant, OutputRange, StatusRegister};

use embedded_hal::spi::SpiDevice;
use registers::{CommandFrame, ControlRegister, Register};

/// DAC7750/DAC8750 driver
pub struct Dacx750<SPI> {
    spi: SPI,
    control_reg: ControlRegister,
    config: Config,
}

impl<SPI, SpiError> Dacx750<SPI>
where
    SPI: SpiDevice<Error = SpiError>,
{
    /// Create a new DAC instance
    ///
    /// # Arguments
    ///
    /// * `spi` - SPI device instance (must manage chip select)
    /// * `variant` - DAC variant (DAC7750 or DAC8750)
    ///
    /// # Returns
    ///
    /// A new DAC instance in a reset state
    pub fn new(spi: SPI, variant: DacVariant) -> Result<Self, Error<SpiError>> {
        let mut dac = Self {
            spi,
            control_reg: ControlRegister::empty(),
            config: Config::new(variant),
        };

        // Perform a reset
        dac.reset()?;

        Ok(dac)
    }

    /// Release the SPI device
    pub fn release(self) -> SPI {
        self.spi
    }

    /// Get the DAC variant
    pub const fn variant(&self) -> DacVariant {
        self.config.variant
    }

    /// Get the current configuration
    pub const fn config(&self) -> &Config {
        &self.config
    }

    /// Get the current output range (if configured)
    pub const fn output_range(&self) -> Option<OutputRange> {
        self.config.output_range()
    }

    /// Check if output is enabled
    pub const fn is_output_enabled(&self) -> bool {
        self.config.is_output_enabled()
    }

    /// Reset the device to power-on defaults
    pub fn reset(&mut self) -> Result<(), Error<SpiError>> {
        let frame = CommandFrame::new(Register::Reset.addr(), 0x0001);
        self.write_frame(frame)?;
        self.control_reg = ControlRegister::empty();
        Ok(())
    }

    /// Configure the DAC output range and reference
    ///
    /// # Arguments
    ///
    /// * `range` - Output current range
    /// * `internal_ref` - true for internal reference, false for external
    pub fn configure(
        &mut self,
        range: OutputRange,
        internal_ref: bool,
    ) -> Result<(), Error<SpiError>> {
        // Clear range bits
        self.control_reg &= !ControlRegister::RANGE_MASK;
        // Set new range
        self.control_reg |= ControlRegister::from_bits_truncate(range.to_bits());

        // Set reference selection (REXT: 0 = internal, 1 = external)
        if internal_ref {
            self.control_reg &= !ControlRegister::REXT;
        } else {
            self.control_reg |= ControlRegister::REXT;
        }

        // Update config state
        self.config.set_output_range(range);
        self.config.internal_ref = internal_ref;

        self.write_control_register()
    }

    /// Enable or disable the DAC output
    ///
    /// # Arguments
    ///
    /// * `enable` - true to enable output, false to disable
    pub fn enable_output(&mut self, enable: bool) -> Result<(), Error<SpiError>> {
        if enable {
            self.control_reg |= ControlRegister::OUTEN;
        } else {
            self.control_reg &= !ControlRegister::OUTEN;
        }
        self.config.output_enabled = enable;
        self.write_control_register()
    }

    /// Enable or disable over-current protection
    pub fn enable_overcurrent_protection(&mut self, enable: bool) -> Result<(), Error<SpiError>> {
        if enable {
            self.control_reg |= ControlRegister::OUTEN_OC;
        } else {
            self.control_reg &= !ControlRegister::OUTEN_OC;
        }
        self.config.overcurrent_protection = enable;
        self.write_control_register()
    }

    /// Enable or disable thermal alarm
    pub fn enable_thermal_alarm(&mut self, enable: bool) -> Result<(), Error<SpiError>> {
        if enable {
            self.control_reg |= ControlRegister::THERM_EN;
        } else {
            self.control_reg &= !ControlRegister::THERM_EN;
        }
        self.config.thermal_alarm = enable;
        self.write_control_register()
    }

    /// Enable or disable CRC checking
    pub fn enable_crc(&mut self, enable: bool) -> Result<(), Error<SpiError>> {
        if enable {
            self.control_reg |= ControlRegister::CRC_EN;
        } else {
            self.control_reg &= !ControlRegister::CRC_EN;
        }
        self.config.crc_enabled = enable;
        self.write_control_register()
    }

    /// Enable or disable watchdog timer
    pub fn enable_watchdog(&mut self, enable: bool) -> Result<(), Error<SpiError>> {
        if enable {
            self.control_reg |= ControlRegister::WDT_EN;
        } else {
            self.control_reg &= !ControlRegister::WDT_EN;
        }
        self.config.watchdog_enabled = enable;
        self.write_control_register()
    }

    /// Set the DAC output value
    ///
    /// # Arguments
    ///
    /// * `value` - DAC code (0 to max_value for the variant)
    ///
    /// # Returns
    ///
    /// Error::InvalidValue if the value exceeds the maximum for this variant
    pub fn set_output(&mut self, value: u16) -> Result<(), Error<SpiError>> {
        if value > self.config.variant.max_value() {
            return Err(Error::InvalidValue);
        }

        let frame = CommandFrame::new(Register::DacData.addr(), value);
        self.write_frame(frame)?;

        // Track the last DAC code
        self.config.set_last_dac_code(value);

        Ok(())
    }

    /// Set the DAC output as a percentage (0.0 to 100.0)
    ///
    /// # Arguments
    ///
    /// * `percentage` - Output percentage (0.0 = min, 100.0 = max)
    ///
    /// # Returns
    ///
    /// Error::InvalidValue if percentage is outside 0.0-100.0 range
    pub fn set_output_percent(&mut self, percentage: f32) -> Result<(), Error<SpiError>> {
        if !(0.0..=100.0).contains(&percentage) {
            return Err(Error::InvalidValue);
        }

        let max = self.config.variant.max_value() as f32;
        let value = (percentage / 100.0 * max) as u16;
        self.set_output(value)
    }

    /// Set the DAC output in milliamps
    ///
    /// This method requires that the output range has been configured via `configure()`.
    ///
    /// # Arguments
    ///
    /// * `milliamps` - Desired current output in mA
    ///
    /// # Returns
    ///
    /// Error::InvalidRange if output range is not configured
    /// Error::InvalidValue if current is outside the configured range
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use dacx750::{Dacx750, DacVariant, OutputRange};
    /// # use embedded_hal::spi::SpiDevice;
    /// # fn example<SPI: SpiDevice>(spi: SPI) -> Result<(), dacx750::Error<SPI::Error>> {
    /// let mut dac = Dacx750::new(spi, DacVariant::Dac8750)?;
    /// dac.configure(OutputRange::FourTo20mA, true)?;
    ///
    /// // Set output to 12mA
    /// dac.set_output_milliamps(12.0)?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn set_output_milliamps(&mut self, milliamps: f32) -> Result<(), Error<SpiError>> {
        let range = self.config.output_range().ok_or(Error::InvalidRange)?;

        let code = convert::milliamps_to_dac_code(milliamps, range, self.config.variant)?;
        self.set_output(code)
    }

    /// Get the current output in milliamps (last set value)
    ///
    /// Returns None if no output has been set or output range is not configured
    pub fn get_output_milliamps(&self) -> Option<f32> {
        self.config.current_output_milliamps()
    }

    /// Get the last DAC code that was written
    pub const fn get_output_code(&self) -> Option<u16> {
        self.config.last_dac_code()
    }

    /// Read the status register
    pub fn read_status(&mut self) -> Result<StatusRegister, Error<SpiError>> {
        // Write a read command for the status register
        let status_frame = CommandFrame::new(Register::Status.addr(), 0x0000);
        let status_response = self.read_frame(status_frame)?;

        let status = StatusRegister::from_bits_truncate(status_response.data);
        Ok(status)
    }

    /// Check for device faults and return error if any are detected
    pub fn check_faults(&mut self) -> Result<(), Error<SpiError>> {
        let status = self.read_status()?;

        if status.contains(StatusRegister::IOUT_FAULT) {
            return Err(Error::OverCurrent);
        }
        if status.contains(StatusRegister::THERM_ALARM) {
            return Err(Error::ThermalAlarm);
        }
        if status.contains(StatusRegister::CRC_ERR) {
            return Err(Error::CrcError);
        }
        if status.contains(StatusRegister::WDT_ERR) {
            return Err(Error::WatchdogTimeout);
        }
        if status.contains(StatusRegister::REF_FAULT) {
            return Err(Error::ReferenceFault);
        }

        Ok(())
    }

    /// Read the current control register value from the device
    pub fn read_control_register(&mut self) -> Result<ControlRegister, Error<SpiError>> {
        let frame = CommandFrame::new(Register::ReadControl.addr(), 0x0000);
        let response = self.read_frame(frame)?;
        let control = ControlRegister::from_bits_truncate(response.data);
        Ok(control)
    }

    /// Write the current control register value to the device
    fn write_control_register(&mut self) -> Result<(), Error<SpiError>> {
        let frame = CommandFrame::new(Register::WriteControl.addr(), self.control_reg.bits());
        self.write_frame(frame)
    }

    /// Write a command frame to the device
    fn write_frame(&mut self, frame: CommandFrame) -> Result<(), Error<SpiError>> {
        let bytes = frame.encode();
        self.spi.write(&bytes)?;
        Ok(())
    }

    /// Read a response frame from the device
    fn read_frame(&mut self, frame: CommandFrame) -> Result<CommandFrame, Error<SpiError>> {
        let tx_bytes = frame.encode();
        let mut rx_bytes = [0u8; 3];
        self.spi.transfer(&mut rx_bytes, &tx_bytes)?;
        Ok(CommandFrame::decode(rx_bytes))
    }
}

/// Builder pattern for configuring a DAC instance
pub struct Dacx750Builder<SPI> {
    spi: SPI,
    variant: DacVariant,
    range: Option<OutputRange>,
    internal_ref: bool,
    enable_output: bool,
    enable_overcurrent: bool,
    enable_thermal: bool,
    enable_crc: bool,
    enable_watchdog: bool,
}

impl<SPI, SpiError> Dacx750Builder<SPI>
where
    SPI: SpiDevice<Error = SpiError>,
{
    /// Create a new DAC builder
    pub fn new(spi: SPI, variant: DacVariant) -> Self {
        Self {
            spi,
            variant,
            range: None,
            internal_ref: true,
            enable_output: false,
            enable_overcurrent: false,
            enable_thermal: false,
            enable_crc: false,
            enable_watchdog: false,
        }
    }

    /// Set the output range
    pub fn with_range(mut self, range: OutputRange) -> Self {
        self.range = Some(range);
        self
    }

    /// Use external reference voltage
    pub fn with_external_reference(mut self) -> Self {
        self.internal_ref = false;
        self
    }

    /// Enable output on initialization
    pub fn with_output_enabled(mut self) -> Self {
        self.enable_output = true;
        self
    }

    /// Enable over-current protection
    pub fn with_overcurrent_protection(mut self) -> Self {
        self.enable_overcurrent = true;
        self
    }

    /// Enable thermal alarm
    pub fn with_thermal_alarm(mut self) -> Self {
        self.enable_thermal = true;
        self
    }

    /// Enable CRC checking
    pub fn with_crc(mut self) -> Self {
        self.enable_crc = true;
        self
    }

    /// Enable watchdog timer
    pub fn with_watchdog(mut self) -> Self {
        self.enable_watchdog = true;
        self
    }

    /// Build and initialize the DAC with the configured settings
    pub fn build(self) -> Result<Dacx750<SPI>, Error<SpiError>> {
        let mut dac = Dacx750::new(self.spi, self.variant)?;

        if let Some(range) = self.range {
            dac.configure(range, self.internal_ref)?;
        }

        if self.enable_overcurrent {
            dac.enable_overcurrent_protection(true)?;
        }

        if self.enable_thermal {
            dac.enable_thermal_alarm(true)?;
        }

        if self.enable_crc {
            dac.enable_crc(true)?;
        }

        if self.enable_watchdog {
            dac.enable_watchdog(true)?;
        }

        if self.enable_output {
            dac.enable_output(true)?;
        }

        Ok(dac)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_variant_max_values() {
        assert_eq!(DacVariant::Dac7750.max_value(), 0x0FFF);
        assert_eq!(DacVariant::Dac8750.max_value(), 0xFFFF);
    }

    #[test]
    fn test_variant_resolution() {
        assert_eq!(DacVariant::Dac7750.resolution(), 12);
        assert_eq!(DacVariant::Dac8750.resolution(), 16);
    }
}
