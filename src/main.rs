mod db;
mod handlers;
mod models;
mod repositories;
mod routes;
mod services;

use actix_web::{
    web,
    App,
    HttpServer,
};

use db::connections::connect_db;

use routes::user_routes::user_routes;

#[actix_web::main]
async fn main() -> std::io::Result<()> {

    dotenvy::dotenv().ok();

    let pool = connect_db().await;

    println!("SERVER RUNNING: http://127.0.0.1:8080");

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .configure(user_routes)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}