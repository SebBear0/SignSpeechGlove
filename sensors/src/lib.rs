use rppal::gpio::{Gpio, OutputPin};
use rppal::spi::{Bus, Mode, SlaveSelect, Spi};
use std::error::Error;
use std::thread;
use std::time::Duration;

// Control pins for the multiplexer
const ADS0_PIN: u8 = 4;
const ADS1_PIN: u8 = 17;
const ADS2_PIN: u8 = 27;
const ADS3_PIN: u8 = 22;

/// Abstraction over the connected flex sensors
pub struct Sensors {
    spi: Spi,
    ads0: OutputPin,
    ads1: OutputPin,
    ads2: OutputPin,
    ads3: OutputPin,
}

impl Sensors {
    /// Create a new Sensors struct which requires GPIO and SPI access
    pub fn new() -> Result<Self, Box<dyn Error>> {
        let gpio = Gpio::new()?;

        let ads0 = gpio.get(ADS0_PIN)?.into_output();
        let ads1 = gpio.get(ADS1_PIN)?.into_output();
        let ads2 = gpio.get(ADS2_PIN)?.into_output();
        let ads3 = gpio.get(ADS3_PIN)?.into_output();

        let spi = Spi::new(Bus::Spi0, SlaveSelect::Ss0, 1_000_000, Mode::Mode0)?;

        Ok(Self {
            spi,
            ads0,
            ads1,
            ads2,
            ads3,
        })
    }

    /// Read the output value of the connected flex sensors
    pub fn read(&mut self) -> Result<[u16; 9], Box<dyn Error>> {
        let mut all_readings: [u16; 9] = [0; 9];
        for i in 0..9 {
            // We want to read multiplexer channels C7 to C15
            let channel = i + 7;

            if channel & 0b0001 != 0 {
                self.ads0.set_high();
            } else {
                self.ads0.set_low();
            }
            if channel & 0b0010 != 0 {
                self.ads1.set_high();
            } else {
                self.ads1.set_low();
            }
            if channel & 0b0100 != 0 {
                self.ads2.set_high();
            } else {
                self.ads2.set_low();
            }
            if channel & 0b1000 != 0 {
                self.ads3.set_high();
            } else {
                self.ads3.set_low();
            }

            // Delay to give the multiplexer time to switch channels
            thread::sleep(Duration::from_micros(10));

            // Read from the mutliplexer via SPI
            // start bit, mode bit, channel bits (3 bits), padding, dummy byte (keeps clock pulsing)
            let tx_buffer: [u8; 3] = [0x01, 0xF0, 0x00];
            let mut rx_buffer: [u8; 3] = [0; 3];

            self.spi.transfer(&mut rx_buffer, &tx_buffer)?;

            // Result is 10 bits across the last 2 bytes
            let reading: u16 = (((rx_buffer[1] as u16) & 0x03) << 8) | (rx_buffer[2] as u16);
            all_readings[i] = reading;
        }

        Ok(all_readings)
    }
}
