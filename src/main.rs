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

mod events;

use crate::crafting::Craft;
use crate::events::EventCarrier;
use crate::world::Phases;

mod crafting;
mod villages;

fn start() {
    std::process::Command::new("clear")
        .status()
        .expect("Failed to run clear");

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


// add randomizations to villages
fn main() {
    let mut plr = PlayerBuilder::new()
        .set_default_food(25)
        .set_default_wood(40)
        .set_default_stone(15)
        .set_default_coins(45)
        .build();
    let craft_sys = Craft::new();

    let mut event = EventCarrier::new();

    let mut time = GameTime::new(1, 6, 1, Phases::Day);
    start();

    println!("The help command should show you every command you need");
    println!("...");

    let stdin = io::stdin();
    let mut stdout = io::stdout();
    let mut input = String::new();

    loop {
        time.advance(&mut event);

        let (day, hour) = time.get_time();

        if plr.is_dead() {
            println!("You're dead - Woops");
            break;
        };

        plr.environmental_changes(&time);
        plr.simulate(&mut time);
        plr.list_status();

        println!("Current Time: Day: {}, Hour: {}", day, hour);
        println!("Current Phase: {}", time.get_phase().parse());
        println!("Current Event: {}", time.get_current_event().parse());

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
            Command::Hunt => plr.hunt(&stdin, &mut time, &mut event),
            Command::Butcher => plr.butcher(&stdin),
            Command::Sleep => plr.sleep(&mut time, &mut event),
            Command::Chop => plr.chop(&stdin),
            Command::Mine => plr.mining(&stdin),
            Command::Buy => plr.purchase(&stdin),
            Command::Sell => plr.sell(&stdin),
            Command::Eat => plr.eat(&stdin),
            Command::Gather => plr.gather(),
            Command::Forage => plr.forage(),
            Command::Walk => plr.walk(&mut time, &mut event),
            Command::Craft => craft_sys.craft(&mut plr, &stdin),
            Command::Wait => Command::wait(&mut plr, &mut time, &mut event),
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
