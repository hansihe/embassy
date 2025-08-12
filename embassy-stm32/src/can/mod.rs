//! Controller Area Network (CAN)
#![macro_use]

#[cfg_attr(can_bxcan, path = "bxcan/mod.rs")]
#[cfg_attr(any(can_fdcan_v1, can_fdcan_h7), path = "fdcan.rs")]
mod _version;
pub use _version::*;

mod common;
pub mod enums;
pub mod frame;
pub mod util;

pub use frame::Frame;

mod mcan_impl;
pub use mcan;
pub use mcan_impl::{
    new_mcan, IT0InterruptHandler as McanIT0InterruptHandler, IT1InterruptHandler as McanIT1InterruptHandler,
};
