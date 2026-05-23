use sqlx::MySqlPool;

use crate::models::user::User;

pub async fn get_all_users(
    db: &MySqlPool,
) -> Vec<User> {

    sqlx::query_as::<_, User>(
        "SELECT * FROM users"
    )
    .fetch_all(db)
    .await
    .unwrap()
}

pub async fn get_user_by_id(
    db: &MySqlPool,
    id: String,
) -> Option<User> {

    sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE id=?"
    )
    .bind(id)
    .fetch_optional(db)
    .await
    .unwrap()
}

pub async fn insert_user(
    db: &MySqlPool,
    user: &User,
) {

    sqlx::query(
        "
        INSERT INTO users(id,name,email)
        VALUES(?,?,?)
        "
    )
    .bind(&user.id)
    .bind(&user.name)
    .bind(&user.email)
    .execute(db)
    .await
    .unwrap();
}

pub async fn update_user_repo(
    db: &MySqlPool,
    user: &User,
) {

    sqlx::query(
        "
        UPDATE users
        SET name=?, email=?
        WHERE id=?
        "
    )
    .bind(&user.name)
    .bind(&user.email)
    .bind(&user.id)
    .execute(db)
    .await
    .unwrap();
}

pub async fn delete_user_repo(
    db: &MySqlPool,
    id: String,
) -> bool {

    let result = sqlx::query(
        "DELETE FROM users WHERE id=?"
    )
    .bind(id)
    .execute(db)
    .await
    .unwrap();

    result.rows_affected() > 0
}