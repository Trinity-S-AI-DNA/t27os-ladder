//! SeaORM entity for `quests` — the Good Time Agency catalogue of island
//! adventures (quad-bike routes, secret beaches, treasure hunts).

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[allow(dead_code)] // Standard SeaORM entity pattern
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "quests")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: String,
    pub title: String,
    pub title_en: Option<String>,
    pub description: String,
    pub description_en: Option<String>,
    pub duration_minutes: i32,
    pub difficulty: String,
    pub price_baht: Option<f64>,
    pub image_url: Option<String>,
    #[sea_orm(column_type = "Json")]
    pub photos: Json,
    pub conditions: Option<String>,
    pub conditions_en: Option<String>,
    pub meeting_point: Option<String>,
    pub max_seats: Option<i32>,
    pub is_active: bool,
    pub created_at: Option<DateTimeWithTimeZone>,
    pub updated_at: Option<DateTimeWithTimeZone>,
}

#[allow(dead_code)] // Standard SeaORM entity pattern
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::quest_booking::Entity")]
    QuestBookings,
}

impl Related<super::quest_booking::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::QuestBookings.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
