use sqlx::{
    mysql::MySqlPoolOptions,
    MySqlPool,
};

use std::env;

pub async fn connect_db() -> MySqlPool {

    let database_url =
        env::var("DATABASE_URL")
            .expect("DATABASE_URL NOT FOUND");

    MySqlPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("FAILED TO CONNECT DATABASE")
}