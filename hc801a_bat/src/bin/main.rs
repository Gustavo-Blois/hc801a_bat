#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]

use core::f32;
use esp_backtrace as _;
use esp_hal::analog::adc::{Adc, AdcConfig, Attenuation};
use esp_hal::clock::CpuClock;
use esp_hal::main;
use esp_hal::time::{Duration, Instant};
use log::info;

esp_bootloader_esp_idf::esp_app_desc!();
const N_SERIES: f32 = 4.0;
const ADC_MAX: f32 = 4095.0;
const R1: f32 = 36_000.0;
const R2: f32 = 22_000.0;
const FACTOR: f32 = (R1 + R2) / R2;
const VREF_MAX: f32 = 2.45;
const LOAD_OFFSET_PER_CELL: f32 = 0.07;

const SOC_LUT: &[(f32, u8)] = &[
    (1.60, 100),
    (1.50, 90),
    (1.45, 80),
    (1.35, 60),
    (1.30, 50),
    (1.25, 40),
    (1.20, 30),
    (1.15, 20),
    (1.10, 10),
    (1.00, 0),
];

fn volts_from_raw(raw: u32) -> (f32, f32) {
    let v_adc = (raw as f32 / ADC_MAX) * VREF_MAX;
    let v_bat = v_adc * FACTOR;

    (v_adc, v_bat)
}
fn soc_from_cell_v(v_cell: f32) -> u8 {
    if v_cell >= SOC_LUT[0].0 {
        return 100;
    }
    if v_cell <= SOC_LUT[SOC_LUT.len() - 1].0 {
        return 0;
    }
    for i in 0..(SOC_LUT.len() - 1) {
        let (v_hi, p_hi) = SOC_LUT[i];
        let (v_lo, p_lo) = SOC_LUT[i + 1];
        if v_cell <= v_hi && v_cell >= v_lo {
            let t = (v_cell - v_lo) / (v_hi - v_lo);
            let p = (p_lo as f32) + t * ((p_hi as f32) - (p_lo as f32));
            return libm::roundf(p).max(0.0).min(100.0) as u8;
        }
    }
    0
}

#[main]
fn main() -> ! {
    esp_println::logger::init_logger_from_env();

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    let mut adc1_config = AdcConfig::new();
    let mut pin = adc1_config.enable_pin(peripherals.GPIO35, Attenuation::_11dB);
    let mut adc1 = Adc::new(peripherals.ADC1, adc1_config);
    loop {
        let mut acc: u32 = 0;
        for _ in 0..20 {
            acc += nb::block!(adc1.read_oneshot(&mut pin)).unwrap() as u32;
        }
        let raw = acc / 20;
        let (v_adc, v_bat) = volts_from_raw(raw);
        let mut v_cell = v_bat / N_SERIES;
        v_cell += LOAD_OFFSET_PER_CELL;
        let soc = soc_from_cell_v(v_cell);
        info!(
            "raw_avg={} | V_adc={:.3} V | V_bat={:.3} V | V_cell*={:.3} V | SoC={}%",
            raw, v_adc, v_bat, v_cell, soc
        );
        let delay_start = Instant::now();
        while delay_start.elapsed() < Duration::from_secs(3) {}
    }
}
