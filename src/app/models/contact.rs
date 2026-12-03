use pakem::prelude::*;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow, Clone, Default, PakemModel)]
#[pakem(table = "contacts", naming = "snake_plural")]
pub struct Contact {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    pub email: String,
    pub phone: String,
    pub company: String,
    pub category: String,
    pub gender: String,
    pub birthday: String,
    pub is_favorite: i64,
    pub priority: i64,
    pub badge_color: String,
    pub tags: String,
    pub notes: String,
    pub avatar: String,
    pub created_at: Option<String>,
}
