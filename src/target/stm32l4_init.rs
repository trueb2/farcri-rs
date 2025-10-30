//! STM32L4-specific initialization (clock setup)

use cortex_m::peripheral::SYST;

pub fn init(syst: SYST) {
    // Configure clock to 80 MHz using HSI16 and PLL
    unsafe {
        let rcc = &(*stm32l4::stm32l4x6::RCC::ptr());
        let flash = &(*stm32l4::stm32l4x6::FLASH::ptr());
        let pwr = &(*stm32l4::stm32l4x6::PWR::ptr());

        // Enable PWR clock
        rcc.apb1enr1.modify(|_, w| w.pwren().set_bit());
        
        // Set voltage scaling to range 1 (high performance)
        pwr.cr1.modify(|_, w| w.vos().bits(0b01));
        while pwr.sr2.read().vosf().bit_is_set() {}

        // Configure Flash latency for 80 MHz
        flash.acr.modify(|_, w| w.latency().bits(4));

        // Enable HSI16
        rcc.cr.modify(|_, w| w.hsion().set_bit());
        while rcc.cr.read().hsirdy().bit_is_clear() {}

        // Configure PLL: HSI16 / 2 * 10 / 2 = 80 MHz
        rcc.pllcfgr.modify(|_, w| {
            w.pllsrc().bits(0b10) // HSI16 as source
                .pllm().bits(0) // /1
                .plln().bits(10) // *10
                .pllr().bits(0b00) // /2
                .pllren().set_bit() // Enable PLLR output
        });

        // Enable PLL
        rcc.cr.modify(|_, w| w.pllon().set_bit());
        while rcc.cr.read().pllrdy().bit_is_clear() {}

        // Switch system clock to PLL
        rcc.cfgr.modify(|_, w| w.sw().bits(0b11)); // PLL as system clock
        while rcc.cfgr.read().sws().bits() != 0b11 {}
    }

    // Now initialize SysTick with the 80 MHz clock
    crate::target::cortex_m_time::init(syst);
}

