use std::io::{self, Write};
use std::collections::HashMap;

struct Device {
    name: String,
    mac: String,
    ip: String
}
struct Packet<T> {
    sender: String,
    receiver: String,
    content: Vec<T>,
}


fn main() {
    // Creating the routing table
    let mut routing_table: HashMap<u32,String> = HashMap::new();
    // List of devices
    let mut devices: Vec<Device> = Vec::new();
    // Main App Loop
    loop {
        println!("=== RUST NET SWITCH SIM ===");
        println!("1) Inspect Routing Table");
        println!("2) Create new device");
        println!("3) Send packet\n");
        let input_var:i32 = input_num("");
        match input_var {
            1 => {
                // INSPECT ROUTING TABLE
            },
            2 => {
                // CREATE NEW DEVICE
            },
            3 => {
                // SEND PACKET
            },
            _ => {
                // NON MATCHES
                println!("That is not a valid option! ")
            }

            }

        }

    }


// Helper function to take input and return string
fn input_str(print: &str) -> String{
    // Print message
    println!("{}",print);
    // Create storage variable
    let mut input_str = String::new();
    // Read input
    io::stdin()
        .read_line(&mut input_str)
        .expect("Failed to read line");
    // Return input
    input_str.trim().to_string()
}

// Helper function to take input and return integer
fn input_num(prompt: &str) -> i32 {
    // Enter Loop
    loop {
        // Print message
        print!("{} ", prompt);
        io::stdout().flush().ok();
        // Create storage variable
        let mut input_str = String::new();
        // Try and read input
        if let Err(_) = io::stdin().read_line(&mut input_str) {
            println!("Couldn't read input. Please try again.");
            continue;
        }
        // Trim it
        let trimmed = input_str.trim();
        // Convert it to an integer
        match trimmed.parse::<i32>() {
            Ok(n) => return n,
            Err(_) => println!("`\nInvalid input: `{}`. Please enter a whole number.", trimmed),
        }
    }
}