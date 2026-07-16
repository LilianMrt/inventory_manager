use axum::{
    Router, extract::State, http::StatusCode, response::IntoResponse, routing::{get, post},
};

use crate::{db, models::{CreateItemInput, Item}, routes::error::AppError};

async fn get_all_items(State(pool): State<sqlx::PgPool>) -> Result<axum::Json<Vec<Item>>, AppError> {
    let rows = sqlx::query_as!(
        db::DbItem,
        "SELECT name, quantity, is_physical, weight FROM items"
    )
    .fetch_all(&pool)
    .await?;

    let items = rows.into_iter()
    .map(|row| Item::from_db(row.name, row.quantity, row.is_physical, row.weight))
    .collect();

    Ok(axum::Json(items))
}

async fn create_item(
    State(pool): State<sqlx::PgPool>,
    axum::Json(payload): axum::Json<CreateItemInput>,
) -> Result<impl IntoResponse, AppError> {
    let new_item = Item::from_db(payload.name, payload.quantity, payload.is_physical, payload.weight);

    db::save_item_to_db(&pool, &new_item).await?; 

    Ok(StatusCode::CREATED)
}

pub fn router() -> Router<sqlx::PgPool> {
    Router::new()
        .route("/items", get(get_all_items))
        .route("/items", post(create_item))
        
}