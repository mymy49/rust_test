#![no_std]
#![no_main]

use core::panic::PanicInfo;
use cortex_m_rt::entry;

#[entry]
fn systemInit() -> ! 
{
    loop 
    {
        main();
    }
}

fn main()
{

}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

