
use std::fs::File;
use std::io::Write;

#[derive(Debug)]
struct Item {
    name: String,
    quantity: i32,
}

fn add_item(mut items : Vec<Item>, item: Item) -> Vec<Item>{
    items.push(item);
    items
}

fn display_inventory(items: &[Item]) {
    for item in items{
        println!("{:?}",item);    
    }
}

fn find_item_by_name<'a>(items: &'a [Item], name: &str) -> Option<&'a Item> {
    for item in items{
        if item.name == name {
            return Some(item)
        }
    }
    None
}

fn save_to_file(items: &[Item], filename: &str) -> std::io::Result<()> {
    let mut file : File = File::create(filename)?;
    writeln!(file, "{:?}", items)?;
    Ok(())
}

fn main() {
    let mut my_inventory: Vec<Item> = Vec::new();
    let new_item = Item {
        name: String::from("new"),
        quantity: 10,
    };    
    // 1. Call a function to add an item (think about ownership!)
    my_inventory = add_item(my_inventory, new_item);
    // 2. Call a function to display the items (think about borrowing!)
    display_inventory(&my_inventory);
    let possible_item : Option<&Item> = find_item_by_name(&my_inventory, "new");
    match possible_item {
        Some(value) => {println!("Found {:?}", value)},
        None => {println!("Not found")}
    }

    let saved_or_not = save_to_file(&my_inventory, "filename");
    match saved_or_not {
        Ok(_value) => {println!("Sucessfully saved")}
        Err(error) => {println!("Error:{}", error)}
    }
}