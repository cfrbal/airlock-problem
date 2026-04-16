use std::sync::{Arc, Barrier, Mutex};
use std::thread;
use std::time::Duration;

const CYCLE_TIME: Duration = 1000;

#[derive(Debug)]
enum AirlockState {
    OuterOpen,
    InnerOpen,
    Sealed,
    Cycling,
}

#[derive(Debug)]
enum PressureState {
    Pressurized,
    Depressurized,    
}

struct AirlockSystem {
    pressure: PressureState,
    doors: AirlockState,
}

fn pressurize (pressure_state: &mut PressureState) -> Result<String, String> {
    match pressure_state {
        PressureState::Pressurized => {
            *pressure_state = PressureState::Pressurized;
            Ok("Room state stayed pressurized.")
        },
        PressureState::Depressurized => {
            thread::sleep(CYCLE_TIME);
            *pressure_state = PressureState::Pressurized;
            Ok("Room state changed to pressurized")
        }
        _ => Err("Unknown pressure state".to_string()),
    }
}

fn depressurize (pressure_state: &mut PressureState) -> Result<String, String> {
    match pressure_state {
        PressureState::Depressurized => {
            *pressure_state = PressureState::Depressurized;
            Ok("Room state stayed depressurized.")
        },
        PressureState::Pressurized => {
            thread::sleep(CYCLE_TIME);
            *pressure_state = PressureState::Depressurized;
            Ok("Room state changed to depressurized")
        }
        _ => Err("Unknown pressure state".to_string()),
    }
}

fn request_outer (airlock: &mut AirlockSystem) -> Result<String, String> {
    let prefix = "tried to open the door but";
    match airlock.AirlockState {
        AirlockState::Sealed => {
            match airlock.pressure {
                PressureState::Pressurized => {
                    depressurize(airlock.PressureState);
                    *airlock.AirlockState = AirlockState;
                    Ok("Depressurized and opened the outer door".to_string())
                }
                PressureState::Depressurized => {
                    *airlock.AirlockState = AirlockState::OuterOpen;
                    Ok("has opened the outer door".to_string())
                }
                _ => Err("Cannot open the outer door unless sealed")
            }
        }
    }
}

fn main() {
    // let airlock = Arc::new(Mutex::new(AirlockState::Sealed));
    // let barrier = Arc::new(Barrier::new(2));


    println!("Hello, world!");
}
