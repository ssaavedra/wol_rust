use clap::Parser;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Read;
use wake_on_lan;

// Allow either raw MAC addresses or a computer from a config file containing the mac address in a json file
#[derive(Parser, Debug)]
#[clap(author, version, about, long_about = None)]
struct Cmd {
    /// The MAC address to wake up, in the format "XX:XX:XX:XX:XX:XX"
    #[clap(short, long)]
    mac: Option<String>,

    /// The name of the computer to wake up, as defined in the config file
    #[clap(short, long)]
    computer: Option<String>,

    /// The path to the config file containing MAC addresses
    #[clap(short = 'f', long, default_value = "config.json")]
    config_file: String,
}

#[derive(Serialize, Deserialize, Debug)]
struct ConfigFile {
    computers: std::collections::HashMap<String, String>,
}

fn read_config(file_path: &str) -> ConfigFile {
    let mut file = File::open(file_path).expect("Unable to open config file");
    let mut contents = String::new();
    file.read_to_string(&mut contents)
        .expect("Unable to read config file");

    serde_json::from_str(&contents).expect("Unable to parse config file")
}

fn main() {
    let cmd = Cmd::parse();

    // Get the MAC address from the command line arguments or from the config file
    let mac_str = if let Some(mac) = cmd.mac {
        mac
    } else if let Some(computer) = cmd.computer {
        let config = read_config(&cmd.config_file);
        config.computers.get(&computer).cloned().unwrap_or_else(|| {
            eprintln!("Computer '{}' not found in config file '{}'", computer, cmd.config_file);
            std::process::exit(1);
        })
    } else {
        eprintln!("Please provide either a MAC address or a computer name.");
        std::process::exit(1);
    };

    // Convert the mac string to a u8 array
    let mac: Vec<u8> = mac_str
        .split(':')
        .map(|s| u8::from_str_radix(s, 16).expect("Invalid MAC address format"))
        .collect();

    // Convert the Vec<u8> to an array of 6 bytes
    let mac: [u8; 6] = mac.try_into().expect("Failed to convert Vec<u8> to [u8; 6]");

    // Send the Wake-on-LAN packet
    match wake_on_lan::MagicPacket::new(&mac).send() {
        Ok(_) => println!("Wake-on-LAN packet sent to {:?}", mac),
        Err(e) => {
            eprintln!("Failed to send Wake-on-LAN packet: {}", e);
            std::process::exit(1);
        }
    }
}
