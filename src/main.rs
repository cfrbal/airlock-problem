use std::sync::{Arc, Barrier, Mutex};
use std::thread;
use std::time::Duration;

#[derive(Debug)]
enum AirlockState {
    OuterOpen,
    InnerOpen,
    Sealed,
}

#[derive(Debug)]
enum PressureState {
    Pressurized,
    Depressurized,    
}


fn main() {
    println!("Hello, world!");
}
