# dacx750

Platform-agnostic Rust driver for the Texas Instruments DAC7750 and DAC8750 digital-to-analog converters with current output.

[![Crates.io](https://img.shields.io/crates/v/dacx750.svg)](https://crates.io/crates/dacx750)
[![Documentation](https://docs.rs/dacx750/badge.svg)](https://docs.rs/dacx750)
[![License](https://img.shields.io/crates/l/dacx750.svg)](https://github.com/yourusername/dacx750)

## Features

- Platform-agnostic driver using `embedded-hal` traits
- Support for both DAC7750 (12-bit) and DAC8750 (16-bit) variants
- Multiple current output ranges (4-20mA, 0-20mA, 0-24mA, etc.)
- Internal or external voltage reference
- Built-in protection features:
  - Over-current protection
  - Thermal alarm
  - CRC error checking
  - Watchdog timer
- Builder pattern for easy configuration
- `no_std` compatible
- Zero unsafe code

## Supported Devices

| Device | Resolution | Max Current Output |
|--------|------------|-------------------|
| DAC7750 | 12-bit | 24 mA |
| DAC8750 | 16-bit | 24 mA |

## Usage

Add this to your `Cargo.toml`:

```toml
[dependencies]
dacx750 = "0.1"
embedded-hal = "1.0"
```

### Basic Example

```rust
use dacx750::{Dacx750, DacVariant, OutputRange};
use embedded_hal::spi::SpiDevice;

// Assuming you have an SPI device configured
let spi = /* your SPI device with chip select managed */;

// Create a DAC8750 instance
let mut dac = Dacx750::new(spi, DacVariant::Dac8750)?;

// Configure for 4-20mA output with internal reference
dac.configure(OutputRange::FourTo20mA, true)?;

// Set output to mid-scale (12mA for 4-20mA range)
dac.set_output(0x8000)?;

// Enable output
dac.enable_output(true)?;
```

### Builder Pattern Example

```rust
use dacx750::{Dacx750Builder, DacVariant, OutputRange};

let spi = /* your SPI device */;

let mut dac = Dacx750Builder::new(spi, DacVariant::Dac8750)
    .with_range(OutputRange::FourTo20mA)
    .with_output_enabled()
    .with_overcurrent_protection()
    .with_thermal_alarm()
    .build()?;

// Set output to 75%
dac.set_output_percent(75.0)?;
```

### Using Percentage Output

```rust
// Set output to specific percentage (0.0 - 100.0)
// For 4-20mA range:
//   0% = 4mA
//   50% = 12mA
//   100% = 20mA
dac.set_output_percent(50.0)?;
```

### Fault Detection

```rust
// Check for device faults
match dac.check_faults() {
    Ok(()) => println!("No faults detected"),
    Err(e) => println!("Fault detected: {:?}", e),
}

// Or read status register directly
let status = dac.read_status()?;
if status.contains(StatusRegister::IOUT_FAULT) {
    println!("Over-current fault!");
}
```

### Advanced Configuration

```rust
// Enable additional features
dac.enable_overcurrent_protection(true)?;
dac.enable_thermal_alarm(true)?;
dac.enable_crc(true)?;
dac.enable_watchdog(true)?;

// Change output range
dac.configure(OutputRange::ZeroTo20mA, true)?;

// Disable output
dac.enable_output(false)?;

// Reset device
dac.reset()?;
```

## Output Ranges

The driver supports the following current output ranges:

| Range | Description | Min | Max |
|-------|-------------|-----|-----|
| `FourTo20mA` | Standard 4-20mA | 4mA | 20mA |
| `ZeroTo20mA` | 0-20mA | 0mA | 20mA |
| `ZeroTo24mA` | 0-24mA | 0mA | 24mA |
| `PlusMinus20mA` | Bipolar ±20mA | -20mA | +20mA |
| `PlusMinus24mA` | Bipolar ±24mA | -24mA | +24mA |
| `ThreeSevenFiveTo21mA` | HART compatible | 3.75mA | 21mA |

## Hardware Setup

The DAC7750/DAC8750 uses a 3-wire SPI interface:

- **SCLK**: SPI clock
- **DIN**: SPI data input (MOSI)
- **DOUT**: SPI data output (MISO)
- **SYNC**: Chip select (active low)

### SPI Configuration

- Mode: SPI Mode 0 or Mode 1 (CPOL=0, CPHA=0 or CPOL=0, CPHA=1)
- Clock frequency: Up to 30 MHz
- Data order: MSB first
- Frame format: 24-bit (3 bytes)

### Example Hardware Connection

```
MCU                     DAC7750/DAC8750
----                    ---------------
SPI_CLK    ---------->  SCLK
SPI_MOSI   ---------->  DIN
SPI_MISO   <----------  DOUT
GPIO/CS    ---------->  SYNC
VDD        ---------->  AVDD, DVDD
GND        ---------->  GND
           <----------  IOUT (connect to load)
```

## Platform Examples

### STM32 Example

```rust
use stm32f4xx_hal::{pac, prelude::*, spi::Spi};
use dacx750::{Dacx750, DacVariant, OutputRange};

let dp = pac::Peripherals::take().unwrap();
let rcc = dp.RCC.constrain();
let clocks = rcc.cfgr.freeze();

let gpioa = dp.GPIOA.split();
let sck = gpioa.pa5.into_alternate();
let miso = gpioa.pa6.into_alternate();
let mosi = gpioa.pa7.into_alternate();

let spi = Spi::new(
    dp.SPI1,
    (sck, miso, mosi),
    embedded_hal::spi::MODE_0,
    1.MHz(),
    &clocks,
);

let mut dac = Dacx750::new(spi, DacVariant::Dac8750)?;
dac.configure(OutputRange::FourTo20mA, true)?;
dac.enable_output(true)?;
dac.set_output(0x8000)?;
```

### ESP32 Example

```rust
use esp_idf_hal::{spi::*, prelude::*};
use dacx750::{Dacx750, DacVariant, OutputRange};

let peripherals = Peripherals::take().unwrap();
let spi = peripherals.spi2;

let config = config::Config::new()
    .baudrate(1.MHz().into())
    .data_mode(embedded_hal::spi::MODE_0);

let spi = SpiDeviceDriver::new_single(
    spi,
    sclk,
    sdo,
    Some(sdi),
    Some(cs),
    &SpiDriverConfig::new(),
    &config,
)?;

let mut dac = Dacx750::new(spi, DacVariant::Dac7750)?;
dac.configure(OutputRange::FourTo20mA, true)?;
dac.set_output_percent(50.0)?;
dac.enable_output(true)?;
```

## Error Handling

The driver provides comprehensive error handling:

```rust
use dacx750::Error;

match dac.set_output(0x10000) {
    Ok(()) => println!("Output set successfully"),
    Err(Error::InvalidValue) => println!("Value out of range"),
    Err(Error::Spi(e)) => println!("SPI error: {:?}", e),
    Err(e) => println!("Other error: {:?}", e),
}
```

## Testing

Run the tests with:

```bash
cargo test
```

For embedded testing, you can use `embedded-hal-mock`:

```rust
use embedded_hal_mock::spi::{Mock as SpiMock, Transaction};
use dacx750::{Dacx750, DacVariant};

let expectations = vec![
    Transaction::write_vec(vec![0x04, 0x00, 0x01]), // Reset
    // Add more expected transactions
];

let spi = SpiMock::new(&expectations);
let mut dac = Dacx750::new(spi, DacVariant::Dac8750).unwrap();
// Test your code
```

## Documentation

For detailed API documentation, run:

```bash
cargo doc --open
```

## References

- [DAC7750 Datasheet](https://www.ti.com/lit/ds/symlink/dac7750.pdf)
- [DAC8750 Datasheet](https://www.ti.com/lit/ds/symlink/dac8750.pdf)
- [embedded-hal Documentation](https://docs.rs/embedded-hal)

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
