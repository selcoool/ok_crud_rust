use serde::{
    Deserialize,
    Serialize,
};

use sqlx::FromRow;

#[derive(
    Serialize,
    Deserialize,
    FromRow,
    Debug,
    Clone,
)]
pub struct User {

    pub id: String,

    pub name: String,

    pub email: String,
}

#[derive(
    Serialize,
    Deserialize,
)]
pub struct CreateUser {

    pub name: String,

    pub email: String,
}

#[derive(
    Serialize,
    Deserialize,
)]
pub struct UpdateUser {

    pub name: String,

    pub email: String,
}