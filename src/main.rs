use axum::{
    routing::{get}, Router,
};
use tower_http::cors::{Any, CorsLayer};
use sqlx::postgres::PgPoolOptions;

mod handlers;


#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {

    tracing_subscriber::fmt::init();

    // add cors layer
    let cors = CorsLayer::new()
        .allow_origin(Any);

    // Connect to the database (creates `app.db` if it doesn't exist)
    dotenv::dotenv().ok();
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url).await?;

    //add postgres table creation here if not exists
    let _ = sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS products (
            id serial,
            name text,
            price integer,
        "#
    )
    .execute(&pool)
    .await;

    let app = Router::new()
        .route("/", get(root))
        .with_state(pool)
        .layer(cors);



    tracing::debug!("Listening on {}", "0.0.0.0:3000");
    println!("Listening on {}", "0.0.0.0:3000");

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();

    Ok(())

}


async fn root() -> &'static str {
    "Hello, World!"
}
