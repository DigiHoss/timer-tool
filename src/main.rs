// this program is a timer tool
// you should just enter duration in format of hours minutes secons and the program will get back to you after timeout

/// Brings commonly used standard library items into scope:
/// - `io` for input/output operations (e.g., reading from stdin),
/// - `thread` for spawning and managing threads,
/// - `time::Duration` for representing time intervals (e.g., sleep durations).
///
/// These imports are typically used together to implement a simple timer tool that
/// reads user input, waits for a specified duration, and then resumes execution.
use std::{io::{self, Write}, thread, time::Duration};      

fn main() {
    println!("-----------Timer Tool program-----------");
    println!("Enter the timer duration (format : hours minutes secons)");

    let duration: (u64, u64, u64) = match get_timer_input() {
        Some(dur,) => dur,
        None => {
            println!("Invalid duration input, please follow the format (e.g, 1 30 20 for 1 hour, 30 miniutes abd 20 seconds)");
            return;
    } 
    };

    println!("Timer set for : {} hours, {} minutes, {} seconds", duration.0, duration.1, duration.2);

    start_timer(duration.0, duration.1, duration.2);

    println!("Time's is up!");


}

// the user input is String type : "0 30 30" => 03030 after trim() and parse to integer

// get timer duration from the user for hours, minutes and seconds
fn get_timer_input() -> Option<(u64, u64, u64)> {
    let mut input: String = String::new();


    io::stdin().read_line(&mut input).expect("Failed to read input");

    let parts: Vec<&str> = input.trim().split_whitespace().collect();
    
    if parts.len() != 3 {
        return None;
    }

    let hours = parts[0].parse::<u64>().ok()?;
    let minutes = parts[1].parse::<u64>().ok()?;
    let seconds = parts[2].parse::<u64>().ok()?;

    Some((hours, minutes, seconds))


}

fn start_timer(hours:u64, minutes: u64, seconds: u64) {
    let duration: u64 = hours * 3600 + minutes * 60 + seconds;
    for i in (0..=duration).rev() {
        let hours = i / 3600;
        let minutes = (i % 3600) / 60;
        let seconds = i % 60;

        print!("\rTime Remaining: {:02}:{:02}:{:02}", hours, minutes, seconds);

        io::stdout().flush().unwrap(); // Calls the global stdout handle, flushes any buffered output so it's written to the OS/device now.
                                       // flush() returns Result; unwrap() will panic if the flush fails.
                                       // Note: stdout is a LineWriter wrapped in locks/cells (see provided stdout()), so flush forces any buffered line/data out.

        thread::sleep(Duration::from_secs(1)); // Blocks/suspends the current thread for at least 1 second.
                                                // Duration::from_secs(1) constructs a Duration with secs = 1 and nanos = 0
    }

    println!(); // Move to a new line after the countdown ends

}