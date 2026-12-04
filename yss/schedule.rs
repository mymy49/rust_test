use core::arch::naked_asm;
use cortex_m_rt::exception;

use cortex_m::peripheral::{Peripherals, scb::SystemHandler, syst::SystClkSource};

pub fn initialize()
{
	if let Some(mut cp) = Peripherals::take()
	{
		cp.SYST.set_clock_source(SystClkSource::Core);
		cp.SYST.set_reload(20000); // 최대 0x00FF_FFFF (24-bit)
		cp.SYST.clear_current();
		cp.SYST.enable_interrupt();
		cp.SYST.enable_counter();

		unsafe
		{
			cp.SCB.set_priority(SystemHandler::PendSV, 0xFF);
		}
	}
}

#[exception]
fn SysTick()
{
	cortex_m::peripheral::SCB::set_pendsv();
}

#[unsafe(no_mangle)]
extern "C" fn yss_switch_context(current_sp: usize) -> usize
{
	current_sp
}

#[unsafe(naked)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn PendSV()
{
	naked_asm!(
		"mrs     r0, psp",
		"mov     r3, lr",
		"subs    r0, #36",
		"stmia   r0!, {{r3-r7}}",
		"mov     r3, r8",
		"mov     r4, r9",
		"mov     r5, r10",
		"mov     r6, r11",
		"stmia   r0!, {{r3-r6}}",
		"subs    r0, #36",

		"bl      {switch_context}",

		"adds    r0, #20",
		"ldmia   r0!, {{r3-r6}}",
		"mov     r8, r3",
		"mov     r9, r4",
		"mov     r10, r5",
		"mov     r11, r6",
		"subs    r0, #36",
		"ldmia   r0!, {{r3-r7}}",
		"mov     lr, r3",
		"adds    r0, #16",
		"msr     psp, r0",
		"bx      lr",
		switch_context = sym yss_switch_context,
	);
}

