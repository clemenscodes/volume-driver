#![no_std]

extern crate alloc;

pub mod disk_area;
pub mod physical_volume_label;

mod error;

pub use error::Error;
