use core::marker::PhantomData;

use crate::{
    can::{Instance, RxPin, TxPin},
    gpio::{AfType, OutputType, Pull, Speed},
    interrupt::{self, typelevel::Interrupt},
    rcc, Peri,
};

use mcan::{
    config::{TimestampPrescaler, TimestampSource},
    CanConfigurator,
};

/// Creates a new Fdcan instance, keeping the peripheral in sleep mode.
/// You must call [Fdcan::enable_non_blocking] to use the peripheral.
pub fn new_mcan<'d, T: McanInstance>(
    _peri: Peri<'d, T>,
    rx: Peri<'d, impl RxPin<T>>,
    tx: Peri<'d, impl TxPin<T>>,
    _irqs: impl interrupt::typelevel::Binding<T::IT0Interrupt, IT0InterruptHandler<T>>
        + interrupt::typelevel::Binding<T::IT1Interrupt, IT1InterruptHandler<T>>
        + 'd,
) -> CanConfigurator<'d> {
    let state = T::state();

    rx.set_as_af(rx.af_num(), AfType::input(Pull::None));
    tx.set_as_af(tx.af_num(), AfType::output(OutputType::PushPull, Speed::VeryHigh));

    rcc::enable_and_reset::<T>();

    let mut config = mcan::config::FdCanConfig::default();
    config.timestamp_source = TimestampSource::Prescaler(TimestampPrescaler::_1);

    unsafe {
        state.enter_init_mode();
        state.apply_config(&config);
    }

    rx.set_as_af(rx.af_num(), AfType::input(Pull::None));
    tx.set_as_af(tx.af_num(), AfType::output(OutputType::PushPull, Speed::VeryHigh));

    unsafe {
        T::IT0Interrupt::unpend(); // Not unsafe
        T::IT0Interrupt::enable();

        T::IT1Interrupt::unpend(); // Not unsafe
        T::IT1Interrupt::enable();
    }

    let frequency = mcan::Hertz(T::frequency().0);
    unsafe { CanConfigurator::new(state, config, frequency) }
}

pub trait McanInstance: Instance {
    fn state() -> &'static mcan::State;
}

/// Interrupt handler channel 0.
pub struct IT0InterruptHandler<T: Instance> {
    _phantom: PhantomData<T>,
}

impl<T: McanInstance> interrupt::typelevel::Handler<T::IT0Interrupt> for IT0InterruptHandler<T> {
    unsafe fn on_interrupt() {
        mcan::it0_handler(T::state());
    }
}

/// Interrupt handler channel 1.
pub struct IT1InterruptHandler<T: Instance> {
    _phantom: PhantomData<T>,
}

impl<T: McanInstance> interrupt::typelevel::Handler<T::IT1Interrupt> for IT1InterruptHandler<T> {
    unsafe fn on_interrupt() {
        mcan::it1_handler(T::state());
    }
}
