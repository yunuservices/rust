//@ run-rustfix
#![no_std]
#![crate_type = "lib"]

pub fn foo() -> Result<i32, ()> {
    0
    //~^ ERROR mismatched types
}
