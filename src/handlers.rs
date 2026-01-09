
use axum::{
    extract::State,
    http::StatusCode,
    Json,
};
use serde_json::{json, Value};
use sqlx::postgres::PgPool;

#[derive(Serialize, Deserialize)]
pub struct NewProduct {
    name: String,
    price: i32,
}


pub async fn create_products(State(pool): State<PgPool>, Json(product): Json<NewProduct>)
    -> Result<Json<Value>, (StatusCode, String)>
{
    let response = sqlx::query("INSERT INTO products (name, price) VALUES ($1, $2)")
        .bind(&product.name)
        .bind(&product.price)
        .execute(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, (format!("Error is: {err}"))))?;

    Ok(Json(json!(product)))
}