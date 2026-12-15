use crate::{Player, events::EventCarrier, villages::Offer, world::GameTime};

// List of commands
pub enum Command {
    Hunt,
    Butcher,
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
    pub fn wait(plr: &mut Player, time: &mut GameTime, event: &mut EventCarrier) {
        println!("You'll wait for 9 ticks - Better be worth it...");

        for _ in 1..10 {
            plr.simulate(time);
            plr.environmental_changes(time);
            time.advance(event);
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
            "hunt" | "ht" => Self::Hunt,
            "butcher" | "bt" => Self::Butcher,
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
            "quit" | "exit" | "q" => Self::Quit,
            "help" | "h" => Self::Help,
            "craft" | "c" => Self::Craft,
            _ => Self::Unknown,
        }
    }

    // used for the help Self
    pub fn list_all() {
        println!(
            "1. Gather Command - Lets you go out and try to gather some sticks or something.."
        );
        println!("Command: gather - g");

        println!("2. Forage Command - Same with gather but rather you find food..");
        println!("Command: forage - f");

        println!(
            "3. Wait Command - The wait command makes you skip 10 ticks (There may be consquences as the simulation still goes on)"
        );
        println!("Command: wait - w");

        println!("4. Sleep Command - Sleep and recover some exhaustion.");
        println!("Command: sleep - sp");

        println!("5. Chop Command - Chop down some wood using an axe.");
        println!("Command: chop - cp");

        println!("6. Mine Command - Mine some stone using a pickaxe.");
        println!("Command: mine - m");

        println!("7. Buy Command - Lets ya buy resources from a village using your coins.");
        println!("Command: buy - b - purchase - p");

        println!("8. Sell Command - Lets ya sell your resources to a village for some coins.");
        println!("Command: sell - s");

        println!("9. Walk Command - Travel around and possibly discover a village.");
        println!("Command: walk");

        println!(
            "10. Description Command - Shows you information about your current surroundings."
        );
        println!("Command: desc - description");

        println!("11. Eat Command - Eat food to satisfy your hunger.");
        println!("Command: eat - e");

        println!(
            "12. Craft Command - Craft tools and placements using the resources you've gathered."
        );
        println!("Command: craft - c");

        println!("13. Help Command - Shows all available commands.");
        println!("Command: help - h");

        println!("14. Status Command - Shows your current player status.");
        println!("Command: status");

        println!("15. Quit Command - It quits the game.");
        println!("Command: quit - q");
    }
}
