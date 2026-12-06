use rand::RngExt;
use std::io::Write;
use std::io::{self};

mod commands;
use commands::Command;

mod plr;
mod states;
use plr::Player;
use plr::PlayerBuilder;

use crate::states::State;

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
    let mut plr = PlayerBuilder::new().set_default_hunger(100).build();

    start();

    println!("The help command should show you every command you need");
    println!("...");

    let stdin = io::stdin();
    let mut stdout = io::stdout();
    let mut input = String::new();

    loop {
        if plr.is_dead() {
            println!("You're dead - Woops");
            break;
        };

        // plr.debugmode();
        plr.simulate();
        plr.list_status();

        print!("Enter your following action - ");
        stdout.flush().unwrap();

        input.clear();
        stdin.read_line(&mut input).unwrap();

        if input.is_empty() {
            println!("An empty input, please enter a valid command.");
            continue;
        }

        match Command::parse(&input.trim().to_lowercase()) {
            Command::Wait => Command::wait(&mut plr),
            Command::Help => Command::list_all(),
            Command::Quit => {
                println!("Story for another time.");
                break;
            }
            Command::Unknown => {
                println!("Unknown command.");
            }
        }
    }
}
