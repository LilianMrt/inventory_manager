use std::fmt;
use tokio::fs::File;
use tokio::io::AsyncWriteExt;
use crate::models::{Item, ItemKind, Summary};

pub struct Inventory {
    items: Vec<Item>
}

#[derive(Debug)]
pub enum InventoryError {
    NotFound(String),
    InvalidQuantity(i32),
    IoError(std::io::Error),
}

impl Inventory {
    pub fn new() -> Self {
        Inventory { items: Vec::new() }
    }

    pub fn add(&mut self, item: Item) -> Result<(), InventoryError> {
        if item.quantity < 0 {
            return Err(InventoryError::InvalidQuantity(item.quantity));
        }
        self.items.push(item);
        Ok(())
    }

    pub fn display(&self) {
      for item in &self.items{
        println!("{:?}",item);
        }
        println!("Total weight : {}", self.total_weight())
    }

    pub fn find_by_name(&self, name: &str) -> Result<&Item, InventoryError> {
        let possible_item = self.items.iter().find(|i| i.name == name);
        match possible_item {
            Some(item) => {return Ok(item)},
            None => {return Err(InventoryError::NotFound(name.to_string()))}
        };
    }

    pub async fn save_to_file(&self, filename: &str) -> Result<(), InventoryError> {
        println!("Connecting to remote storage...");
        tokio::time::sleep(std::time::Duration::from_secs(3)).await;

        let mut file : File = File::create(filename).await.map_err(InventoryError::IoError)?;
        let _ = file.write_all(format!("{:?}\n", &self.items).as_bytes()).await.map_err(InventoryError::IoError);

        Ok(())
    }

    pub fn total_weight(&self) -> f64 {
        self.items.iter().map(|item| match &item.kind{
            ItemKind::Physical{weight} => *weight,
            ItemKind::Digital => 0.0,
        }).sum()
    }

}

impl Summary for Inventory {
    fn summarize(&self) -> String {
        self.items.iter().map(|item| item.summarize()).collect::<Vec<_>>().join("\n")
    }
}


impl fmt::Display for Inventory {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for item in &self.items {
            writeln!(f, "{}", item)?;
        }
        Ok(())    }
}

impl fmt::Display for InventoryError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            InventoryError::NotFound(name) => write!(f, "Error: Item '{}' was not found in inventory.", name),
            InventoryError::InvalidQuantity(q) => write!(f, "Error: Quantity cannot be negative (found {}).", q),
            InventoryError::IoError(e) => write!(f, "Internal System/IO Error: {}", e),
        }
    }
}

impl std::error::Error for InventoryError {}