use crate::{Player, world::GameTime};

// List of commands
pub enum Command {
    Wait,
    Help,
    Quit,
    Unknown,
}

// Implementation of the enum
impl Command {
    // Player Commands
    pub fn wait(plr: &mut Player, time: &mut GameTime) {
        println!("You'll wait for 10 ticks - Better be worth it...");

        for _ in 1..10 {
            plr.simulate();
            plr.environmental_changes(time);
            time.advance();
        }
        println!("Damn, that was a quick wait.. You okay there bud?");
    }

    // parsing the enum with an input
    pub fn parse(input: &str) -> Command {
        match input {
            "wait" | "w" => Command::Wait,
            "quit" | "q" => Command::Quit,
            "help" | "h" => Command::Help,
            _ => Command::Unknown,
        }
    }

    // used for the help command
    pub fn list_all() {
        println!(
            "1. Wait Command - The wait command makes you skip 10 ticks (There may be consquences as the simulation still goes on)"
        );
        println!("Command: wait - w");
        println!("2. Quit Command - It quits the game.");
        println!("Command: quit - q");
    }
}
