//! Error types for DAC7750/DAC8750 driver

use core::fmt;

/// Errors that can occur when using the DAC7750/DAC8750
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error<SpiError> {
    /// SPI communication error
    Spi(SpiError),
    /// Invalid DAC value for the configured variant
    InvalidValue,
    /// Invalid output range
    InvalidRange,
    /// Device reported an over-current fault
    OverCurrent,
    /// Device reported a thermal alarm
    ThermalAlarm,
    /// Device reported a CRC error
    CrcError,
    /// Device reported a watchdog timeout
    WatchdogTimeout,
    /// Device reported a reference fault
    ReferenceFault,
    /// Multiple device faults detected
    MultipleFaults,
}

impl<SpiError> fmt::Display for Error<SpiError>
where
    SpiError: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Spi(e) => write!(f, "SPI error: {}", e),
            Error::InvalidValue => write!(f, "Invalid DAC value for configured variant"),
            Error::InvalidRange => write!(f, "Invalid output range"),
            Error::OverCurrent => write!(f, "Over-current fault detected"),
            Error::ThermalAlarm => write!(f, "Thermal alarm triggered"),
            Error::CrcError => write!(f, "CRC error detected"),
            Error::WatchdogTimeout => write!(f, "Watchdog timeout occurred"),
            Error::ReferenceFault => write!(f, "Reference voltage fault"),
            Error::MultipleFaults => write!(f, "Multiple device faults detected"),
        }
    }
}

impl<SpiError> From<SpiError> for Error<SpiError> {
    fn from(error: SpiError) -> Self {
        Error::Spi(error)
    }
}
