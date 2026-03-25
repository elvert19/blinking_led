use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::gpio::PinDriver;
use esp_idf_hal::peripherals::Peripherals;

fn main() -> anyhow::Result<()> {
    // It is necessary to call this function once to ensure patches to the ESP-IDF are linked.
    esp_idf_svc::sys::link_patches();

    // Take ownership of the hardware peripherals
    let peripherals = Peripherals::take()?;
    
    // Configure GPIO 2 as an output pin
    let mut led = PinDriver::output(peripherals.pins.gpio2)?;

    let strobe_delay = 500; // Fixed delay of 500 milliseconds

    println!("Starting strobe light...");

    loop {
        // Strobe effect
        led.set_high()?;
        FreeRtos::delay_ms(30); // Quick flash
        
        led.set_low()?;
        FreeRtos::delay_ms(strobe_delay); // Pause
    }
}