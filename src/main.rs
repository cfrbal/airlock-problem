#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Position {
    Inside,
    Airlock,
    Outside,
}

struct Astronaut {
    name: &'static str,
    position: Position,
}

impl Astronaut {
    fn try_entry(&mut self, airlock: &Mutex<AirlockSystem>, barrier: &Barrier) {
        loop {
            match self.position {
                Position::Outside => {
                    // Try to depressurize
                    operate(self.name, airlock, airlock_depressurize, 500, barrier);
                    // Try to open outer door
                    let mut entered = false;
                    loop {
                        operate(self.name, airlock, request_outer, 500, barrier);
                        let state = airlock.lock().unwrap();
                        if let AirlockState::OuterOpen = state.doors {
                            entered = true;
                        }
                        drop(state);
                        if entered { break; }
                        thread::sleep(Duration::from_millis(200));
                        thread::yield_now();
                    }
                    self.position = Position::Airlock;
                    // Only close outer door if it's open
                    let state = airlock.lock().unwrap();
                    if let AirlockState::OuterOpen = state.doors {
                        drop(state);
                        operate(self.name, airlock, close_outer, 500, barrier);
                    } else {
                        drop(state);
                    }
                }
                Position::Airlock => {
                    // Try to pressurize
                    let mut pressurized = false;
                    loop {
                        operate(self.name, airlock, airlock_pressurize, 500, barrier);
                        let state = airlock.lock().unwrap();
                        if let PressureState::Pressurized = state.pressure {
                            pressurized = true;
                        }
                        drop(state);
                        if pressurized { break; }
                        thread::sleep(Duration::from_millis(200));
                        thread::yield_now();
                    }
                    // Try to open inner door, with debug output
                    let mut entered = false;
                    loop {
                        {
                            let state = airlock.lock().unwrap();
                            println!("[{}][DEBUG] Before request_inner: Doors: {:?} | Pressure: {:?}", self.name, state.doors, state.pressure);
                        }
                        operate(self.name, airlock, request_inner, 500, barrier);
                        {
                            let state = airlock.lock().unwrap();
                            println!("[{}][DEBUG] After request_inner: Doors: {:?} | Pressure: {:?}", self.name, state.doors, state.pressure);
                            if let AirlockState::InnerOpen = state.doors {
                                entered = true;
                            }
                        }
                        if entered { break; }
                        thread::sleep(Duration::from_millis(200));
                        thread::yield_now();
                    }
                    self.position = Position::Inside;
                    // Only close inner door if it's open
                    let state = airlock.lock().unwrap();
                    if let AirlockState::InnerOpen = state.doors {
                        drop(state);
                        operate(self.name, airlock, close_inner, 500, barrier);
                    } else {
                        drop(state);
                    }
                    break;
                }
                Position::Inside => {
                    println!("[{}] Already inside", self.name);
                    break;
                }
            }
        }
    }

    fn try_exit(&mut self, airlock: &Mutex<AirlockSystem>, barrier: &Barrier) {
        loop {
            match self.position {
                Position::Inside => {
                    // Try to open inner door
                    let mut entered = false;
                    loop {
                        operate(self.name, airlock, request_inner, 500, barrier);
                        let state = airlock.lock().unwrap();
                        if let AirlockState::InnerOpen = state.doors {
                            entered = true;
                        }
                        drop(state);
                        if entered { break; }
                        thread::sleep(Duration::from_millis(200));
                        thread::yield_now();
                    }
                    self.position = Position::Airlock;
                    // Only close inner door if it's open
                    let state = airlock.lock().unwrap();
                    if let AirlockState::InnerOpen = state.doors {
                        drop(state);
                        operate(self.name, airlock, close_inner, 500, barrier);
                    } else {
                        drop(state);
                    }
                }
                Position::Airlock => {
                    // Try to depressurize
                    operate(self.name, airlock, airlock_depressurize, 500, barrier);
                    // Try to open outer door
                    let mut exited = false;
                    loop {
                        operate(self.name, airlock, request_outer, 500, barrier);
                        let state = airlock.lock().unwrap();
                        if let AirlockState::OuterOpen = state.doors {
                            exited = true;
                        }
                        drop(state);
                        if exited { break; }
                        thread::sleep(Duration::from_millis(200));
                        thread::yield_now();
                    }
                    self.position = Position::Outside;
                    // Only close outer door if it's open
                    let state = airlock.lock().unwrap();
                    if let AirlockState::OuterOpen = state.doors {
                        drop(state);
                        operate(self.name, airlock, close_outer, 500, barrier);
                    } else {
                        drop(state);
                    }
                    break;
                }
                Position::Outside => {
                    println!("[{}] Already outside", self.name);
                    break;
                }
            }
        }
    }
}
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
    if let AirlockState::Sealed = airlock.doors {
        pressurize(&mut airlock.pressure)
    } else {
        Err("Cannot change pressure unless doors are sealed".to_string())
    }
}

fn airlock_depressurize(airlock: &mut AirlockSystem) -> Result<String, String> {
    if let AirlockState::Sealed = airlock.doors {
        depressurize(&mut airlock.pressure)
    } else {
        Err("Cannot change pressure unless doors are sealed".to_string())
    }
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
    println!("[DEBUG][request_inner] Called with Doors: {:?} | Pressure: {:?}", airlock.doors, airlock.pressure);
    let prefix = "tried to open the door but";
    let result = match airlock.doors {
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
    };
    println!("[DEBUG][request_inner] Returning: {:?}", result);
    result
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

    let mut neil = Astronaut { name: "Neil Armstrong", position: Position::Outside };
    let mut buzz = Astronaut { name: "Buzz Aldrin", position: Position::Inside };

    let airlock1 = Arc::clone(&airlock);
    let b1 = Arc::clone(&barrier);
    let airlock2 = Arc::clone(&airlock);
    let b2 = Arc::clone(&barrier);

    println!("Initial airlock state: {:?}", airlock.lock().unwrap().doors);
    println!("Initial pressure state: {:?}", airlock.lock().unwrap().pressure);

    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    let finished = Arc::new(AtomicUsize::new(0));
    let finished1 = finished.clone();
    let finished2 = finished.clone();

    let handle1 = thread::spawn(move || {
        b1.wait();
        neil.try_entry(&airlock1, &b1);
        println!("[Neil Armstrong] Final position: {:?}", neil.position);
        finished1.fetch_add(1, Ordering::SeqCst);
    });

    let handle2 = thread::spawn(move || {
        b2.wait();
        buzz.try_exit(&airlock2, &b2);
        println!("[Buzz Aldrin] Final position: {:?}", buzz.position);
        finished2.fetch_add(1, Ordering::SeqCst);
    });

    // Wait until both astronauts are finished
    while finished.load(Ordering::SeqCst) < 2 {
        std::thread::sleep(std::time::Duration::from_millis(100));
    }

    handle1.join().unwrap();
    handle2.join().unwrap();

    println!("Final airlock state: {:?}", airlock.lock().unwrap().doors);
    println!("Final pressure state: {:?}", airlock.lock().unwrap().pressure);
}