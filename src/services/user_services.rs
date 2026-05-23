use sqlx::MySqlPool;

use uuid::Uuid;

use crate::{
    models::user::{
        CreateUser,
        UpdateUser,
        User,
    },

    repositories::user_repository::*,
};

pub async fn fetch_users(
    db: &MySqlPool,
) -> Vec<User> {

    get_all_users(db).await
}

pub async fn fetch_user_by_id(
    db: &MySqlPool,
    id: String,
) -> Option<User> {

    get_user_by_id(db, id).await
}

pub async fn create_new_user(
    db: &MySqlPool,
    body: CreateUser,
) -> User {

    let user = User {

        id: Uuid::new_v4().to_string(),

        name: body.name,

        email: body.email,
    };

    insert_user(db, &user).await;

    user
}

pub async fn update_existing_user(
    db: &MySqlPool,
    id: String,
    body: UpdateUser,
) -> Option<User> {

    let user = get_user_by_id(
        db,
        id.clone(),
    ).await;

    match user {

        Some(mut user) => {

            user.name = body.name;
            user.email = body.email;

            update_user_repo(
                db,
                &user,
            ).await;

            Some(user)
        }

        None => None
    }
}

pub async fn remove_user(
    db: &MySqlPool,
    id: String,
) -> bool {

    delete_user_repo(
        db,
        id,
    ).await
}