//! `SeaORM` Entity for the verification_edit_log audit table.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "verification_edit_log")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub verification_id: i32,
    pub edited_by: String,
    pub edited_on: DateTimeWithTimeZone,
    pub old_dental_service_id: i32,
    pub new_dental_service_id: i32,
    pub old_tooth_id: Option<String>,
    pub new_tooth_id: Option<String>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::verification::Entity",
        from = "Column::VerificationId",
        to = "super::verification::Column::Id",
        on_update = "NoAction",
        on_delete = "Restrict"
    )]
    Verification,
}

impl Related<super::verification::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Verification.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
