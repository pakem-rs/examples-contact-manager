use pakem::prelude::*;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow, Clone, Default, PakemModel)]
#[pakem(table = "users", naming = "snake_plural")]
pub struct ContactUser {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub password: String,
    pub role: String,
}
