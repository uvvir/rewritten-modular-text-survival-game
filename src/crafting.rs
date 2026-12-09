use crate::Player;
use std::{collections::HashMap, hash::Hash};

#[derive(Clone)]
pub enum ItemKind {
    Wood,
    Food,
    Stones,
}

#[derive(Clone)]
pub struct Recipe {
    pub call: String,
    pub kind: String,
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

// pardon the format, it's auto.
impl Craft {
    pub fn new() -> Self {
        Self {
            crecipes: vec![
                Recipe {
                    call: String::from("campfire"),
                    kind: String::from("placement"),
                    ingredients: vec![(ItemKind::Wood, 30)],
                    durable_ticks: 8,
                },
                Recipe {
                    call: String::from("axe"),
                    kind: String::from("tool"),
                    ingredients: vec![(ItemKind::Wood, 30), (ItemKind::Stones, 10)],
                    durable_ticks: 200,
                },
            ],
        }
    }

    pub fn create_recipe(
        &mut self,
        call: &str,
        kind: &str,
        ingredients: Vec<(ItemKind, i32)>,
        durability: i32,
    ) {
        self.crecipes.push({
            Recipe {
                call: call.to_string(),
                kind: kind.to_string(),
                ingredients: ingredients,
                durable_ticks: durability,
            }
        });
    }

    pub fn find_recipe(&self, call: &str) -> Option<&Recipe> {
        self.crecipes.iter().find(|r| r.call == call)
    }

    pub fn craft(&self, plr: &mut Player, call: &str) {
        match self.find_recipe(call) {
            Some(r) => {
                let consume = plr.consume_ingredients(&r.ingredients);

                if !consume {
                    println!("You do not have enough ingredients.. Awful player.");
                    return;
                }

                if r.kind == "tool" {
                    plr.push_tools(r.clone());
                    return;
                }

                if r.kind == "placement" {
                    plr.push_placements(r.clone());
                    return;
                }
            }
            None => {
                println!("Couldn't find a recipe by the call name of {}", call)
            }
        }
    }
}
