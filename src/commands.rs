use crate::{Player, villages::Offer, world::GameTime};

// List of commands
pub enum Command {
    Sleep,
    Chop,
    Mine,
    Buy,
    Sell,
    Walk,
    Description,
    Gather,
    Eat,
    Forage,
    Craft,
    Wait,
    Help,
    Quit,
    Unknown,
}

// Implementation of the enum
impl Command {
    // General Commands
    pub fn wait(plr: &mut Player, time: &mut GameTime) {
        println!("You'll wait for 9 ticks - Better be worth it...");

        for _ in 1..10 {
            plr.simulate();
            plr.environmental_changes(time);
            time.advance();
        }
        println!("Damn, that was a quick wait.. You okay there bud?");
    }

    pub fn desc(plr: &mut Player) -> &str {
        match &plr.village {
            Some(v) => v.get_description(),
            None => "You're not in a village now are you?",
        }
    }

    // parsing the enum with an input
    pub fn parse(input: &str) -> Self {
        match input {
            "sleep" | "sp" => Self::Sleep,
            "chop" | "cp" => Self::Chop,
            "mine" | "m" => Self::Mine,
            "buy" | "b" | "purchase" | "p" => Self::Buy,
            "sell" | "s" => Self::Sell,
            "walk" => Self::Walk,
            "desc" | "description" => Self::Description,
            "forage" | "f" => Self::Forage,
            "gather" | "g" => Self::Gather,
            "eat" | "e" => Self::Eat,
            "wait" | "w" => Self::Wait,
            "quit" | "q" => Self::Quit,
            "help" | "h" => Self::Help,
            "craft" | "c" => Self::Craft,
            _ => Self::Unknown,
        }
    }

    // used for the help Self
    pub fn list_all() {
        println!("1. Gather Command - Lets ya go out and try to gather some sticks or something..");
        println!("Command: gather - g");
        println!("2. Forage Command - Same with gather but rather you find food..");
        println!("Command: forage - f");
        println!(
            "3. Wait Command - The wait command makes you skip 10 ticks (There may be consquences as the simulation still goes on)"
        );
        println!("Command: wait - w");
        println!("4. Quit Command - It quits the game.");
        println!("Command: quit - q");
    }
}
