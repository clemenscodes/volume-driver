#![no_std]

extern crate alloc;

pub mod linear_volume;
pub mod logical_volume;
pub mod mapping;
pub mod physical_volume;
pub mod run;
pub mod segment;
pub mod segment_layout;
pub mod stripe;
pub mod visibility;
pub mod volume_group;

mod error;
#[cfg(test)]
mod fixture;

pub use error::Error;
