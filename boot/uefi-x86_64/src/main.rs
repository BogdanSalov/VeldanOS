#![no_main]
#![no_std]

use uefi::prelude::*;

#[entry]
fn main() -> Status {
    // Fail closed until the complete CHP producer and entry transition exist.
    Status::UNSUPPORTED
}
