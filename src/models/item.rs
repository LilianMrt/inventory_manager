use std::fmt;
use crate::models::Summary;

#[derive(serde::Serialize)]
#[derive(Debug)]
pub enum ItemKind {
    Physical { weight: f64 },
    Digital,
}

#[derive(serde::Serialize)]
#[derive(Debug)]
pub struct Item {
    pub(crate) name: String,
    pub(crate) quantity: i32,
    pub(crate) kind: ItemKind,
}

#[derive(serde::Deserialize)]
pub struct CreateItemInput {
    pub name: String,
    pub quantity: i32,
    pub is_physical: bool,
    pub weight: Option<f64>,
}

impl Item {
    pub fn new(name:&str, quantity: i32, kind: ItemKind) -> Self {
        Item {
        name: String::from(name),
        quantity,
        kind,
    }
    }

    pub fn from_db(name: String, quantity: i32, is_physical: bool, weight: Option<f64>) -> Self {
        let kind = if is_physical {
            ItemKind::Physical {
                weight: weight.unwrap_or(0.0),
            }
        } else {
            ItemKind::Digital
        };

        Item { name, quantity, kind }
    }
}

impl Summary for Item {
    fn summarize(&self) -> String {
        match &self.kind {
            ItemKind::Physical{weight} => format!("{} - {} - Physical : weight {} kg", self.name, self.quantity, weight),
            ItemKind::Digital => format!("{} - {} - Digital", self.name, self.quantity),
        }
    }
}


impl fmt::Display for Item {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} ({})", self.name, self.quantity)
    }
}
