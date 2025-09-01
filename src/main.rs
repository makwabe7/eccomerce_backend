#![allow(unused_imports)]
use sqlx::postgres::PgPoolOptions;
use std::env;
use dotenv::dotenv;


#[tokio::main]//or#[actix_web::main]
async fn main() {
    dotenv().ok();
    let database_url=env::var("DATABASE_URL")
      .expect("DATABASE_URL must be set");
    let _pool=PgPoolOptions::new()
         .max_connections(5)
         .connect(&database_url)
         .await
         .expect("Failed to create pool");
    println!("Connected To the database");

    

   



}

