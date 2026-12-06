// Copyright (c) 2026 Yoon-Ki Hong
//
// This file is subject to the terms and conditions of the MIT License.
// See the file "LICENSE" in the main directory of this archive for more details.

//! Board Support Package (BSP) for the NuMaker-M251KG evaluation board.
//!
//! Configures on-board GPIO pins using the MCU peripheral instances from
//! `yss_nuvoton::instance`.
//!
//! # Notes
//!
//! - Target board: NuMaker-M251KG (M251KG6AE)
//! - Author: Yoon-Ki Hong

use yss::drv::{Drv, Gpio};
use yss_nuvoton::driver::gpio::{OutputConfig, SlewRate};
use yss_nuvoton::instance::{GPIO_A, GPIO_B, GPIO_C};

/// Initializes all on-board GPIO pins for the NuMaker-M251KG board.
///
/// # Notes
///
/// - Must be called after `yss::initialize()`.
/// - Author: Yoon-Ki Hong
pub fn initialize()
{
	GPIO_A.enable_clock(true);
	GPIO_B.enable_clock(true);
	GPIO_C.enable_clock(true);

	GPIO_A.enable_interrupt(true);

	// 1. Configure on-board red LED (PB14) as default push-pull output.
	let _ = GPIO_B.lock().set_as_output_default(14);

	// 2. Configure 2.8-inch TFT LCD control pins (PA3: CS, PA4: BL, PA6: DC).
	{
		let mut pa = GPIO_A.lock();
		let _ = pa.set_as_output_default(3); // Chip Select (CS)
		let _ = pa.set_as_output_default(4); // Backlight (BL)
		let _ = pa.set_as_output(
			6, // Data/Command (DC)
			OutputConfig
			{
				slewrate: SlewRate::Fast,
				..Default::default()
			},
		);
	}

	// Turn on LCD backlight (PA4) via lock-free atomic PDIO write.
	GPIO_A.set_output(4, true);

	// 3. Configure resistive touch controller pins (PC3: CS, PC5: IRQ).
	{
		let mut pc = GPIO_C.lock();
		let _ = pc.set_as_output_default(3); // Chip Select (CS)
		let _ = pc.set_as_output_default(5); // Interrupt Request (IRQ)
	}
}
