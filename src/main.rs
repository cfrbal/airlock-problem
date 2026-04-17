use std::sync::{Arc, Barrier, Mutex};
use std::thread;
use std::time::Duration;

const CYCLE_TIME: Duration = Duration::from_millis(3000);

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

fn pressurize(pressure_state: &mut PressureState) -> Result<String, String> {
    match pressure_state {
        PressureState::Pressurized => {
            *pressure_state = PressureState::Pressurized;
            Ok("Room state stayed pressurized.".to_string())
        }
        PressureState::Depressurized => {
            thread::sleep(CYCLE_TIME);
            *pressure_state = PressureState::Pressurized;
            Ok("Room state changed to pressurized".to_string())
        }
    }
}

fn depressurize(pressure_state: &mut PressureState) -> Result<String, String> {
    match pressure_state {
        PressureState::Depressurized => {
            *pressure_state = PressureState::Depressurized;
            Ok("Room state stayed depressurized.".to_string())
        }
        PressureState::Pressurized => {
            thread::sleep(CYCLE_TIME);
            *pressure_state = PressureState::Depressurized;
            Ok("Room state changed to depressurized".to_string())
        }
    }
}

fn airlock_pressurize(airlock: &mut AirlockSystem) -> Result<String, String> {
    pressurize(&mut airlock.pressure)
}

fn airlock_depressurize(airlock: &mut AirlockSystem) -> Result<String, String> {
    depressurize(&mut airlock.pressure)
}

fn request_outer(airlock: &mut AirlockSystem) -> Result<String, String> {
    let prefix = "tried to open the door but";
    match airlock.doors {
        AirlockState::Sealed => match airlock.pressure {
            PressureState::Pressurized => {
                Err("Cannot open the outer door unless depressurized".to_string())
            }
            PressureState::Depressurized => {
                airlock.doors = AirlockState::OuterOpen;
                Ok(" opened the outer door".to_string())
            }
        },
        _ => Err("Cannot open the outer door unless sealed".to_string()),
    }
}

fn close_outer(airlock: &mut AirlockSystem) -> Result<String, String> {
    let prefix = "tried to open the door but";
    match airlock.doors {
        AirlockState::OuterOpen => {
            airlock.doors = AirlockState::Sealed;
            Ok(" closed the outer door".to_string())
        },
        AirlockState::Sealed => Err("Tried to close the outer door but door was already closed".to_string()),
        _ => Err("Cannot open the inner door unless sealed".to_string()),
    }
}

fn request_inner(airlock: &mut AirlockSystem) -> Result<String, String> {
    let prefix = "tried to open the door but";
    match airlock.doors {
        AirlockState::Sealed => match airlock.pressure {
            PressureState::Depressurized => {
                Err("Cannot open the inner door unless pressurized".to_string())
            }
            PressureState::Pressurized => {
                airlock.doors = AirlockState::InnerOpen;
                Ok("has opened the inner door".to_string())
            }
        },
        _ => Err("Cannot open the inner door unless sealed".to_string()),
    }
}

fn close_inner(airlock: &mut AirlockSystem) -> Result<String, String> {
    match airlock.doors {
        AirlockState::InnerOpen => {
            airlock.doors = AirlockState::Sealed;
            Ok("has closed the inner door".to_string())
        },
        AirlockState::Sealed => Err("Tried to close the inner door but door was already closed".to_string()),
        _ => Err("Cannot open the inner door unless sealed".to_string()),
    }
}

fn operate(
    name: &str,
    airlock: &Mutex<AirlockSystem>,
    operation: impl FnOnce(&mut AirlockSystem) -> Result<String, String>,
    delay_ms: u64,
    barrier: &Barrier,
) {
    barrier.wait();
    let delay_ms = Duration::from_millis(delay_ms);
    loop {
        match airlock.try_lock() {
            Ok(mut system) => {
                let (status, msg) = match operation(&mut system) {
                    Ok(action) => ("SUCCESS", action),
                    Err(e) => ("ERROR", e),
                };

                // Capitalize astronaut name and action message
                let formatted_name = name
                    .split_whitespace()
                    .map(|w| {
                        let mut c = w.chars();
                        match c.next() {
                            None => String::new(),
                            Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" ");

                let formatted_msg = if msg.ends_with('.') {
                    msg[..1].to_uppercase() + &msg[1..]
                } else {
                    msg[..1].to_uppercase() + &msg[1..] + "."
                };

                println!(
                    "[{status}] {formatted_name}: {formatted_msg}\n    → Doors: {:?} | Pressure: {:?}\n",
                    system.doors, system.pressure
                );
                thread::sleep(delay_ms);
                thread::yield_now();
                return;
            }
            Err(_) => {
                thread::sleep(Duration::from_millis(100));
                thread::yield_now();
            }
        }
    }
}

fn main() {
    let airlock = Arc::new(Mutex::new(AirlockSystem {
        pressure: PressureState::Pressurized,
        doors: AirlockState::Sealed,
    }));
    let barrier = Arc::new(Barrier::new(2));

    let airlock1 = Arc::clone(&airlock);
    let airlock = Arc::new(Mutex::new(AirlockSystem {
        pressure: PressureState::Pressurized,
        doors: AirlockState::Sealed,
    }));
    let barrier = Arc::new(Barrier::new(2));

    let airlock1 = Arc::clone(&airlock);
    let b1 = Arc::clone(&barrier);

    let airlock2 = Arc::clone(&airlock);
    let b2 = Arc::clone(&barrier);

    println!("Initial airlock state: {:?}", airlock.lock().unwrap().doors);
    println!("Initial pressure state: {:?}", airlock.lock().unwrap().pressure);

    let handle1 = thread::spawn(move || {
        // Neil Armstrong exits the habitat
        operate("Neil Armstrong", &airlock1, request_inner, 1000, &b1); // Enter airlock from inside
        operate("Neil Armstrong", &airlock1, close_inner, 1000, &b1);   // Close inner door
        operate("Neil Armstrong", &airlock1, airlock_depressurize, 2000, &b1); // Depressurize
        operate("Neil Armstrong", &airlock1, request_outer, 2000, &b1); // Open outer door
        operate("Neil Armstrong", &airlock1, close_outer, 2000, &b1);   // Close outer door (now outside)

        // Neil Armstrong returns
        operate("Neil Armstrong", &airlock1, request_outer, 1500, &b1); // Open outer door from outside
        operate("Neil Armstrong", &airlock1, close_outer, 1500, &b1);   // Close outer door
        operate("Neil Armstrong", &airlock1, airlock_pressurize, 1800, &b1); // Pressurize
        operate("Neil Armstrong", &airlock1, request_inner, 1800, &b1); // Open inner door
        operate("Neil Armstrong", &airlock1, close_inner, 1800, &b1);   // Close inner door (now inside)
    });

    let handle2 = thread::spawn(move || {
        // Buzz Aldrin waits a bit, then exits after Neil returns
        thread::sleep(Duration::from_millis(5000));
        operate("Buzz Aldrin", &airlock2, request_inner, 1000, &b2); // Enter airlock from inside
        operate("Buzz Aldrin", &airlock2, close_inner, 1000, &b2);   // Close inner door
        operate("Buzz Aldrin", &airlock2, airlock_depressurize, 2000, &b2); // Depressurize
        operate("Buzz Aldrin", &airlock2, request_outer, 2000, &b2); // Open outer door
        operate("Buzz Aldrin", &airlock2, close_outer, 2000, &b2);   // Close outer door (now outside)

        // Buzz Aldrin returns
        operate("Buzz Aldrin", &airlock2, request_outer, 1500, &b2); // Open outer door from outside
        operate("Buzz Aldrin", &airlock2, close_outer, 1500, &b2);   // Close outer door
        operate("Buzz Aldrin", &airlock2, airlock_pressurize, 1800, &b2); // Pressurize
        operate("Buzz Aldrin", &airlock2, request_inner, 1800, &b2); // Open inner door
        operate("Buzz Aldrin", &airlock2, close_inner, 1800, &b2);   // Close inner door (now inside)
    });

    handle1.join().unwrap();
    handle2.join().unwrap();

    println!("Final airlock state: {:?}", airlock.lock().unwrap().doors);
    println!("Final pressure state: {:?}", airlock.lock().unwrap().pressure);
}