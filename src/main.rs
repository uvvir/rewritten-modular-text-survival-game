use rand::RngExt;
use std::io::Write;
use std::io::{self};

mod commands;
use commands::Command;

mod plr;
mod states;
use plr::Player;
use plr::PlayerBuilder;

mod world;
use world::GameTime;

use crate::crafting::Craft;
use crate::world::Phases;

mod crafting;
mod villages;

fn start() {
    println!(
        "I have woken up, in the middle of nowhere. There are no civilizations, There is nothing."
    );

    println!("...");

    println!("There is blood dripping from my forehead");
    println!("Did someone hit me?");

    println!("...");
    println!("What am i supposed to do?");
    println!("...");
}

// as a last add, i'll probably be adding Events and mobs to fight
fn main() {
    let mut plr = Player::new();
    let craft_sys = Craft::new();

    let mut time = GameTime::new(0, 12, 1, Phases::Day);
    start();

    println!("The help command should show you every command you need");
    println!("...");

    let stdin = io::stdin();
    let mut stdout = io::stdout();
    let mut input = String::new();

    loop {
        time.advance();

        let (day, hour) = time.get_time();

        if plr.is_dead() {
            println!("You're dead - Woops");
            break;
        };

        //plr.debugmode();
        plr.environmental_changes(&time);
        plr.simulate();
        plr.list_status();

        println!("Current time: Day: {}, Hour: {}", day, hour);
        println!("{}", time.get_phase().parse());

        print!("Enter your following action - ");
        stdout.flush().unwrap();

        input.clear();
        stdin.read_line(&mut input).unwrap();

        let input = input.trim().to_lowercase();

        if input.is_empty() {
            println!("An empty input, please enter a valid command.");
            continue;
        }

        match Command::parse(&input) {
            Command::Sleep => plr.sleep(&mut time),
            Command::Chop => plr.chop(&stdin),
            Command::Mine => plr.mining(&stdin),
            Command::Buy => plr.purchase(&stdin),
            Command::Sell => plr.sell(&stdin),
            Command::Eat => plr.eat(&stdin),
            Command::Gather => plr.gather(),
            Command::Forage => plr.forage(),
            Command::Walk => plr.walk(&mut time),
            Command::Craft => craft_sys.craft(&mut plr, &stdin),
            Command::Wait => Command::wait(&mut plr, &mut time),
            Command::Help => Command::list_all(),
            Command::Description => println!("{}", Command::desc(&mut plr)),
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
