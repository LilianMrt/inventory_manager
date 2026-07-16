
use inventory_manager::{db, models};
use crate::models::{Inventory, Item, ItemKind};
use std::env;
 
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Starting Inventory Backend System...");

    dotenvy::dotenv().ok();

    let database_url = env::var("DATABASE_URL")
        .expect("DATABASE_URL environment variable must be set in your .env file");

    println!("Connecting to PostgreSQL database...");
    let pool = sqlx::PgPool::connect(&database_url).await?;
    println!("Successfully connected to the database\n");


    let test_db_item = Item::new("SQLx Test Keyboard", 5, ItemKind::Digital);

    println!("Saving new item to database...");
    // Call it via the 'db::' namespace prefix
    match db::save_item_to_db(&pool, &test_db_item).await {
        Ok(_) => println!("Successfully saved item to Postgres!"),
        Err(error) => {
        let mut handled = false;

        if let Some(db_err) = error.downcast_ref::<sqlx::Error>() {
            if let sqlx::Error::Database(postgres_err) = db_err {
                if postgres_err.code() == Some("23505".into()) {
                    println!("Item already exists");
                    handled = true;
                }
            }

        if !handled {
            println!("Failed to save item: {}", error);
        }
    }
    }}


    println!("Fetching items from the live database...");
    let rows = sqlx::query_as!(
        db::DbItem,
        "SELECT name, quantity, is_physical, weight FROM items"
    )
    .fetch_all(&pool)
    .await?;

    // 1. Initialize our domain state
    let mut my_inventory = Inventory::new();

    for row in rows {
        let item = Item::from_db(row.name, row.quantity, row.is_physical, row.weight);
        if let Err(e) = my_inventory.add(item) {
            eprintln!("Error adding database item to inventory collection: {}", e);
        }
    }
   
    // 3. Display current memory state before DB integration
    println!("\nCurrent local inventory state:");
    my_inventory.display();

    Ok(())

}