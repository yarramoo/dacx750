//! Register definitions for DAC7750 and DAC8750

use bitflags::bitflags;

/// Register addresses for DAC7750/DAC8750
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Register {
    /// Write Control Register
    WriteControl = 0x55,
    /// Read Control Register
    ReadControl = 0x56,
    /// DAC Data Register
    DacData = 0x01,
    /// Reset Register
    Reset = 0x04,
    /// Status Register
    Status = 0x05,
}

impl Register {
    /// Get the register address as a u8
    pub const fn addr(self) -> u8 {
        self as u8
    }
}

bitflags! {
    /// Control Register bits
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct ControlRegister: u16 {
        /// Output Enable (1 = enabled, 0 = disabled)
        const OUTEN = 1 << 0;
        /// Reference Enable (1 = enabled, 0 = disabled)
        const REXT = 1 << 1;
        /// Output Range Select bits (bits 2-4)
        const RANGE_MASK = 0b111 << 2;
        /// Over-Current Enable (1 = enabled)
        const OUTEN_OC = 1 << 5;
        /// Thermal Alarm Enable (1 = enabled)
        const THERM_EN = 1 << 6;
        /// CRC Enable (1 = enabled)
        const CRC_EN = 1 << 7;
        /// Watchdog Timer Enable (1 = enabled)
        const WDT_EN = 1 << 8;
        /// Clear (1 = clear condition)
        const CLR_SEL = 1 << 9;
        /// Reference Divider (1 = divide by 2)
        const DIV_REF = 1 << 10;
    }
}

/// Output range configuration
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum OutputRange {
    /// 4-20 mA
    FourTo20mA = 0b000,
    /// 0-20 mA
    ZeroTo20mA = 0b001,
    /// 0-24 mA
    ZeroTo24mA = 0b010,
    /// ±20 mA
    PlusMinus20mA = 0b011,
    /// ±24 mA
    PlusMinus24mA = 0b100,
    /// 3.75-21 mA (HART compatible)
    ThreeSevenFiveTo21mA = 0b101,
}

impl OutputRange {
    /// Convert output range to control register bits
    pub const fn to_bits(self) -> u16 {
        ((self as u16) << 2) & 0b11100
    }

    /// Parse output range from control register bits
    pub const fn from_bits(bits: u16) -> Option<Self> {
        match (bits >> 2) & 0b111 {
            0b000 => Some(Self::FourTo20mA),
            0b001 => Some(Self::ZeroTo20mA),
            0b010 => Some(Self::ZeroTo24mA),
            0b011 => Some(Self::PlusMinus20mA),
            0b100 => Some(Self::PlusMinus24mA),
            0b101 => Some(Self::ThreeSevenFiveTo21mA),
            _ => None,
        }
    }
}

bitflags! {
    /// Status Register bits
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct StatusRegister: u16 {
        /// Over-current fault (1 = fault detected)
        const IOUT_FAULT = 1 << 0;
        /// Thermal alarm (1 = thermal alarm)
        const THERM_ALARM = 1 << 1;
        /// CRC error (1 = CRC error detected)
        const CRC_ERR = 1 << 2;
        /// Watchdog timeout (1 = timeout occurred)
        const WDT_ERR = 1 << 3;
        /// Reference fault (1 = reference fault)
        const REF_FAULT = 1 << 4;
    }
}

/// DAC variant (12-bit or 16-bit)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DacVariant {
    /// DAC7750 (12-bit)
    Dac7750,
    /// DAC8750 (16-bit)
    Dac8750,
}

impl DacVariant {
    /// Get the maximum DAC value for this variant
    pub const fn max_value(self) -> u16 {
        match self {
            Self::Dac7750 => 0x0FFF, // 12-bit: 4095
            Self::Dac8750 => 0xFFFF, // 16-bit: 65535
        }
    }

    /// Get the resolution in bits
    pub const fn resolution(self) -> u8 {
        match self {
            Self::Dac7750 => 12,
            Self::Dac8750 => 16,
        }
    }
}

/// SPI command frame structure
pub struct CommandFrame {
    /// Register address
    pub register: u8,
    /// Data payload
    pub data: u16,
}

impl CommandFrame {
    /// Create a new command frame
    pub const fn new(register: u8, data: u16) -> Self {
        Self { register, data }
    }

    /// Encode command frame to 3-byte SPI frame
    /// Format: [Register][Data MSB][Data LSB]
    pub const fn encode(self) -> [u8; 3] {
        [
            self.register,
            (self.data >> 8) as u8,
            (self.data & 0xFF) as u8,
        ]
    }

    /// Decode 3-byte SPI response frame
    pub const fn decode(bytes: [u8; 3]) -> Self {
        Self {
            register: bytes[0],
            data: ((bytes[1] as u16) << 8) | (bytes[2] as u16),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_output_range_conversion() {
        assert_eq!(OutputRange::FourTo20mA.to_bits(), 0b00000);
        assert_eq!(OutputRange::ZeroTo20mA.to_bits(), 0b00100);
        assert_eq!(OutputRange::ZeroTo24mA.to_bits(), 0b01000);
    }

    #[test]
    fn test_command_frame_encode() {
        let frame = CommandFrame::new(0x55, 0x1234);
        let encoded = frame.encode();
        assert_eq!(encoded, [0x55, 0x12, 0x34]);
    }

    #[test]
    fn test_command_frame_decode() {
        let decoded = CommandFrame::decode([0x56, 0xAB, 0xCD]);
        assert_eq!(decoded.register, 0x56);
        assert_eq!(decoded.data, 0xABCD);
    }

    #[test]
    fn test_dac_variant_max_values() {
        assert_eq!(DacVariant::Dac7750.max_value(), 0x0FFF);
        assert_eq!(DacVariant::Dac8750.max_value(), 0xFFFF);
    }
}
