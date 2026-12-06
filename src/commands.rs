pub enum Commands {
    Wait,
    Help,
    Quit,
    Unknown,
}

impl Commands {
    pub fn parse_commands(input: &String) -> Commands {
        let input = input.as_str();
        match input {
            "wait" | "w" => Commands::Wait,
            "quit" | "q" => Commands::Quit,
            "help" | "h" => Commands::Help,
            _ => Commands::Unknown,
        }
    }

    pub fn list_all_commands() {
        println!(
            "1. Wait Command - The wait command makes you skip 10 ticks (There may be consquences as the simulation still goes on)"
        );
        println!("Command: wait - w");
        println!("2. Quit Command - It quits the game.");
        println!("Command: quit - q");
    }
}
