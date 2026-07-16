use crate::models::{Item, ItemKind};

#[derive(sqlx::FromRow, Debug)]
pub struct DbItem {
    pub name: String,
    pub quantity: i32,
    pub is_physical: bool,
    pub weight: Option<f64>,
}

pub async fn save_item_to_db(pool: &sqlx::PgPool, item: &Item) -> Result<(), sqlx::Error> {
    let name = &item.name;
    let quantity = item.quantity;

    // 2. We need to decompose item.kind to determine `is_physical` and `weight`.
    let (is_physical, weight) = match &item.kind {
        ItemKind::Physical{weight} => (true, Some(*weight)),
        ItemKind::Digital => (false,None)
    };

    // 3. Execute the SQLx query!
    sqlx::query!(
        "INSERT INTO items (name, quantity, is_physical, weight) VALUES ($1, $2, $3, $4)",
        name,
        quantity,
        is_physical,
        weight // This needs to be an Option<f64> because the column can be NULL
    )
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn find_item_by_name(pool: &sqlx::PgPool, name: &str) -> Result<Option<Item>, sqlx::Error> {
    let row = sqlx::query_as!(
        DbItem,
        "SELECT name, quantity, is_physical, weight FROM items WHERE name = $1",
        name
    )
    .fetch_optional(pool)
    .await?;

    match row {
        Some(r) => Ok(Some(Item::from_db(r.name, r.quantity, r.is_physical, r.weight))),
        None => Ok(None),
    }
}