use crate::Player;
use crate::io::Stdin;

#[derive(Clone, PartialEq, Eq)]
pub enum ItemKind {
    Wood,
    Food,
    Stone,
    Unknown,
}

#[derive(Clone)]
pub enum RecipeKind {
    Tool,
    Placements,
}

#[derive(Clone)]
pub struct Recipe {
    pub call: String,
    pub kind: RecipeKind,
    ingredients: Vec<(ItemKind, i32)>,
    pub durable_ticks: i32,
}

pub struct Craft {
    crecipes: Vec<Recipe>,
}

impl Recipe {
    pub fn deteriorate(&mut self) {
        self.durable_ticks -= 1;
    }
}

impl RecipeKind {
    pub fn parse(&self) -> &str {
        match self {
            Self::Placements => "Placements",
            Self::Tool => "Tools",
        }
    }
}

impl ItemKind {
    pub fn parse(&self) -> &str {
        match self {
            Self::Wood => "Wood",
            Self::Food => "Food",
            Self::Stone => "Stone",
            _ => "Unknown",
        }
    }

    pub fn translate(input: &str) -> Self {
        match input {
            "wood" => Self::Wood,
            "food" => Self::Food,
            "stone" => Self::Stone,
            _ => Self::Unknown,
        }
    }
}

// pardon the format, it's auto.
impl Craft {
    pub fn new() -> Self {
        Self {
            crecipes: vec![
                Recipe {
                    call: String::from("campfire"),
                    kind: RecipeKind::Placements,
                    ingredients: vec![(ItemKind::Wood, 10)],
                    durable_ticks: 15,
                },
                Recipe {
                    call: String::from("bed"),
                    kind: RecipeKind::Placements,
                    ingredients: vec![(ItemKind::Wood, 30)],
                    durable_ticks: 100,
                },
                Recipe {
                    call: String::from("axe"),
                    kind: RecipeKind::Tool,
                    ingredients: vec![(ItemKind::Wood, 15), (ItemKind::Stone, 5)],
                    durable_ticks: 250,
                },
                Recipe {
                    call: String::from("pickaxe"),
                    kind: RecipeKind::Tool,
                    ingredients: vec![(ItemKind::Wood, 20), (ItemKind::Stone, 15)],
                    durable_ticks: 250,
                },
                Recipe {
                    call: String::from("sword"),
                    kind: RecipeKind::Tool,
                    ingredients: vec![(ItemKind::Wood, 15), (ItemKind::Stone, 20)],
                    durable_ticks: 250,
                },
                Recipe {
                    call: String::from("bow"),
                    kind: RecipeKind::Tool,
                    ingredients: vec![(ItemKind::Wood, 20), (ItemKind::Stone, 0)],
                    durable_ticks: 200,
                },
                Recipe {
                    call: String::from("butchering knife"),
                    kind: RecipeKind::Tool,
                    ingredients: vec![(ItemKind::Wood, 5), (ItemKind::Stone, 10)],
                    durable_ticks: 60,
                },
            ],
        }
    }

    pub fn create_recipe(
        &mut self,
        call: &str,
        kind: RecipeKind,
        ingredients: Vec<(ItemKind, i32)>,
        durability: i32,
    ) {
        self.crecipes.push({
            Recipe {
                call: call.to_string(),
                kind: kind,
                ingredients: ingredients,
                durable_ticks: durability,
            }
        });
    }

    pub fn find_recipe(&self, call: &str) -> Option<&Recipe> {
        self.crecipes.iter().find(|r| r.call == call)
    }

    fn list_recipes(&self) {
        if self.crecipes.is_empty() {
            return;
        }

        println!("All recipes: ");
        for r in &self.crecipes {
            println!("{} - {}", r.call, r.durable_ticks);
            for (kind, amount) in &r.ingredients {
                println!("Ingredient: Kind - {}, Amount - {}", kind.parse(), amount);
            }
        }
    }

    pub fn craft(&self, plr: &mut Player, s: &Stdin) {
        self.list_recipes();

        let mut call = String::new();

        println!("Enter the recipe call of your choice > ");

        s.read_line(&mut call).unwrap();

        let call = call.trim().to_lowercase();

        match self.find_recipe(&call) {
            Some(r) => {
                let consume = plr.consume_ingredients(&r.ingredients);

                if !consume {
                    println!("You do not have enough ingredients.. Awful player.");
                    return;
                }

                match r.kind {
                    RecipeKind::Placements => plr.push_placements(r.clone()),
                    RecipeKind::Tool => plr.push_tools(r.clone()),
                    _ => println!("Failure."),
                }
            }
            None => {
                println!("Couldn't find a recipe by the call name of {}", call)
            }
        }
    }
}
