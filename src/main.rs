use rdev::{listen, Event, EventType, Key};
use enigo::{Enigo, KeyboardControllable};
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use std::thread;
use std::time::Duration;

fn main() {
    println!("Enter Key Spammer Started!");
    println!("Press Right Control to toggle on/off");
    println!("Press Ctrl+C to exit");
    
    let is_active = Arc::new(AtomicBool::new(false));
    let is_active_clone = Arc::clone(&is_active);
    
    let spammer_handle = thread::spawn(move || {
        let mut enigo = Enigo::new();
        
        loop {
            if is_active_clone.load(Ordering::Relaxed) {
                enigo.key_click(enigo::Key::Return);
                thread::sleep(Duration::from_nanos(1));
            } else {
                thread::sleep(Duration::from_nanos(10));
            }
        }
    });
    
    let toggle_state = Arc::clone(&is_active);
    
    if let Err(error) = listen(move |event: Event| {
        match event.event_type {
            EventType::KeyPress(Key::ControlRight) => {
                let old = toggle_state.fetch_xor(true, Ordering::Relaxed);
                let status = if !old { "ON" } else { "OFF" };
                println!("Enter Spammer: {}", status);
            }
            _ => {}
        }
    }) {
        eprintln!("Error listening for events: {:?}", error);
    }
    
    let _ = spammer_handle.join();
}