//! Integration tests using embedded-hal-mock

use dacx750::{Dacx750, Dacx750Builder, DacVariant, Error, OutputRange};
use embedded_hal_mock::eh1::spi::{Mock as SpiMock, Transaction as SpiTransaction};

/// Type alias for SPI transactions using u8 words
type Transaction = SpiTransaction<u8>;

/// Helper to create expected reset transaction (wrapped in transaction start/end)
fn reset_transaction() -> Vec<Transaction> {
    vec![
        Transaction::transaction_start(),
        Transaction::write_vec(vec![0x04, 0x00, 0x01]),
        Transaction::transaction_end(),
    ]
}

/// Helper to create expected write control register transaction
fn write_control_transaction(data: u16) -> Vec<Transaction> {
    vec![
        Transaction::transaction_start(),
        Transaction::write_vec(vec![0x55, (data >> 8) as u8, (data & 0xFF) as u8]),
        Transaction::transaction_end(),
    ]
}

/// Helper to create expected write DAC data transaction
fn write_dac_data_transaction(data: u16) -> Vec<Transaction> {
    vec![
        Transaction::transaction_start(),
        Transaction::write_vec(vec![0x01, (data >> 8) as u8, (data & 0xFF) as u8]),
        Transaction::transaction_end(),
    ]
}

#[test]
fn test_basic_initialization() {
    let expectations = reset_transaction();

    let spi = SpiMock::new(&expectations);
    let dac = Dacx750::new(spi, DacVariant::Dac8750).unwrap();

    // Verify variant
    assert_eq!(dac.variant(), DacVariant::Dac8750);
    assert!(!dac.is_output_enabled());
    assert_eq!(dac.output_range(), None);

    // Verify SPI expectations were met
    dac.release().done();
}

#[test]
fn test_configure_4_20ma_internal_ref() {
    let mut expectations = reset_transaction();
    expectations.extend(write_control_transaction(0x0000));

    let spi = SpiMock::new(&expectations);
    let mut dac = Dacx750::new(spi, DacVariant::Dac8750).unwrap();

    dac.configure(OutputRange::FourTo20mA, true).unwrap();

    assert_eq!(dac.output_range(), Some(OutputRange::FourTo20mA));

    dac.release().done();
}

#[test]
fn test_configure_and_enable_output() {
    let mut expectations = reset_transaction();
    expectations.extend(write_control_transaction(0x0000));
    expectations.extend(write_control_transaction(0x0001));

    let spi = SpiMock::new(&expectations);
    let mut dac = Dacx750::new(spi, DacVariant::Dac8750).unwrap();

    dac.configure(OutputRange::FourTo20mA, true).unwrap();
    dac.enable_output(true).unwrap();

    assert!(dac.is_output_enabled());

    dac.release().done();
}

#[test]
fn test_set_output_value() {
    let mut expectations = reset_transaction();
    expectations.extend(write_control_transaction(0x0000));
    expectations.extend(write_dac_data_transaction(0x8000));

    let spi = SpiMock::new(&expectations);
    let mut dac = Dacx750::new(spi, DacVariant::Dac8750).unwrap();

    dac.configure(OutputRange::FourTo20mA, true).unwrap();
    dac.set_output(0x8000).unwrap();

    // Verify the value was tracked
    assert_eq!(dac.get_output_code(), Some(0x8000));

    dac.release().done();
}

#[test]
fn test_set_output_milliamps() {
    let mut expectations = reset_transaction();
    expectations.extend(write_control_transaction(0x0000));
    expectations.extend(write_dac_data_transaction(0x8000));

    let spi = SpiMock::new(&expectations);
    let mut dac = Dacx750::new(spi, DacVariant::Dac8750).unwrap();

    dac.configure(OutputRange::FourTo20mA, true).unwrap();
    dac.set_output_milliamps(12.0).unwrap();

    // Verify the current was set correctly
    let current = dac.get_output_milliamps();
    assert!(current.is_some());
    assert!((current.unwrap() - 12.0).abs() < 0.01);

    dac.release().done();
}

#[test]
fn test_set_output_percent() {
    let mut expectations = reset_transaction();
    expectations.extend(write_control_transaction(0x0000));
    // 50% * 65535 = 32767.5, truncates to 32767 = 0x7FFF
    expectations.extend(write_dac_data_transaction(0x7FFF));

    let spi = SpiMock::new(&expectations);
    let mut dac = Dacx750::new(spi, DacVariant::Dac8750).unwrap();

    dac.configure(OutputRange::FourTo20mA, true).unwrap();
    dac.set_output_percent(50.0).unwrap();

    dac.release().done();
}

#[test]
fn test_builder_pattern() {
    let mut expectations = reset_transaction();
    expectations.extend(write_control_transaction(0x0000));
    expectations.extend(write_control_transaction(0x0020));
    expectations.extend(write_control_transaction(0x0060));
    expectations.extend(write_control_transaction(0x0061));

    let spi = SpiMock::new(&expectations);

    let dac = Dacx750Builder::new(spi, DacVariant::Dac8750)
        .with_range(OutputRange::FourTo20mA)
        .with_overcurrent_protection()
        .with_thermal_alarm()
        .with_output_enabled()
        .build()
        .unwrap();

    assert!(dac.is_output_enabled());
    assert_eq!(dac.output_range(), Some(OutputRange::FourTo20mA));

    dac.release().done();
}

#[test]
fn test_dac7750_12bit() {
    let mut expectations = reset_transaction();
    // ZeroTo20mA range = 0b001, shifted left 2 = 0b00100 = 0x0004
    expectations.extend(write_control_transaction(0x0004));
    expectations.extend(write_dac_data_transaction(0x0FFF));

    let spi = SpiMock::new(&expectations);
    let mut dac = Dacx750::new(spi, DacVariant::Dac7750).unwrap();

    dac.configure(OutputRange::ZeroTo20mA, true).unwrap();
    dac.set_output(0x0FFF).unwrap();

    dac.release().done();
}

#[test]
fn test_invalid_value_error() {
    let expectations = reset_transaction();

    let spi = SpiMock::new(&expectations);
    let mut dac = Dacx750::new(spi, DacVariant::Dac7750).unwrap();

    // Try to set value beyond 12-bit range
    let result = dac.set_output(0x1000);
    assert!(matches!(result, Err(Error::InvalidValue)));

    dac.release().done();
}

#[test]
fn test_multiple_range_configurations() {
    let mut expectations = reset_transaction();
    expectations.extend(write_control_transaction(0x0000));
    expectations.extend(write_control_transaction(0x0004));
    expectations.extend(write_control_transaction(0x0008));

    let spi = SpiMock::new(&expectations);
    let mut dac = Dacx750::new(spi, DacVariant::Dac8750).unwrap();

    dac.configure(OutputRange::FourTo20mA, true).unwrap();
    assert_eq!(dac.output_range(), Some(OutputRange::FourTo20mA));

    dac.configure(OutputRange::ZeroTo20mA, true).unwrap();
    assert_eq!(dac.output_range(), Some(OutputRange::ZeroTo20mA));

    dac.configure(OutputRange::ZeroTo24mA, true).unwrap();
    assert_eq!(dac.output_range(), Some(OutputRange::ZeroTo24mA));

    dac.release().done();
}

#[test]
fn test_enable_disable_output() {
    let mut expectations = reset_transaction();
    expectations.extend(write_control_transaction(0x0000));
    expectations.extend(write_control_transaction(0x0001));
    expectations.extend(write_control_transaction(0x0000));

    let spi = SpiMock::new(&expectations);
    let mut dac = Dacx750::new(spi, DacVariant::Dac8750).unwrap();

    dac.configure(OutputRange::FourTo20mA, true).unwrap();

    dac.enable_output(true).unwrap();
    assert!(dac.is_output_enabled());

    dac.enable_output(false).unwrap();
    assert!(!dac.is_output_enabled());

    dac.release().done();
}

#[test]
fn test_external_reference() {
    let mut expectations = reset_transaction();
    expectations.extend(write_control_transaction(0x0002));

    let spi = SpiMock::new(&expectations);
    let mut dac = Dacx750::new(spi, DacVariant::Dac8750).unwrap();

    // Configure with external reference
    dac.configure(OutputRange::FourTo20mA, false).unwrap();

    dac.release().done();
}

#[test]
fn test_complete_workflow() {
    let mut expectations = reset_transaction();
    expectations.extend(write_control_transaction(0x0000));
    expectations.extend(write_control_transaction(0x0020));
    expectations.extend(write_control_transaction(0x0021));
    expectations.extend(write_dac_data_transaction(0x8000));
    // 16mA in 4-20mA range: (16-4)/(20-4) * 65535 = 0.75 * 65535 = 49151 = 0xBFFF
    expectations.extend(write_dac_data_transaction(0xBFFF));
    expectations.extend(write_control_transaction(0x0020));

    let spi = SpiMock::new(&expectations);
    let mut dac = Dacx750::new(spi, DacVariant::Dac8750).unwrap();

    // Complete workflow
    dac.configure(OutputRange::FourTo20mA, true).unwrap();
    dac.enable_overcurrent_protection(true).unwrap();
    dac.enable_output(true).unwrap();

    dac.set_output_milliamps(12.0).unwrap();
    let current = dac.get_output_milliamps().unwrap();
    assert!((current - 12.0).abs() < 0.01);

    dac.set_output_milliamps(16.0).unwrap();
    let current = dac.get_output_milliamps().unwrap();
    assert!((current - 16.0).abs() < 0.01);

    dac.enable_output(false).unwrap();

    dac.release().done();
}

#[test]
fn test_set_milliamps_without_configure() {
    let expectations = reset_transaction();

    let spi = SpiMock::new(&expectations);
    let mut dac = Dacx750::new(spi, DacVariant::Dac8750).unwrap();

    // Try to set milliamps without configuring range first
    let result = dac.set_output_milliamps(12.0);
    assert!(matches!(result, Err(Error::InvalidRange)));

    dac.release().done();
}
