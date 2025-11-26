#![allow(unknown_lints)]
#![allow(unexpected_cfgs)]

#[cfg(any(
    esp_idf_eth_spi_ethernet_dm9051,
    esp_idf_eth_spi_ethernet_w5500,
    esp_idf_eth_spi_ethernet_ksz8851snl
))]
use esp_idf_svc::{eth::SpiEthChipset, hal::units::Hertz};

#[cfg(esp32)]
use esp_idf_svc::eth::{RmiiClockConfig, RmiiEthChipset};

#[cfg(esp32)]
pub struct Rmii(RmiiEthChipset);

#[cfg(any(
    esp_idf_eth_spi_ethernet_dm9051,
    esp_idf_eth_spi_ethernet_w5500,
    esp_idf_eth_spi_ethernet_ksz8851snl
))]
pub struct Spi(SpiEthChipset);

fn main() {
    // It is necessary to call this function once. Otherwise, some patches to the runtime
    // implemented by esp-idf-sys might not link properly. See https://github.com/esp-rs/esp-idf-template/issues/71
    esp_idf_svc::sys::link_patches();

    // Bind the log crate to the ESP Logging facilities
    esp_idf_svc::log::EspLogger::initialize_default();

    log::info!("Hello, world!");

    #[cfg(any(
        esp_idf_eth_spi_ethernet_dm9051,
        esp_idf_eth_spi_ethernet_w5500,
        esp_idf_eth_spi_ethernet_ksz8851snl
    ))]
    let _spi: SpiEthChipset = todo!();

    #[cfg(esp32)]
    let _rmii: RmiiEthChipset = todo!();
}
