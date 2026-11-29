use axum::{Json, extract::State, http::StatusCode};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder};
use serde::Serialize;

use crate::AppState;
use crate::entities::{dental_service, tooth_service_type, tooth_surface};

#[derive(Debug, Serialize)]
pub struct ToothServiceTypeResponse {
    pub id: i32,
    pub name: String,
}

pub async fn get_tooth_service_types(
    State(state): State<AppState>,
) -> Result<Json<Vec<ToothServiceTypeResponse>>, (StatusCode, String)> {
    let rows = tooth_service_type::Entity::find()
        .all(&state.db)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to fetch tooth service types: {}", e),
            )
        })?;

    let response = rows
        .into_iter()
        .map(|row| ToothServiceTypeResponse {
            id: row.id,
            name: row.name,
        })
        .collect();

    Ok(Json(response))
}

// A dental service as needed by the Edit Verification dialog's procedure dropdown.
#[derive(Debug, Serialize)]
pub struct VerificationDentalServiceResponse {
    pub id: i32,
    pub name: String,
    pub type_id: i32,
    pub is_high_end: bool,
    pub record_tooth: bool,
    pub record_surface: bool,
}

// Lists the active dental services. This is separate from /dental_services because that
// endpoint is paged and needs the dental_service permission, which CSRs don't have, while
// CSRs need the list to edit a verification's procedure.
pub async fn get_verification_dental_services(
    State(state): State<AppState>,
) -> Result<Json<Vec<VerificationDentalServiceResponse>>, (StatusCode, String)> {
    let rows = dental_service::Entity::find()
        .filter(dental_service::Column::Active.eq(true))
        .order_by_asc(dental_service::Column::SortIndex)
        .order_by_asc(dental_service::Column::Name)
        .all(&state.db)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to fetch dental services: {}", e),
            )
        })?;

    let response = rows
        .into_iter()
        .map(|row| VerificationDentalServiceResponse {
            id: row.id,
            name: row.name,
            type_id: row.type_id,
            is_high_end: row.type_id == 3,
            record_tooth: row.record_tooth,
            record_surface: row.record_surface,
        })
        .collect();

    Ok(Json(response))
}

#[derive(Debug, Serialize)]
pub struct ToothSurfaceResponse {
    pub id: i32,
    pub name: String,
}
pub async fn get_tooth_surfaces(
    State(state): State<AppState>,
) -> Result<Json<Vec<ToothSurfaceResponse>>, (StatusCode, String)> {
    let rows = tooth_surface::Entity::find()
        .order_by_asc(tooth_surface::Column::Id)
        .all(&state.db)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to fetch tooth surfaces: {}", e),
            )
        })?;

    let response = rows
        .into_iter()
        .map(|row| ToothSurfaceResponse {
            id: row.id,
            name: row.name,
        })
        .collect();

    Ok(Json(response))
}
