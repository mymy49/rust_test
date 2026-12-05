// Copyright (c) 2026 Yoon-Ki Hong
//
// This file is subject to the terms and conditions of the MIT License.
// See the file "LICENSE" in the main directory of this archive for more details.

//! Board Support Package (BSP) for the NuMaker-M251KG evaluation board.
//!
//! Provides the global [`BOARD`] peripheral collection and startup pin initialization.
//!
//! # Notes
//!
//! - Target board: NuMaker-M251KG (M251KG6AE)
//! - Author: Yoon-Ki Hong

use yss::drv::{Drv, Gpio};
use yss_nuvoton::gpio::{NuvotonGpio, OutputConfig, Port, SlewRate};

/// Collection of peripheral driver handles for the NuMaker-M251KG board.
///
/// # Notes
///
/// - Author: Yoon-Ki Hong
pub struct Board
{
	/// GPIO Port A driver instance.
	pub gpio_a: NuvotonGpio,
	/// GPIO Port B driver instance.
	pub gpio_b: NuvotonGpio,
	/// GPIO Port C driver instance.
	pub gpio_c: NuvotonGpio,
}

impl Board
{
	/// Creates a compile-time initialized [`Board`] instance.
	#[inline]
	pub const fn new() -> Self
	{
		Self
		{
			gpio_a: NuvotonGpio::new(Port::PA),
			gpio_b: NuvotonGpio::new(Port::PB),
			gpio_c: NuvotonGpio::new(Port::PC),
		}
	}
}

/// Global board peripheral instance accessible safely from any thread.
pub static BOARD: Board = Board::new();

/// Initializes all on-board GPIO pins on [`BOARD`].
///
/// # Notes
///
/// - Must be called after `yss::initialize()`.
/// - Author: Yoon-Ki Hong
pub fn initialize()
{
	// 1. Configure on-board red LED (PB14) as default push-pull output.
	let _ = BOARD.gpio_b.lock().set_as_output_default(14);

	BOARD.gpio_b.set_output(14, true);

	// 2. Configure 2.8-inch TFT LCD control pins (PA3: CS, PA4: BL, PA6: DC).
	{
		let mut pa = BOARD.gpio_a.lock();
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
	BOARD.gpio_a.set_output(4, true);

	// 3. Configure resistive touch controller pins (PC3: CS, PC5: IRQ).
	{
		let mut pc = BOARD.gpio_c.lock();
		let _ = pc.set_as_output_default(3); // Chip Select (CS)
		let _ = pc.set_as_output_default(5); // Interrupt Request (IRQ)
	}
}
