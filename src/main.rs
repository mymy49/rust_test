// Copyright (c) 2026 Yoon-Ki Hong
//
// This file is subject to the terms and conditions of the MIT License.
// See the file "LICENSE" in the main directory of this archive for more details.

//! Bare-metal YSS RTOS example application for the NuMicro M251KG6AE (Cortex-M23).
//!
//! Demonstrates kernel initialization (MSP/PSP separation, dynamic heap setup,
//! and SysTick/PendSV preemptive scheduling) and spawning multiple threads via
//! [`yss::Thread::add`].
//!
//! # Notes
//!
//! - Target MCU: Nuvoton M251KG6AE (256 KB Flash, 32 KB RAM)
//! - Author: Yoon-Ki Hong

#![no_std]
#![no_main]

mod bsp;

use core::ffi::c_void;
use core::ptr;
use cortex_m_rt::entry;
use yss::Thread;
use yss::drv::Gpio;
use yss_nuvoton::instance::GPIO_B;

/// Performs a simple busy-wait software delay for the specified number of iterations.
///
/// Emits a processor spin-loop hint on each iteration so the compiler does not
/// optimize the loop away while still allowing preemptive SysTick/PendSV interrupts.
///
/// # Arguments
///
/// * `count` - Number of spin-loop iterations to wait.
///
/// # Notes
///
/// - Author: Yoon-Ki Hong
#[inline(never)]
fn busy_delay(count: u32)
{
	for _ in 0..count
	{
		// Emit a CPU spin-loop hint (ARM YIELD) to prevent the compiler from eliding the loop.
		core::hint::spin_loop();
	}
}

/// Example worker thread that periodically toggles the on-board red LED (`PB14`).
///
/// Alternates `PB14` between logic high (LED off) and logic low (LED on) with a
/// software [`busy_delay`] between transitions to demonstrate GPIO output control
/// under preemptive thread scheduling.
///
/// # Arguments
///
/// * `_arg` - Unused thread argument pointer.
///
/// # Notes
///
/// - Author: Yoon-Ki Hong
extern "C" fn thread_worker(_arg: *mut c_void)
{
	loop
	{
		// Wait, then drive PB14 high (turn off active-low red LED).
		busy_delay(5_000);
		GPIO_B.set_output(14, true);

		// Wait, then drive PB14 low (turn on active-low red LED).
		busy_delay(5_000);
		GPIO_B.set_output(14, false);
	}
}

/// Example worker thread that receives a mutable pointer to a shared `u32` counter.
///
/// Dereferences `arg` as a `*mut u32` and increments the pointed-to counter using
/// volatile accesses so the update is observable from `main()` across context switches.
///
/// # Arguments
///
/// * `arg` - Pointer to a `u32` counter owned by the caller with `'static` lifetime.
///
/// # Notes
///
/// - Author: Yoon-Ki Hong
extern "C" fn thread_with_arg(arg: *mut c_void)
{
	let shared = arg as *mut u32;

	loop
	{
		// Increment the shared counter with volatile access for cross-thread visibility.
		unsafe
		{
			let val = ptr::read_volatile(shared);
			ptr::write_volatile(shared, val.wrapping_add(1));
		}
	}
}

/// Application entry point invoked by `cortex-m-rt` after hardware reset.
///
/// Initializes the YSS kernel, spawns two worker threads, waits until `thread_with_arg`
/// increments the shared counter past a threshold, removes `t2` via [`Thread::remove`],
/// and enters the idle main thread loop.
///
/// # Notes
///
/// - Author: Yoon-Ki Hong
#[entry]
fn main() -> !
{
	// Initialize stack split (PSP/MSP), global heap, and preemptive scheduler.
	yss::initialize();

	// Initialize board-level GPIO pins and peripherals.
	bsp::initialize();

	// Turn on the on-board red LED (PB14 is active-low on NuMaker-M251KG).
	GPIO_B.set_output(14, false);

	// Add a thread without an argument (512-byte stack, signal_lock = false).
	let _t1 = Thread::add(thread_worker, ptr::null_mut(), 512, false)
		.expect("Failed to create thread 1");

	// Add a thread with a pointer argument to a static counter.
	static mut COUNTER: u32 = 0;
	let counter_ptr = ptr::addr_of_mut!(COUNTER);
	let t2 = Thread::add(thread_with_arg, counter_ptr as *mut c_void, 512, false)
		.expect("Failed to create thread 2");

	// Let thread 2 run until the shared counter reaches at least 100.
	while unsafe { ptr::read_volatile(counter_ptr) } < 100
	{
		Thread::r#yield();
	}

	// Remove thread 2 and free its stack; COUNTER should stop incrementing afterward.
	t2.remove().expect("Failed to remove thread 2");

	// Keep the main thread alive as part of the round-robin scheduling loop.
	loop
	{

	}
}
