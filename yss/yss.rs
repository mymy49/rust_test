#![no_std]

use core::arch::naked_asm;

include!(concat!(env!("OUT_DIR"), "/config.rs"));

pub mod targets;
mod schedule;

unsafe extern "C"
{
	// cortex-m-rt의 link.x가 제공하는 RAM 최상단 심볼 (0x2000_3000)
	static _stack_start: u32;
}


pub fn initialize()
{
	setup_stack();

	schedule::initialize();
}

#[unsafe(naked)]
extern "C" fn setup_stack()
{
	naked_asm!(
		// 1. 인터럽트 상태 저장 후 비활성화
		"mrs r3, primask",
		"cpsid i",

		// 2. 현재 MSP(RAM 최상단 사용 중)를 PSP로 인계
		"mrs r0, msp",
		"msr psp, r0",

		// 3. Thread 모드 스택 포인터를 PSP로 전환 (CONTROL.SPSEL = 1)
		"mrs r0, control",
		"movs r1, #2",
		"orrs r0, r1",
		"msr control, r0",
		"isb",

		// 4. 새 MSP = _stack_start - YSS_PSP_SIZE (PSP 영역 바로 아래)
		"ldr r0, ={stack_start}",
		"ldr r1, ={psp_size}",
		"subs r0, r0, r1",
		"msr msp, r0",

		// 5. 인터럽트 상태 복원 후 복귀
		"msr primask, r3",
		"bx lr",
		stack_start = sym _stack_start,
		psp_size    = const YSS_PSP_SIZE,
	);
}