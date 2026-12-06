use rand::RngExt;
use std::io::{self};
use std::process::Command;

mod commands;
use commands::Commands;

mod plr;

fn start() {
    println!(
        "I have woken up, in the middle of nowhere. There are no civilizations, There is nothing."
    );

    println!("...");

    println!("There is blood dripping from my forehead");
    println!("Did someone hit me?");

    println!("...");
    println!("What am i supposed to do?");

    println!("I should survive.");
    println!("...");
}

fn main() {
    start();

    println!("The help command should show you every command you need");
    println!("...");

    loop {
        let mut input = String::new();

        println!("Enter your following action - ");

        io::stdin().read_line(&mut input).unwrap();

        let input = input.trim().to_lowercase();

        if input.is_empty() {
            println!("An empty input, please enter a valid command.");
            continue;
        }

        match Commands::parse_commands(&input) {
            Commands::Wait => {}
            Commands::Help => Commands::list_all_commands(),
            Commands::Quit => {
                println!("Story for another time.");
                break;
            }
            Commands::Unknown => {
                println!("Unknown command.");
            }
        }
    }
}
