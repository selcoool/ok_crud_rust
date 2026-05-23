use actix_web::{
    web,
    HttpResponse,
    Responder,
};

use sqlx::MySqlPool;

use crate::{
    models::user::{
        CreateUser,
        UpdateUser,
    },

    services::user_services::*,
};

pub async fn get_users(
    db: web::Data<MySqlPool>,
) -> impl Responder {

    let users = fetch_users(db.get_ref()).await;

    HttpResponse::Ok().json(users)
}

pub async fn get_user(
    db: web::Data<MySqlPool>,
    id: web::Path<String>,
) -> impl Responder {

    let user = fetch_user_by_id(
        db.get_ref(),
        id.into_inner(),
    ).await;

    match user {

        Some(user) => HttpResponse::Ok().json(user),

        None => HttpResponse::NotFound().body("User not found")
    }
}

pub async fn create_user(
    db: web::Data<MySqlPool>,
    body: web::Json<CreateUser>,
) -> impl Responder {

    let user = create_new_user(
        db.get_ref(),
        body.into_inner(),
    ).await;

    HttpResponse::Created().json(user)
}

pub async fn update_user(
    db: web::Data<MySqlPool>,
    id: web::Path<String>,
    body: web::Json<UpdateUser>,
) -> impl Responder {

    let result = update_existing_user(
        db.get_ref(),
        id.into_inner(),
        body.into_inner(),
    ).await;

    match result {

        Some(user) => HttpResponse::Ok().json(user),

        None => HttpResponse::NotFound().body("User not found")
    }
}

pub async fn delete_user(
    db: web::Data<MySqlPool>,
    id: web::Path<String>,
) -> impl Responder {

    let deleted = remove_user(
        db.get_ref(),
        id.into_inner(),
    ).await;

    if deleted {

        HttpResponse::Ok().body("Deleted")

    } else {

        HttpResponse::NotFound().body("User not found")
    }
}