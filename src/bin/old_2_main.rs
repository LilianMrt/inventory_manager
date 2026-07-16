
use inventory_manager::models;
use crate::models::{Inventory, Item, ItemKind, Summary, Report};

fn notify<T: Summary>(something: &T) {
    println!("NOTIFICATION: {}", something.summarize());
}
#[tokio::main]
async fn main() {
    let mut my_inventory =  Inventory::new();
    let new_item = Item::new( "new", 10, ItemKind::Physical { weight: 45.0 });
    let second_item = Item::new("Keyboard", 2,ItemKind::Digital);

    // 1. Call a function to add an item (think about ownership!)
    match my_inventory.add(new_item) {
      Ok(_) => {},
      Err(e) => {println!("Caught unexpected error: {}",e)}  
    };

    match my_inventory.add(second_item) {
      Ok(_) => {},
      Err(e) => {println!("Caught unexpected error: {}",e)}  
    };

    // 2. Call a function to display the items (think about borrowing!)
    my_inventory.display();

    let possible_item  = my_inventory.find_by_name("new");
    match possible_item {
        Ok(value) => {println!("Found {:?}", value)},
        Err(e) => {println!("Caught expected error: {}",e)}
    }

    let saved_or_not = my_inventory.save_to_file("filename").await;
    match saved_or_not {
        Ok(_value) => {println!("Sucessfully saved")}
        Err(error) => {println!("Error:{}", error)}
    }


    notify(&my_inventory); // Works for Inventory
    let item_to_test = Item::new("Keyboard", 2,ItemKind::Digital);
    notify(&item_to_test); // Works for Item

    let mut my_report = Report::new();

    let item_to_report = Item::new("KeyboardReport", 3,ItemKind::Digital);
    let broken_item = Item::new("Broken", -5, ItemKind::Digital);
    match my_inventory.add(broken_item) {
        Ok(_) => println!("Successfully added broken item? (Should not happen)"),
        Err(e) => println!("Caught expected error: {}", e), 
    }

    my_report.add_components(Box::new(item_to_report));
    my_report.add_components(Box::new(my_inventory));

    my_report.generate();
}