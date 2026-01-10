
use axum::{
    extract::{State, Path},
    http::StatusCode,
    Json,
};
use serde_json::{json, Value};
use serde::{Serialize, Deserialize};
use sqlx::postgres::PgPool;
use tracing_subscriber::fmt::format;
use sqlx::FromRow;



#[derive(Serialize, Deserialize)]
pub struct NewProduct {
    name: String,
    price: i32,
}

#[derive(Serialize, Deserialize, FromRow)]
pub struct Product {
    id: i32,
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
        .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, (format!("Error is: {err}"))))?;

    Ok(Json(json!(product)))
}


// pub async fn get_pro(
//     State(pool): State<PgPool>,
// ) -> Result<Json<Vec<NewProduct>>, (StatusCode, String)> {
//     let products = sqlx::query_as!(
//         NewProduct,
//         r#"
//         SELECT name, price
//         FROM products
//         "#
//     )
//     .fetch_all(&pool)
//     .await
//     .map_err(|err| (
//         StatusCode::INTERNAL_SERVER_ERROR,
//         format!("Database error: {err}")
//     ))?;

//     Ok(Json(products))
// }



pub async fn get_products(State(pool): State<PgPool>) -> 
    Result<Json<Vec<Product>>, (StatusCode, String)> {
    let result = sqlx::query_as("SELECT * FROM products")
        .fetch_all(&pool)
         .await
         .map_err(|err|(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Error is {err}")
         ))?;
         Ok(Json(result))
}



// pub async fn get_product_by_is(State(pool): State<PgPool>) 
//     -> Result<Json<Vec<Product>>, (StatusCode, String)> {
//     let result = sqlx::query_as("SELECT * FROM products WHERE id = $1")
//         .fetch_all(&pool)
//          .await
//          .map_err(|err|(
//             StatusCode::INTERNAL_SERVER_ERROR,
//             format!("Error is {err}")
//          ))?;
//          Ok(Json(result))
// }


pub async fn get_product_by_id(
    State(pool): State<PgPool>, Path(id): Path<i32>
) -> Result<Json<Product>, (StatusCode, String)> {
    let result = sqlx::query_as("SELECT id, name, price FROM products WHERE id = $1")
        .bind(id)
        .fetch_one(&pool)
        .await
        .map_err(|err| match err {
            sqlx::Error::RowNotFound => (StatusCode::NOT_FOUND,
                 format!("Product not found")),
            _ => (StatusCode::INTERNAL_SERVER_ERROR, format!("Error is {}", err))
        })?;
    Ok(Json(result))
}




pub async fn delete_product(
    State(pool): State<PgPool>, Path(id): Path<i32>
) -> Result<Json<Value>, (StatusCode, String)> {
    let result = sqlx::query("DELETE FROM products WHERE id = $1")
        .bind(id)
        .fetch_one(&pool)
        .await
        .map_err(|err| match err {
            sqlx::Error::RowNotFound => (StatusCode::NOT_FOUND,
                 format!("Product not found")),
            _ => (StatusCode::INTERNAL_SERVER_ERROR, format!("Error is {}", err))
        })?;
    Ok(Json(json!({"msg": "Product deleted successfully"})))
}