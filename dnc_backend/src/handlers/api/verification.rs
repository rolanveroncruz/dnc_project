use crate::handlers::AuthUser;
use crate::{
    AppState,
    entities::{
        dental_clinic, dental_service, dentist, endorsement, endorsement_counts,
        high_end_verification_information, master_list_member, tooth_surface,
        treatment_code_release_rules_exceptions, verification, verification_edit_log,
        verification_status, verification_tooth_surfaces,
    },
};
use axum::extract::Path;
use axum::{Json, extract::State, http::StatusCode};
use chrono::Utc;
use sea_orm::prelude::{Date, Decimal};
use sea_orm::sea_query::{Expr, ExprTrait};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, ConnectionTrait, DbErr, EntityTrait, FromQueryResult,
    JoinType, PaginatorTrait, QueryFilter, QueryOrder, QuerySelect, RelationTrait, Set,
    TransactionSession, TransactionTrait,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::instrument;

// Get All Verifications Region
// region: get all verifications
#[derive(Debug, Serialize)]
pub struct VerificationLookupResponse {
    pub verification_id: i32,
    pub date_created: sea_orm::prelude::DateTimeWithTimeZone,
    pub dentist_id: i32,
    pub dentist_name: String,
    pub dental_clinic_id: i32,
    pub dental_clinic_name: String,
    pub master_list_member_id: i32,
    pub member_account_number: String,
    pub master_list_member_name: String,
    pub dental_service_id: i32,
    pub dental_service_name: String,
    pub dental_service_is_high_end: bool,
    pub record_tooth: bool,
    pub record_surface: bool,
    pub endorsement_id: i32,
    pub endorsement_agreement_corp_number: Option<String>,
    pub status_id: i32,
    pub status_name: String,
    pub approval_code: Option<String>,
    pub approved_by: Option<String>,
    pub approval_date: Option<sea_orm::prelude::DateTimeWithTimeZone>,

    pub date_service_performed: Option<Date>,
    pub tooth_id: Option<String>,
    pub tooth_surface_names: Option<String>,

    pub approved_amount: Option<Decimal>,
    pub dentist_notes: Option<String>,
}

#[derive(Debug, FromQueryResult)]
struct VerificationLookupRow {
    pub verification_id: i32,
    pub date_created: sea_orm::prelude::DateTimeWithTimeZone,

    pub dentist_id: i32,
    pub dentist_last_name: String,
    pub dentist_given_name: String,
    pub dentist_middle_name: Option<String>,

    pub dental_clinic_id: i32,
    pub dental_clinic_name: String,

    pub master_list_member_id: i32,
    pub member_account_number: String,
    pub member_last_name: String,
    pub member_first_name: String,
    pub member_middle_name: String,

    pub dental_service_id: i32,
    pub dental_service_name: String,
    pub dental_service_is_high_end: bool,
    pub record_tooth: bool,
    pub record_surface: bool,

    pub endorsement_id: i32,
    pub endorsement_agreement_corp_number: Option<String>,

    pub status_id: i32,
    pub status_name: String,

    pub approval_code: Option<String>,
    pub approved_by: Option<String>,
    pub approval_date: Option<sea_orm::prelude::DateTimeWithTimeZone>,

    pub date_service_performed: Option<Date>,
    pub tooth_id: Option<String>,

    pub approved_amount: Option<Decimal>,
    pub dentist_notes: Option<String>,
}
#[derive(Debug, FromQueryResult)]
struct VerificationSurfaceNameRow {
    pub verification_id: i32,
    pub tooth_surface_name: String,
}

fn format_dentist_name(last_name: &str, given_name: &str, middle_name: Option<&str>) -> String {
    match middle_name {
        Some(m) if !m.trim().is_empty() => format!("{}, {} {}", last_name, given_name, m),
        _ => format!("{}, {}", last_name, given_name),
    }
}

fn format_member_name(last_name: &str, first_name: &str, middle_name: &str) -> String {
    if middle_name.trim().is_empty() {
        format!("{}, {}", last_name, first_name)
    } else {
        format!("{}, {} {}", last_name, first_name, middle_name)
    }
}

#[instrument(skip(state))]
pub async fn get_all_verifications(
    State(state): State<AppState>,
) -> Result<Json<Vec<VerificationLookupResponse>>, StatusCode> {
    let rows: Vec<VerificationLookupRow> = verification::Entity::find()
        .join(JoinType::InnerJoin, verification::Relation::Dentist.def())
        .join(
            JoinType::InnerJoin,
            verification::Relation::DentalClinic.def(),
        )
        .join(
            JoinType::InnerJoin,
            verification::Relation::MasterListMember.def(),
        )
        .join(
            JoinType::InnerJoin,
            master_list_member::Relation::Endorsement.def(),
        )
        .join(
            JoinType::InnerJoin,
            verification::Relation::DentalService.def(),
        )
        .join(
            JoinType::InnerJoin,
            verification::Entity::belongs_to(verification_status::Entity)
                .from(verification::Column::StatusId)
                .to(verification_status::Column::IntCode)
                .into(),
        )
        .join(
            JoinType::LeftJoin,
            verification::Relation::HighEndVerificationInformation.def(),
        )
        .select_only()
        .column_as(verification::Column::Id, "verification_id")
        .column_as(verification::Column::DateCreated, "date_created")
        .column(verification::Column::DentistId)
        .column_as(dentist::Column::LastName, "dentist_last_name")
        .column_as(dentist::Column::GivenName, "dentist_given_name")
        .column_as(dentist::Column::MiddleName, "dentist_middle_name")
        .column_as(verification::Column::DentalClinicId, "dental_clinic_id")
        .column_as(dental_clinic::Column::Name, "dental_clinic_name")
        .column_as(verification::Column::MemberId, "master_list_member_id")
        .column_as(
            master_list_member::Column::AccountNumber,
            "member_account_number",
        )
        .column_as(master_list_member::Column::LastName, "member_last_name")
        .column_as(master_list_member::Column::FirstName, "member_first_name")
        .column_as(master_list_member::Column::MiddleName, "member_middle_name")
        .column_as(verification::Column::DentalServiceId, "dental_service_id")
        .column_as(dental_service::Column::Name, "dental_service_name")
        .expr_as(
            Expr::col(dental_service::Column::TypeId).eq(3),
            "dental_service_is_high_end",
        )
        .column_as(dental_service::Column::RecordTooth, "record_tooth")
        .column_as(dental_service::Column::RecordSurface, "record_surface")
        .column_as(master_list_member::Column::EndorsementId, "endorsement_id")
        .column_as(
            endorsement::Column::AgreementCorpNumber,
            "endorsement_agreement_corp_number",
        )
        .column_as(verification_status::Column::IntCode, "status_id")
        .column_as(verification_status::Column::Name, "status_name")
        .column_as(verification::Column::ApprovalCode, "approval_code")
        .column_as(verification::Column::ApprovedBy, "approved_by")
        .column_as(verification::Column::ApprovalDate, "approval_date")
        .column_as(
            verification::Column::DateServicePerformed,
            "date_service_performed",
        )
        .column_as(verification::Column::ToothId, "tooth_id")
        .column_as(
            high_end_verification_information::Column::ApprovedCost,
            "approved_amount",
        )
        .column_as(
            high_end_verification_information::Column::DentistNotes,
            "dentist_notes",
        )
        .order_by_desc(verification::Column::DateCreated)
        .into_model::<VerificationLookupRow>()
        .all(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let verification_ids: Vec<i32> = rows.iter().map(|row| row.verification_id).collect();

    let surface_rows: Vec<VerificationSurfaceNameRow> = if verification_ids.is_empty() {
        Vec::new()
    } else {
        verification_tooth_surfaces::Entity::find()
            .join(
                JoinType::InnerJoin,
                verification_tooth_surfaces::Entity::belongs_to(tooth_surface::Entity)
                    .from(verification_tooth_surfaces::Column::ToothSurfaceId)
                    .to(tooth_surface::Column::Id)
                    .into(),
            )
            .filter(
                verification_tooth_surfaces::Column::VerificationId.is_in(verification_ids.clone()),
            )
            .select_only()
            .column_as(
                verification_tooth_surfaces::Column::VerificationId,
                "verification_id",
            )
            .column_as(tooth_surface::Column::Name, "tooth_surface_name")
            .order_by_asc(verification_tooth_surfaces::Column::VerificationId)
            .order_by_asc(tooth_surface::Column::Name)
            .into_model::<VerificationSurfaceNameRow>()
            .all(&state.db)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    };
    let mut surfaces_by_verification_id: HashMap<i32, Vec<String>> = HashMap::new();

    for surface in surface_rows {
        let short_name = surface
            .tooth_surface_name
            .chars()
            .take(3)
            .collect::<String>();
        surfaces_by_verification_id
            .entry(surface.verification_id)
            .or_default()
            .push(short_name);
    }

    let response = rows
        .into_iter()
        .map(|row| {
            let (approval_code, approved_by, approval_date) = if row.status_id == 99 {
                (row.approval_code, row.approved_by, row.approval_date)
            } else {
                (None, None, None)
            };
            let tooth_surface_names = surfaces_by_verification_id
                .get(&row.verification_id)
                .map(|names| names.join(", "));

            VerificationLookupResponse {
                verification_id: row.verification_id,
                date_created: row.date_created,
                dentist_id: row.dentist_id,
                dentist_name: format_dentist_name(
                    &row.dentist_last_name,
                    &row.dentist_given_name,
                    row.dentist_middle_name.as_deref(),
                ),
                dental_clinic_id: row.dental_clinic_id,
                dental_clinic_name: row.dental_clinic_name,
                master_list_member_id: row.master_list_member_id,
                member_account_number: row.member_account_number,
                master_list_member_name: format_member_name(
                    &row.member_last_name,
                    &row.member_first_name,
                    &row.member_middle_name,
                ),
                dental_service_id: row.dental_service_id,
                dental_service_name: row.dental_service_name,
                dental_service_is_high_end: row.dental_service_is_high_end,
                record_tooth: row.record_tooth,
                record_surface: row.record_surface,
                endorsement_id: row.endorsement_id,
                endorsement_agreement_corp_number: row.endorsement_agreement_corp_number,
                status_id: row.status_id,
                status_name: row.status_name,
                approval_code,
                approved_by,
                approval_date,
                date_service_performed: row.date_service_performed,
                tooth_id: row.tooth_id,
                tooth_surface_names,
                approved_amount: row.approved_amount,
                dentist_notes: row.dentist_notes,
            }
        })
        .collect::<Vec<_>>();

    Ok(Json(response))
}
// endregion: get all verifications

/*
=====================================================================================
 OVERVIEW: HOW A VERIFICATION BECOMES AN APPROVAL CODE
=====================================================================================
 A "verification" is a request by a dentist's clinic to confirm that a member (patient)
 may receive a dental service. The approval code is the proof that the service was
 cleared. The lifecycle is:

   1. create_verification()  -> a CSR opens a verification (no approval code yet).
   2. get_approval_code_for_verification_id() -> the CSR fills in the Approval Code
      Request dialog (service date, tooth, surfaces, comments) and asks for a code.
      The release rules (R1..R6, see "Approval Code Release Check" below) decide
      whether the code can be released.
         - If a rule fails, nothing is saved and the dialog shows a reject message.
         - If every rule passes, a code is generated and the verification is saved
           as DONE (status_id = 99).
   3. check_approval_code() -> anyone holding a code can ask the server whether it is
      genuine and which verification it belongs to.

 Verification status_id values used in this file:
    0  = Cancelled
    1  = Waiting for approval code (regular services)
    2  = Waiting for files (high-end services; the clinic must upload an X-ray first)
    99 = Done (an approval code has been released)

 A verification counts as "released" when BOTH approval_code IS NOT NULL and
 status_id = 99. Every rule below that counts or compares earlier verifications only
 looks at released ones, so cancelled or still-waiting verifications never block anyone.
=====================================================================================
*/

// Create Verification region
// region: Create Verification
// The body a CSR sends to open a new verification. The dentist, member, service and clinic
// must already exist. No approval code or service details are given at this stage.
#[derive(Debug, Deserialize)]
pub struct CreateVerificationRequest {
    pub dentist_id: i32,
    pub member_id: i32,
    pub dental_service_id: i32,
    pub dental_clinic_id: i32,
}
#[derive(Debug, Serialize)]
pub struct CreateVerificationResponse {
    pub id: i32,
    pub date_created: sea_orm::prelude::DateTimeWithTimeZone,
    pub created_by: String,
    pub dentist_id: i32,
    pub dental_clinic_id: i32,
    pub member_id: i32,
    pub dental_service_id: i32,
    pub date_service_performed: Option<Date>,
    pub status_id: i32,
    pub approved_by: Option<String>,
    pub approval_date: Option<sea_orm::prelude::DateTimeWithTimeZone>,
    pub approval_code: Option<String>,
}

// create_verification() opens a new verification. It does NOT release an approval code;
// approval_code, approved_by, approval_date and date_service_performed are all left empty
// and are filled in later by get_approval_code_for_verification_id().
//
// The starting status depends on the kind of service:
//   - type_id == 3 (the "High-End" service type): status 2, "Waiting for files".
//   - anything else: status 1, "Waiting for approval code".
#[instrument(skip(state), err(Debug))]
pub async fn create_verification(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Json(payload): Json<CreateVerificationRequest>,
) -> Result<(StatusCode, Json<CreateVerificationResponse>), (StatusCode, String)> {
    let now = Utc::now().fixed_offset();

    // find the dental service record
    let dental_service = dental_service::Entity::find_by_id(payload.dental_service_id)
        .one(&state.db)
        .await
        .map_err(internal_error)?
        .ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                "Dental service not found".to_string(),
            )
        })?;

    let _dental_clinic = dental_clinic::Entity::find_by_id(payload.dental_clinic_id)
        .one(&state.db)
        .await
        .map_err(internal_error)?
        .ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                "Dental clinic not found".to_string(),
            )
        })?;

    // status_id=2 if dental_service.type_id==3, else 1
    let status_id = if dental_service.type_id == 3 { 2 } else { 1 };

    let new_verification = verification::ActiveModel {
        date_created: Set(now),
        created_by: Set(auth_user.claims.email),
        dentist_id: Set(payload.dentist_id),
        member_id: Set(payload.member_id),
        dental_service_id: Set(payload.dental_service_id),
        dental_clinic_id: Set(payload.dental_clinic_id),
        date_service_performed: Set(None),
        status_id: Set(status_id), // temporary
        approved_by: Set(None),
        approval_date: Set(None),
        approval_code: Set(None),
        ..Default::default()
    };

    let inserted = new_verification
        .insert(&state.db)
        .await
        .map_err(internal_error)?;

    Ok((
        StatusCode::CREATED,
        Json(CreateVerificationResponse {
            id: inserted.id,
            date_created: inserted.date_created,
            created_by: inserted.created_by,
            dentist_id: inserted.dentist_id,
            dental_clinic_id: inserted.dental_clinic_id,
            member_id: inserted.member_id,
            dental_service_id: inserted.dental_service_id,
            date_service_performed: inserted.date_service_performed,
            status_id: inserted.status_id,
            approved_by: inserted.approved_by,
            approval_date: inserted.approval_date,
            approval_code: inserted.approval_code,
        }),
    ))
}

fn internal_error(err: DbErr) -> (StatusCode, String) {
    (StatusCode::INTERNAL_SERVER_ERROR, err.to_string())
}
// endregion: Create Verification

// Cancel Verification region
// region:Cancel Verification
// cancel_verification() marks a verification as Cancelled (status_id = 0).
// It keeps the row, so a cancelled verification is never counted as a released approval
// code by the release rules (they only count status_id = 99).
#[instrument(skip(state), err(Debug))]
pub async fn cancel_verification(
    State(state): State<AppState>,
    Path(verification_id): Path<i32>,
) -> Result<Json<verification::Model>, (StatusCode, String)> {
    tracing::info!("cancel_verification({})", verification_id);
    let verification = verification::Entity::find_by_id(verification_id)
        .one(&state.db)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to fetch verification: {e}"),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                format!("Verification with id {verification_id} not found"),
            )
        })?;

    let mut verification_active: verification::ActiveModel = verification.into();
    verification_active.status_id = Set(0);

    let updated = verification_active.update(&state.db).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed to cancel verification: {e}"),
        )
    })?;

    Ok(Json(updated))
}
// endregion: Cancel Verification

// Get Approval Code region
// region: Get Approval Code

// What the Approval Code Request dialog sends. These are the details of the service as it
// was actually performed, and the release rules are checked against them.
#[derive(Debug, Deserialize)]
pub struct GetApprovalCodeRequest {
    // The day the dentist performed the service. Can be much earlier than today, because
    // dentists sometimes report a service long after doing it.
    pub date_service_performed: Date,
    // The tooth the service was done on (e.g. "11"). None for services that don't record a tooth.
    pub tooth_id: Option<String>,
    // The option picked in the dialog's "Comments" dropdown (e.g. First Time, Root Fragment,
    // Backjob). Used by R5, and to look up rule exceptions.
    pub tooth_service_type_id: Option<i32>,
    // The tooth surfaces treated. Empty for services that don't record surfaces.
    pub tooth_surface_ids: Vec<i32>,
}

// What the dialog gets back. The request itself always succeeds (HTTP 200) when the
// verification exists; reject_code tells you whether the code was released:
//   0 = released, approval_code is filled in.
//   anything else = rejected, reject_message explains why and approval_code is None
//   (except code 7, which returns the code that was already released).
//
//   reject_code  meaning
//        0       ok, code released
//        3       R3 daily cap reached
//        4       R4 another dentist already released the same service on the tooth/surface
//        5       R5 same dentist already released the same service/tooth/surface/type
//        6       R2 endorsement limit reached (the code number is 6, not 2)
//        7       R1 a code was already released for this verification
//        8       R6 the tooth was already extracted
#[derive(Debug, Serialize)]
pub struct GetApprovalCodeResponse {
    pub reject_code: i32,
    pub reject_message: String,
    pub approval_code: Option<String>,
}
// endregion: Get Approval Code

// Approval Code Release Check region
// region: Approval Code Release Check
/*
Rules for releasing an approval code. R1 is checked by the handler itself before these run.

  R1 (code 7) - An approval code was already released for this verification.
  R2 (code 6) - The member's released count for the service must be below the endorsement limit.
  R3 (code 3) - At most 3 released codes per dentist, member and service date.
  R4 (code 4) - Same member, service, date, tooth and surface already released by ANOTHER dentist.
  R5 (code 5) - Same member, service, date, tooth, surface and service type already released
                by the SAME dentist.
  R6 (code 8) - The tooth was already extracted. Blocks any service whose date_service_performed
                is after the earliest released extraction date for that member and tooth.

R4, R5 and R6 can be waived per service through the table
treatment_code_release_rules_exceptions (dental_service_id, tooth_service_type_id, rule_code).
A NULL tooth_service_type_id there means the exception applies for any service type.
R1, R2 and R3 cannot be waived.

Example exceptions currently in that table:
  - Simple Tooth Extraction + "Root Fragment"  -> skips R4, R5, R6
  - Permanent Fillings + "Backjob"              -> skips R4, R5
  - Temporary Fillings (any comment)            -> skips R4, R5
  - Recementation of Jacket Crown (any comment) -> skips R4, R5

ORDER OF CHECKS (see check_approval_code_release): R1 (in the handler), then R2, R3, R4,
R5, R6. The first rule that fails decides the reject message; later rules are not run.

KEY TERMS
  - "released": a verification with approval_code IS NOT NULL and status_id = 99.
  - "the current verification": the one the CSR is requesting a code for. It is always
    excluded from the comparisons (otherwise it would conflict with itself).
 */

// The outcome of one rule. code == 0 means the rule passed; any other value is the
// reject_code that is sent back to the dialog, together with the message to show.
#[derive(Debug)]
struct ValidationCheckResult {
    code: i32,
    message: &'static str,
}
impl ValidationCheckResult {
    // A passing result.
    fn ok() -> Self {
        Self {
            code: 0,
            message: "ok",
        }
    }
}

// The rule_code values stored in treatment_code_release_rules_exceptions. Only the rules
// that can be waived have a constant here.
const RULE_R4: &str = "R4";
const RULE_R5: &str = "R5";
const RULE_R6: &str = "R6";

// Names of the dental services that count as a tooth extraction for R6.
// Odontectomy (surgical extraction) is deliberately not listed. Add it here if the client
// wants it to count.
const EXTRACTION_SERVICE_NAMES: [&str; 1] = ["Simple Tooth Extraction"];

// is_rule_exempt() returns true if treatment_code_release_rules_exceptions waives rule_code for
// this dental service and tooth service type. An exception row with a NULL tooth_service_type_id
// applies to every service type; otherwise it must equal the one being released.
async fn is_rule_exempt(
    db: &impl ConnectionTrait,
    dental_service_id: i32,
    tooth_service_type_id: Option<i32>,
    rule_code: &str,
) -> Result<bool, DbErr> {
    let mut type_condition = Condition::any()
        .add(treatment_code_release_rules_exceptions::Column::ToothServiceTypeId.is_null());
    if let Some(type_id) = tooth_service_type_id {
        type_condition = type_condition
            .add(treatment_code_release_rules_exceptions::Column::ToothServiceTypeId.eq(type_id));
    }

    let count = treatment_code_release_rules_exceptions::Entity::find()
        .filter(
            treatment_code_release_rules_exceptions::Column::DentalServiceId.eq(dental_service_id),
        )
        .filter(treatment_code_release_rules_exceptions::Column::RuleCode.eq(rule_code))
        .filter(type_condition)
        .count(db)
        .await?;

    Ok(count > 0)
}

// check_approval_code_release() is the gatekeeper: it decides whether an approval code can
// be released for this verification, given the service details the CSR entered.
//
// It returns the FIRST rule that fails, or ok if they all pass. It never writes anything;
// saving the code is done afterwards by get_approval_code_for_verification_id().
//
// Order: R2, R3, R4, R5, R6. (R1 was already checked by the caller.)
//   - R2 and R3 always apply.
//   - R4, R5 and R6 are skipped for a service/comment combination that has an exception row
//     (see is_rule_exempt). The exception is based on the verification's service and on the
//     service type picked NOW in the dialog, not on earlier verifications.
async fn check_approval_code_release(
    db: &impl ConnectionTrait,
    verification_id: i32,
    date_service_performed: Date,
    tooth_id: Option<String>,
    tooth_surface_ids: Vec<i32>,
    tooth_service_type_id: Option<i32>,
) -> Result<ValidationCheckResult, DbErr> {
    let current_verification = verification::Entity::find_by_id(verification_id)
        .one(db)
        .await?
        .ok_or_else(|| DbErr::Custom(format!("Verification {} not found", verification_id)))?;

    check_release_rules(
        db,
        &current_verification,
        date_service_performed,
        tooth_id,
        tooth_surface_ids,
        tooth_service_type_id,
    )
    .await
}

// check_release_rules() runs R2..R6 against the values in `current_verification`.
//
// It is shared by two callers:
//   - check_approval_code_release(): `current_verification` is the stored row.
//   - edit_verification(): `current_verification` is the stored row with the PROPOSED
//     dental_service_id and tooth_id applied, so the rules judge what the verification
//     would become. The verification's own id is always excluded from the comparisons,
//     so it never conflicts with itself.
async fn check_release_rules(
    db: &impl ConnectionTrait,
    current_verification: &verification::Model,
    date_service_performed: Date,
    tooth_id: Option<String>,
    tooth_surface_ids: Vec<i32>,
    tooth_service_type_id: Option<i32>,
) -> Result<ValidationCheckResult, DbErr> {
    let verification_id = current_verification.id;

    // R2: has the member used up the number of times this service is allowed by their
    // endorsement? Cannot be waived.
    let result = check_service_allowed_by_endorsement_limit(db, current_verification).await?;
    if result.code != 0 {
        return Ok(result);
    }

    // R3: has this dentist already released 3 codes for this member on this service date?
    // Cannot be waived.
    let result = check_other_released_approval_codes_for_same_date(
        db,
        verification_id,
        date_service_performed,
    )
    .await?;
    if result.code != 0 {
        return Ok(result);
    }

    // Sort and de-duplicate the surfaces so that, for example, [3, 3, 1] is treated the same
    // as [1, 3] by the checks below.
    let mut tooth_surface_ids = tooth_surface_ids;
    tooth_surface_ids.sort();
    tooth_surface_ids.dedup();

    // R4: another dentist already released the same service on the same tooth and surface.
    if !is_rule_exempt(
        db,
        current_verification.dental_service_id,
        tooth_service_type_id,
        RULE_R4,
    )
    .await?
    {
        let result = check_no_same_service_on_tooth_and_surface_by_other_dentist(
            db,
            current_verification,
            date_service_performed,
            tooth_id.clone(),
            tooth_surface_ids.clone(),
        )
        .await?;
        if result.code != 0 {
            return Ok(result);
        }
    }

    // R5: the same dentist already released the same service, tooth, surface and service type.
    if !is_rule_exempt(
        db,
        current_verification.dental_service_id,
        tooth_service_type_id,
        RULE_R5,
    )
    .await?
    {
        let result = check_no_same_service_on_tooth_and_surface_by_same_dentist(
            db,
            current_verification,
            date_service_performed,
            tooth_id.clone(),
            tooth_surface_ids,
            tooth_service_type_id,
        )
        .await?;
        if result.code != 0 {
            return Ok(result);
        }
    }

    // R6: the tooth was already extracted.
    if !is_rule_exempt(
        db,
        current_verification.dental_service_id,
        tooth_service_type_id,
        RULE_R6,
    )
    .await?
    {
        let result = check_tooth_not_already_extracted(
            db,
            current_verification,
            date_service_performed,
            tooth_id,
        )
        .await?;
        if result.code != 0 {
            return Ok(result);
        }
    }

    Ok(ValidationCheckResult::ok())
}

// check_service_allowed_by_endorsement_limit() is rule R2 (reject code 6).
// A member belongs to an endorsement (their company/plan), and the endorsement says how many
// times each service may be availed (table endorsement_counts). This checks that the member
// has not already used up that number.
//
//   - Services marked is_unlimited always pass.
//   - If the endorsement has no count row for the service, the allowance is treated as 0,
//     so the service is rejected.
//   - Only released codes for the same member and service count as "used".
//
// Example: allowance 2, member already has 2 released codes for this service -> rejected.
async fn check_service_allowed_by_endorsement_limit(
    db: &impl ConnectionTrait,
    current_verification: &verification::Model,
) -> Result<ValidationCheckResult, DbErr> {
    let verification_id = current_verification.id;

    // ---2 retrieve dental_service record from the verification's dental_service_id
    let dental_service = dental_service::Entity::find_by_id(current_verification.dental_service_id)
        .one(db)
        .await?
        .ok_or_else(|| {
            DbErr::Custom(format!(
                "Dental service {} not found",
                current_verification.dental_service_id
            ))
        })?;

    //---3 if unlimited, no need to check further
    if dental_service.is_unlimited == Some(true) {
        return Ok(ValidationCheckResult::ok());
    }

    // ---4 Get endorsement by first getting the master_list_member record.
    let member = master_list_member::Entity::find_by_id(current_verification.member_id)
        .one(db)
        .await?
        .ok_or_else(|| {
            DbErr::Custom(format!(
                "Master list member {} not found",
                current_verification.member_id
            ))
        })?;

    // ---5 Since dental_service is not unlimited, get the limit from endorsement counts.
    // if the record doesn't exist, assume 0.
    let allowed_count = endorsement_counts::Entity::find()
        .filter(endorsement_counts::Column::EndorsementId.eq(member.endorsement_id))
        .filter(
            endorsement_counts::Column::DentalServicesId.eq(current_verification.dental_service_id),
        )
        .one(db)
        .await?
        .map(|row| row.count)
        .unwrap_or(0);

    // ---6. Count the total number of already released approval codes for this service for this member.
    let released_count = verification::Entity::find()
        .filter(verification::Column::Id.ne(verification_id))
        .filter(verification::Column::MemberId.eq(current_verification.member_id))
        .filter(verification::Column::DentalServiceId.eq(current_verification.dental_service_id))
        .filter(verification::Column::ApprovalCode.is_not_null())
        .filter(verification::Column::StatusId.eq(99))
        .count(db)
        .await? as i32;

    // ----7. Return result
    if released_count >= allowed_count {
        return Ok(ValidationCheckResult {
            code: 6,
            message: "endorsement service limit exceeded for this member",
        });
    }

    Ok(ValidationCheckResult::ok())
}

// check_other_released_approval_codes_for_same_date() is rule R3 (reject code 3).
// A dentist can be given at most 3 approval codes for the same member on the same service
// date, whatever the services are. It counts the released codes already given to this dentist
// for this member on that date; if there are already 3, a 4th is rejected.
// Cannot be waived.
async fn check_other_released_approval_codes_for_same_date(
    db: &impl ConnectionTrait,
    verification_id: i32,
    date_service_performed: Date,
) -> Result<ValidationCheckResult, DbErr> {
    let current_verification = verification::Entity::find_by_id(verification_id)
        .one(db)
        .await?
        .ok_or_else(|| DbErr::Custom(format!("Verification {} not found", verification_id)))?;

    let count = verification::Entity::find()
        .filter(verification::Column::Id.ne(verification_id))
        .filter(verification::Column::DentistId.eq(current_verification.dentist_id))
        .filter(verification::Column::MemberId.eq(current_verification.member_id))
        .filter(verification::Column::DateServicePerformed.eq(date_service_performed))
        .filter(verification::Column::ApprovalCode.is_not_null())
        .filter(verification::Column::StatusId.eq(99))
        .count(db)
        .await?;
    tracing::info!(
        "DentistId:{} MemberID:{} Date:{} have {} occurrences.",
        current_verification.dentist_id,
        current_verification.member_id,
        date_service_performed,
        count
    );

    if count >= 3 {
        return Ok(ValidationCheckResult {
            code: 3,
            message: "approval code release limit exceeded for this dentist, member, and service date",
        });
    }

    Ok(ValidationCheckResult::ok())
}

// same_service_released_condition() builds the condition shared by R4 and R5:
// verifications other than the current one, for the same member and service, on the SAME
// date_service_performed and the same tooth, that already have a released approval code.
//
// Tooth matching is exact: if no tooth is given, it only matches earlier verifications that
// also have no tooth. The two rules then add their own conditions on top (which dentist,
// which service type, and which surfaces).
fn same_service_released_condition(
    current_verification: &verification::Model,
    date_service_performed: Date,
    tooth_id: &Option<String>,
) -> Condition {
    let condition = Condition::all()
        .add(verification::Column::Id.ne(current_verification.id))
        .add(verification::Column::MemberId.eq(current_verification.member_id))
        .add(verification::Column::DentalServiceId.eq(current_verification.dental_service_id))
        .add(verification::Column::DateServicePerformed.eq(date_service_performed))
        .add(verification::Column::ApprovalCode.is_not_null())
        .add(verification::Column::StatusId.eq(99));

    match tooth_id {
        Some(v) => condition.add(verification::Column::ToothId.eq(v.clone())),
        None => condition.add(verification::Column::ToothId.is_null()),
    }
}

// check_no_same_service_on_tooth_and_surface_by_other_dentist() is rule R4 (reject code 4).
// It disallows the same service on the same tooth and surface on the same day if another
// dentist already has a released approval code for it. In plain terms: two different dentists
// can't both be approved for the same work on the same tooth of the same patient on one day.
//
// How surfaces are compared:
//   - Surfaces were chosen: a conflict is an earlier verification that shares AT LEAST ONE of
//     those surfaces.
//   - No surfaces chosen: a conflict is an earlier verification that also has no surfaces.
//
// tooth_surface_ids must already be sorted and de-duplicated.
async fn check_no_same_service_on_tooth_and_surface_by_other_dentist(
    db: &impl ConnectionTrait,
    current_verification: &verification::Model,
    date_service_performed: Date,
    tooth_id: Option<String>,
    tooth_surface_ids: Vec<i32>,
) -> Result<ValidationCheckResult, DbErr> {
    let base_condition =
        same_service_released_condition(current_verification, date_service_performed, &tooth_id);

    // Find if another dentist did the other verifications.
    let mut other_dentist_query = verification::Entity::find()
        .filter(base_condition)
        .filter(verification::Column::DentistId.ne(current_verification.dentist_id));

    if tooth_surface_ids.is_empty() {
        other_dentist_query = other_dentist_query
            .join(
                JoinType::LeftJoin,
                verification::Relation::VerificationToothSurfaces.def(),
            )
            .filter(verification_tooth_surfaces::Column::Id.is_null());
    } else {
        other_dentist_query = other_dentist_query
            .join(
                JoinType::InnerJoin,
                verification::Relation::VerificationToothSurfaces.def(),
            )
            .filter(
                verification_tooth_surfaces::Column::ToothSurfaceId
                    .is_in(tooth_surface_ids.clone()),
            );
    }
    let other_dentist_conflict = other_dentist_query.one(db).await?;

    // If that other dentist exists, error.
    if other_dentist_conflict.is_some() {
        return Ok(ValidationCheckResult {
            code: 4,
            message: "same dental service on same day already has an approved verification on this tooth and surface by another dentist",
        });
    }

    Ok(ValidationCheckResult::ok())
}

// check_no_same_service_on_tooth_and_surface_by_same_dentist() is rule R5 (reject code 5).
// It disallows the same service on the same tooth and surface on the same day if the SAME
// dentist already has a released approval code for it with the same service type.
// The same dentist is allowed to repeat it with a different service type (the "Comments"
// option), for example First Time and then Root Fragment.
//
// Surfaces are compared the same way as in R4 (overlap, or both empty).
// tooth_surface_ids must already be sorted and de-duplicated.
async fn check_no_same_service_on_tooth_and_surface_by_same_dentist(
    db: &impl ConnectionTrait,
    current_verification: &verification::Model,
    date_service_performed: Date,
    tooth_id: Option<String>,
    tooth_surface_ids: Vec<i32>,
    tooth_service_type_id: Option<i32>,
) -> Result<ValidationCheckResult, DbErr> {
    let base_condition =
        same_service_released_condition(current_verification, date_service_performed, &tooth_id);

    // Narrow to the same dentist.
    let mut same_dentist_same_service_type_condition =
        base_condition.add(verification::Column::DentistId.eq(current_verification.dentist_id));

    // Compare service types
    same_dentist_same_service_type_condition = match tooth_service_type_id {
        Some(v) => same_dentist_same_service_type_condition
            .add(verification::Column::ToothServiceTypeId.eq(v)),
        None => same_dentist_same_service_type_condition
            .add(verification::Column::ToothServiceTypeId.is_null()),
    };
    // Find a conflict of same service type.
    let mut same_dentist_query =
        verification::Entity::find().filter(same_dentist_same_service_type_condition);

    if tooth_surface_ids.is_empty() {
        same_dentist_query = same_dentist_query
            .join(
                JoinType::LeftJoin,
                verification::Relation::VerificationToothSurfaces.def(),
            )
            .filter(verification_tooth_surfaces::Column::Id.is_null());
    } else {
        same_dentist_query = same_dentist_query
            .join(
                JoinType::InnerJoin,
                verification::Relation::VerificationToothSurfaces.def(),
            )
            .filter(
                verification_tooth_surfaces::Column::ToothSurfaceId
                    .is_in(tooth_surface_ids.clone()),
            );
    }
    let same_dentist_same_service_type_conflict = same_dentist_query.one(db).await?;

    // If found, return error
    if same_dentist_same_service_type_conflict.is_some() {
        return Ok(ValidationCheckResult {
            code: 5,
            message: "same dental service already has an approved verification on this tooth, surface, and service type for this dentist",
        });
    }

    Ok(ValidationCheckResult::ok())
}

// check_tooth_not_already_extracted() is rule R6 (reject code 8).
// Once a tooth has been extracted (a released approval code exists for an extraction service on
// that member and tooth), no later service can be released on it, whichever dentist did it.
// Only services dated AFTER the extraction are blocked, because dentists sometimes report a
// service long after performing it, so a service dated before the extraction is still valid.
// If the tooth has several released extractions, the earliest one decides.
//
// Example: tooth 11 was extracted on 10 Jan.
//   - A service on 11 dated 1 Feb  -> rejected (after the extraction).
//   - A service on 11 dated 10 Jan -> allowed (same day is not "after").
//   - A service on 11 dated 1 Dec of the year before -> allowed (it happened before).
//   - A service on tooth 12 -> not affected.
//
// Which services count as extractions is set by EXTRACTION_SERVICE_NAMES.
async fn check_tooth_not_already_extracted(
    db: &impl ConnectionTrait,
    current_verification: &verification::Model,
    date_service_performed: Date,
    tooth_id: Option<String>,
) -> Result<ValidationCheckResult, DbErr> {
    // Services that don't record a tooth can't be tied to an extracted tooth, so R6 passes.
    let Some(tooth_id) = tooth_id else {
        return Ok(ValidationCheckResult::ok());
    };

    // Look up the ids of the services that count as an extraction.
    let extraction_service_ids: Vec<i32> = dental_service::Entity::find()
        .filter(dental_service::Column::Name.is_in(EXTRACTION_SERVICE_NAMES))
        .all(db)
        .await?
        .into_iter()
        .map(|service| service.id)
        .collect();

    if extraction_service_ids.is_empty() {
        return Ok(ValidationCheckResult::ok());
    }

    // Find the earliest released extraction on this member's tooth.
    let earliest_extraction = verification::Entity::find()
        .filter(verification::Column::Id.ne(current_verification.id))
        .filter(verification::Column::MemberId.eq(current_verification.member_id))
        .filter(verification::Column::ToothId.eq(tooth_id))
        .filter(verification::Column::DentalServiceId.is_in(extraction_service_ids))
        .filter(verification::Column::ApprovalCode.is_not_null())
        .filter(verification::Column::StatusId.eq(99))
        .filter(verification::Column::DateServicePerformed.is_not_null())
        .order_by_asc(verification::Column::DateServicePerformed)
        .one(db)
        .await?;

    if let Some(extraction) = earliest_extraction {
        if let Some(extraction_date) = extraction.date_service_performed {
            if date_service_performed > extraction_date {
                return Ok(ValidationCheckResult {
                    code: 8,
                    message: "this tooth was already extracted on an earlier date, so no further service can be released for it",
                });
            }
        }
    }

    Ok(ValidationCheckResult::ok())
}

// region: Get Approval Code For Verification ID
// get_approval_code_for_verification_id() is the endpoint behind the "Get Approval Code"
// button in the Approval Code Request dialog. In order, it:
//
//   1. Loads the verification (404 if it doesn't exist).
//   2. R1: if a code was already released, replies with reject code 7 and the existing code.
//   3. Runs the release rules R2..R6 (check_approval_code_release). If one fails, it replies
//      with that rule's reject code and message. NOTHING is saved.
//   4. Otherwise it checks the submitted surface ids exist (400 if not).
//   5. In one database transaction, it generates the code and saves it together with the
//      service details, and replaces the verification's tooth surfaces. The verification
//      becomes Done (status_id = 99). Either everything is saved or nothing is.
//   6. Replies with reject code 0 and the new approval code.
//
// Note that rejections are returned as a normal HTTP 200 response with a non-zero
// reject_code. Only a missing verification or bad surface ids produce HTTP errors.
//
// Known limitation: the rules are checked first and the code is saved afterwards, in
// separate steps. Two requests for conflicting verifications arriving at the very same
// moment could both pass the checks before either is saved.
#[instrument(skip(state, auth_user, payload), err(Debug))]
pub async fn get_approval_code_for_verification_id(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(verification_id): Path<i32>,
    Json(payload): Json<GetApprovalCodeRequest>,
) -> Result<Json<GetApprovalCodeResponse>, (StatusCode, String)> {
    // --- 1. Retrieve the verification row defined by verification_id
    let verification_model = verification::Entity::find()
        .filter(verification::Column::Id.eq(verification_id))
        .one(&state.db)
        .await
        .map_err(internal_error)?
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                format!("Verification {} not found", verification_id),
            )
        })?;

    // R1: a code can only be released once per verification. If one already exists, return it
    // (with reject code 7) so the dialog can show it again instead of issuing a second one.
    if verification_model.approval_code.is_some() || verification_model.status_id == 99 {
        return Ok(Json(GetApprovalCodeResponse {
            reject_code: 7,
            reject_message: "approval code already released for this verification".to_string(),
            approval_code: verification_model.approval_code.clone(),
        }));
    }

    // --- 2. Do checks if the approval code could be released.
    let validation = check_approval_code_release(
        &state.db,
        verification_id,
        payload.date_service_performed,
        payload.tooth_id.clone(),
        payload.tooth_surface_ids.clone(),
        payload.tooth_service_type_id,
    )
    .await
    .map_err(internal_error)?;

    // --- 2a. If there was an issue, return the code and message.
    if validation.code != 0 {
        return Ok(Json(GetApprovalCodeResponse {
            reject_code: validation.code,
            reject_message: validation.message.to_string(),
            approval_code: None,
        }));
    }

    // --- 3. There were no problems. All clear. Save the approval code.
    // Sort and de-duplicate the surfaces so each surface is stored only once.
    let mut tooth_surface_ids = payload.tooth_surface_ids.clone();
    tooth_surface_ids.sort();
    tooth_surface_ids.dedup();

    // validate submitted tooth_surface_ids before saving: every id must exist in tooth_surface.
    if !tooth_surface_ids.is_empty() {
        let found_count = tooth_surface::Entity::find()
            .filter(tooth_surface::Column::Id.is_in(tooth_surface_ids.clone()))
            .count(&state.db)
            .await
            .map_err(internal_error)?;

        if found_count != tooth_surface_ids.len() as u64 {
            return Err((
                StatusCode::BAD_REQUEST,
                "One or more tooth_surface_ids are invalid".to_string(),
            ));
        }
    }

    // Use transaction so verification update and surface rows save together
    let txn = state.db.begin().await.map_err(internal_error)?;

    // The code is derived from the verification id (see generate_approval_code), so it can
    // be decoded back to the verification later without storing a lookup table.
    let approval_code = generate_approval_code(verification_id);

    // Record the service details and who approved it and when, then mark it Done.
    // These details are saved now (not when the verification was created) because they are
    // only known once the CSR fills in the dialog.
    let mut verification_active: verification::ActiveModel = verification_model.into();
    verification_active.date_service_performed = Set(Some(payload.date_service_performed));
    verification_active.tooth_id = Set(payload.tooth_id.clone());

    verification_active.tooth_service_type_id = Set(payload.tooth_service_type_id);
    verification_active.approved_by = Set(Some(auth_user.claims.email.clone()));
    verification_active.approval_date = Set(Some(Utc::now().into()));
    verification_active.approval_code = Set(Some(approval_code.clone()));
    verification_active.status_id = Set(99); // 99 is "Done"

    verification_active
        .update(&txn)
        .await
        .map_err(internal_error)?;

    // Replace the surfaces: delete any existing rows for this verification, then insert the
    // submitted ones below. (Surfaces live in their own table, one row per surface, because
    // R4 and R5 compare them.)
    verification_tooth_surfaces::Entity::delete_many()
        .filter(verification_tooth_surfaces::Column::VerificationId.eq(verification_id))
        .exec(&txn)
        .await
        .map_err(internal_error)?;

    // Insert the submitted tooth surface rows.
    if !tooth_surface_ids.is_empty() {
        let surface_models = tooth_surface_ids
            .into_iter()
            .map(
                |tooth_surface_id| verification_tooth_surfaces::ActiveModel {
                    verification_id: Set(verification_id),
                    tooth_surface_id: Set(tooth_surface_id),
                    ..Default::default()
                },
            )
            .collect::<Vec<_>>();

        verification_tooth_surfaces::Entity::insert_many(surface_models)
            .exec(&txn)
            .await
            .map_err(internal_error)?;
    }

    // Nothing is permanent until this commit. If any step above failed, the transaction is
    // dropped and rolled back, so a half-saved approval can't exist.
    txn.commit().await.map_err(internal_error)?;

    // --- 4. Return the response.
    Ok(Json(GetApprovalCodeResponse {
        reject_code: 0,
        reject_message: "ok".to_string(),
        approval_code: Some(approval_code),
    }))
}

// endregion: Get Approval Code for Verification ID

// Edit Verification region
// region: Edit Verification

// dental_service.type_id value that marks a high-end service (see get_all_verifications).
const HIGH_END_SERVICE_TYPE_ID: i32 = 3;

// The status_id of a verification that has an approval code released ("Done").
const STATUS_DONE: i32 = 99;

// What the Edit Verification dialog sends. Only the procedure (dental service) and the tooth
// number can be changed. The service date, surfaces, Comments option, dentist, member and the
// approval code itself are kept as they are.
#[derive(Debug, Deserialize)]
pub struct EditVerificationRequest {
    pub dental_service_id: i32,
    // None for procedures that don't record a tooth.
    pub tooth_id: Option<String>,
}

// The reply to an edit. Like the approval code request, a rule rejection is an HTTP 200 with a
// non-zero reject_code (same codes as GetApprovalCodeResponse); only a missing verification or
// invalid input produce HTTP errors.
//   reject_code 0   = saved.
//   reject_code > 0 = rejected by a release rule, nothing was saved.
//   reject_code -1  = not editable (not Done, or changing between high-end and regular).
#[derive(Debug, Serialize)]
pub struct EditVerificationResponse {
    pub reject_code: i32,
    pub reject_message: String,
}

impl EditVerificationResponse {
    fn saved() -> Self {
        Self {
            reject_code: 0,
            reject_message: "ok".to_string(),
        }
    }
    fn not_editable(message: &str) -> Self {
        Self {
            reject_code: -1,
            reject_message: message.to_string(),
        }
    }
}

// edit_verification() lets a CSR correct the procedure and tooth number of a verification
// whose approval code was already released. In order, it:
//
//   1. Loads the verification (404 if missing) and requires it to be Done (status_id = 99).
//   2. Loads the new procedure (400 if missing or inactive).
//   3. Blocks changing between a high-end and a regular procedure, because high-end ones need
//      uploaded files and a dentist approval that a regular verification never went through.
//   4. Normalises the tooth: a procedure that records a tooth needs one; a procedure that
//      doesn't gets the tooth (and any stored surfaces) cleared.
//   5. Re-runs the release rules R2..R6 for what the verification WOULD become. The
//      verification itself is excluded, so it doesn't conflict with its own current values.
//      Nothing is saved if a rule fails.
//   6. In one transaction, updates the procedure and tooth, clears surfaces if the new
//      procedure doesn't record them, and writes a row to verification_edit_log.
//
// The approval code, status, approved_by and approval_date are NOT changed.
//
// If nothing actually changed (same procedure and tooth), it replies ok without writing
// anything, so the audit log only contains real edits.
#[instrument(skip(state, auth_user, payload), err(Debug))]
pub async fn edit_verification(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(verification_id): Path<i32>,
    Json(payload): Json<EditVerificationRequest>,
) -> Result<Json<EditVerificationResponse>, (StatusCode, String)> {
    apply_verification_edit(&state.db, verification_id, payload, &auth_user.claims.email)
        .await
        .map(Json)
}

// apply_verification_edit() does the work of edit_verification() (see the steps there). It is a
// separate function that takes the database and the editor's email so it can be tested without
// an HTTP request.
async fn apply_verification_edit<Db>(
    db: &Db,
    verification_id: i32,
    payload: EditVerificationRequest,
    edited_by: &str,
) -> Result<EditVerificationResponse, (StatusCode, String)>
where
    Db: ConnectionTrait + TransactionTrait,
{
    // --- 1. Load the verification and make sure it can be edited.
    let current = verification::Entity::find_by_id(verification_id)
        .one(db)
        .await
        .map_err(internal_error)?
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                format!("Verification {} not found", verification_id),
            )
        })?;

    if current.status_id != STATUS_DONE {
        return Ok(EditVerificationResponse::not_editable(
            "only a verification with a released approval code can be edited",
        ));
    }

    // --- 2. Load the current and the new procedure.
    let old_service = dental_service::Entity::find_by_id(current.dental_service_id)
        .one(db)
        .await
        .map_err(internal_error)?
        .ok_or_else(|| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Dental service {} not found", current.dental_service_id),
            )
        })?;

    let new_service = dental_service::Entity::find_by_id(payload.dental_service_id)
        .one(db)
        .await
        .map_err(internal_error)?
        .ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                format!("Dental service {} not found", payload.dental_service_id),
            )
        })?;

    // Keeping the current procedure is always allowed, even if it was deactivated since.
    if !new_service.active && new_service.id != old_service.id {
        return Err((
            StatusCode::BAD_REQUEST,
            "The selected dental service is not active".to_string(),
        ));
    }

    // --- 3. High-end <-> regular changes are not allowed.
    let old_is_high_end = old_service.type_id == HIGH_END_SERVICE_TYPE_ID;
    let new_is_high_end = new_service.type_id == HIGH_END_SERVICE_TYPE_ID;
    if old_is_high_end != new_is_high_end {
        return Ok(EditVerificationResponse::not_editable(
            "a high-end procedure cannot be changed to a regular one, or the other way around",
        ));
    }

    // --- 4. Normalise the tooth for the new procedure.
    let proposed_tooth_id = payload
        .tooth_id
        .as_deref()
        .map(str::trim)
        .filter(|tooth| !tooth.is_empty())
        .map(String::from);

    let proposed_tooth_id = if new_service.record_tooth {
        match proposed_tooth_id {
            Some(tooth) => Some(tooth),
            None => {
                return Err((
                    StatusCode::BAD_REQUEST,
                    "A tooth number is required for this dental service".to_string(),
                ));
            }
        }
    } else {
        None
    };

    // Nothing to do if neither the procedure nor the tooth changed.
    if new_service.id == current.dental_service_id && proposed_tooth_id == current.tooth_id {
        return Ok(EditVerificationResponse::saved());
    }

    // The surfaces and the Comments option are not editable here, so the rules are checked
    // against the ones already stored. A procedure that doesn't record surfaces has them cleared.
    let clear_surfaces = !new_service.record_surface;
    let stored_surface_ids: Vec<i32> = if clear_surfaces {
        Vec::new()
    } else {
        verification_tooth_surfaces::Entity::find()
            .filter(verification_tooth_surfaces::Column::VerificationId.eq(verification_id))
            .all(db)
            .await
            .map_err(internal_error)?
            .into_iter()
            .map(|row| row.tooth_surface_id)
            .collect()
    };

    // A procedure that records surfaces must keep at least one. If the stored verification has
    // none (the old procedure didn't record surfaces), the CSR can't supply them in this dialog.
    if new_service.record_surface && stored_surface_ids.is_empty() {
        return Ok(EditVerificationResponse::not_editable(
            "the selected procedure needs tooth surfaces, which cannot be edited here",
        ));
    }

    // A verification that was Done always has a service date. Guard anyway rather than unwrap.
    let Some(date_service_performed) = current.date_service_performed else {
        return Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Verification {} has no service date", verification_id),
        ));
    };

    // --- 5. Re-run the release rules for what the verification would become.
    let mut proposed = current.clone();
    proposed.dental_service_id = new_service.id;
    proposed.tooth_id = proposed_tooth_id.clone();

    let validation = check_release_rules(
        db,
        &proposed,
        date_service_performed,
        proposed_tooth_id.clone(),
        stored_surface_ids,
        current.tooth_service_type_id,
    )
    .await
    .map_err(internal_error)?;

    if validation.code != 0 {
        return Ok(EditVerificationResponse {
            reject_code: validation.code,
            reject_message: validation.message.to_string(),
        });
    }

    // --- 6. Save the edit and its audit row together.
    let txn = db.begin().await.map_err(internal_error)?;

    let old_service_id = current.dental_service_id;
    let old_tooth_id = current.tooth_id.clone();

    let mut active: verification::ActiveModel = current.into();
    active.dental_service_id = Set(new_service.id);
    active.tooth_id = Set(proposed_tooth_id.clone());
    active.update(&txn).await.map_err(internal_error)?;

    if clear_surfaces {
        verification_tooth_surfaces::Entity::delete_many()
            .filter(verification_tooth_surfaces::Column::VerificationId.eq(verification_id))
            .exec(&txn)
            .await
            .map_err(internal_error)?;
    }

    verification_edit_log::ActiveModel {
        verification_id: Set(verification_id),
        edited_by: Set(edited_by.to_string()),
        edited_on: Set(Utc::now().into()),
        old_dental_service_id: Set(old_service_id),
        new_dental_service_id: Set(new_service.id),
        old_tooth_id: Set(old_tooth_id),
        new_tooth_id: Set(proposed_tooth_id),
        ..Default::default()
    }
    .insert(&txn)
    .await
    .map_err(internal_error)?;

    txn.commit().await.map_err(internal_error)?;

    Ok(EditVerificationResponse::saved())
}
// endregion: Edit Verification

// region: generate_approval_code
/*
 How an approval code is built. The code is NOT random and NOT stored in a lookup table:
 it is computed from the verification id, so it can be turned back into that id (and
 checked for tampering) later by decode_approval_code().

 A code looks like  ABC-DEF-GHJ  (9 letters/digits in 3 groups of 3). It is made of:
   - an ID part (5 characters): the verification id, scrambled by XOR with a secret mask so
     that consecutive ids don't produce visibly consecutive codes.
   - a TAG part (4 characters): a short signature (HMAC-SHA256 of the id with a secret) that
     proves the code was issued by this system. Someone who guesses a code can't produce a
     valid tag without the secret.
 Both parts are written in base 32 using an alphabet that leaves out easily confused
 characters (no I, O, 0, 1) so codes are easier to read out over the phone.
*/

use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

// 32 symbols = 5 bits per character. I, O, 0 and 1 are left out to avoid mix-ups.
const APPROVAL_CODE_ALPHABET: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
// 5 characters x 5 bits = 25 bits for the id part (room for ids up to ~33 million).
const ID_PART_LEN: usize = 5;
// 4 characters x 5 bits = 20 bits for the tag part.
const TAG_PART_LEN: usize = 4;

// generate_approval_code() turns a verification id into its approval code, e.g. "ABC-DEF-GHJ".
// The same id always gives the same code.
//
// Note: the secret is written directly in the source code. Anyone with the source can
// generate valid codes, and changing the secret would make every existing code undecodable.
fn generate_approval_code(verification_id: i32) -> String {
    assert!(verification_id >= 0, "verification_id must be non-negative");

    let secret = "Dental Network Company's Random Secret";
    let id_u64 = verification_id as u64;

    // Step 1: derive a fixed 25-bit mask from the secret. It is the same for every code.
    let mut mask_mac =
        <HmacSha256 as KeyInit>::new_from_slice(secret.as_bytes()).expect("invalid HMAC key");
    mask_mac.update(b"approval-code-mask:v1");
    let mask_bytes = mask_mac.finalize().into_bytes();

    let mut mask_arr = [0u8; 8];
    mask_arr.copy_from_slice(&mask_bytes[..8]);
    let mask_25 = u64::from_be_bytes(mask_arr) & ((1u64 << 25) - 1);

    // Step 2: scramble the id by XOR with the mask. XOR is reversible: doing it again with
    // the same mask gives the original id back (that is what decode does).
    let obfuscated_id = id_u64 ^ mask_25;

    // Step 3: compute the 20-bit signature (tag) of this specific id.
    let mut tag_mac =
        <HmacSha256 as KeyInit>::new_from_slice(secret.as_bytes()).expect("invalid HMAC key");
    tag_mac.update(b"approval-code-tag:v1:");
    tag_mac.update(verification_id.to_string().as_bytes());
    let tag_bytes = tag_mac.finalize().into_bytes();

    let mut tag_arr = [0u8; 4];
    tag_arr.copy_from_slice(&tag_bytes[..4]);
    let tag_20 = (u32::from_be_bytes(tag_arr) >> 12) & ((1u32 << 20) - 1);

    // Step 4: write both numbers as fixed-length base-32 text and join them with hyphens.
    let id_part = encode_base32_fixed(obfuscated_id, ID_PART_LEN);
    let tag_part = encode_base32_fixed(tag_20 as u64, TAG_PART_LEN);

    let raw = format!("{id_part}{tag_part}");
    format_approval_code(&raw)
}

// encode_base32_fixed() writes a number as exactly `len` base-32 characters, padded on the
// left with the first symbol of the alphabet ("A", which stands for 0).
fn encode_base32_fixed(mut value: u64, len: usize) -> String {
    let mut out = vec!['A'; len];
    for i in (0..len).rev() {
        let idx = (value & 0b1_1111) as usize;
        out[i] = APPROVAL_CODE_ALPHABET[idx] as char;
        value >>= 5;
    }

    out.into_iter().collect()
}

// format_approval_code() inserts a hyphen after every 3 characters: "ABCDEFGHJ" -> "ABC-DEF-GHJ".
fn format_approval_code(raw: &str) -> String {
    debug_assert_eq!(raw.len(), 9);

    let mut out = String::with_capacity(11);
    for (i, ch) in raw.chars().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push('-');
        }
        out.push(ch);
    }
    out
}

// endregion: generate_approval_code

// region HTTP Check Approval Code

// The answer to "is this a genuine approval code?". verification_id is only filled in when it is.
#[derive(Debug, Serialize, Deserialize)]
pub struct CheckApprovalCodeResponse {
    pub is_approval_code: bool,
    pub verification_id: Option<i32>,
}

// check_approval_code() lets anyone holding a code check it. It only checks that the code is
// well-formed and correctly signed (via decode_approval_code); it does not look in the
// database, so it does not say whether that verification still exists or is cancelled.
pub async fn check_approval_code(
    Path(code): Path<String>,
) -> Result<Json<CheckApprovalCodeResponse>, (StatusCode, String)> {
    tracing::info!("check_approval_code: {}", code);
    let verification_id = decode_approval_code(&code);

    Ok(Json(CheckApprovalCodeResponse {
        is_approval_code: verification_id.is_some(),
        verification_id,
    }))
}

// endregion HTTP Check Approval Code

// Check Approval Code region
// region: Check Approval Code
// decode_approval_code() is the reverse of generate_approval_code(): it takes a code like
// "ABC-DEF-GHJ" and returns the verification id inside it, or None if the code is not valid
// (wrong shape, characters outside the alphabet, or a signature that doesn't match).
//
// It works by undoing the steps of generate_approval_code and then recomputing the signature
// for the id it found. If the signature on the code equals the recomputed one, the code was
// issued by this system.
pub fn decode_approval_code(code: &str) -> Option<i32> {
    let secret = "Dental Network Company's Random Secret";

    // 1. Check format: AAA-BBB-CCC
    if code.len() != 11 {
        return None;
    }

    let bytes = code.as_bytes();
    if bytes[3] != b'-' || bytes[7] != b'-' {
        return None;
    }

    // 2. Remove hyphens
    let raw: String = code.chars().filter(|&c| c != '-').collect();
    if raw.len() != ID_PART_LEN + TAG_PART_LEN {
        return None;
    }

    let id_part = &raw[..ID_PART_LEN];
    let tag_part = &raw[ID_PART_LEN..];

    // 3. Decode both parts from your custom base32 alphabet
    let obfuscated_id = decode_base32_fixed(id_part)?;
    let supplied_tag = decode_base32_fixed(tag_part)? as u32;

    // 4. Rebuild the same 25-bit mask
    let mut mask_mac =
        <HmacSha256 as KeyInit>::new_from_slice(secret.as_bytes()).expect("invalid HMAC key");
    mask_mac.update(b"approval-code-mask:v1");
    let mask_bytes = mask_mac.finalize().into_bytes();

    let mut mask_arr = [0u8; 8];
    mask_arr.copy_from_slice(&mask_bytes[..8]);
    let mask_25 = u64::from_be_bytes(mask_arr) & ((1u64 << 25) - 1);

    // 5. Reverse the obfuscation
    let verification_id_u64 = obfuscated_id ^ mask_25;

    // Must fit in i32 and be non-negative
    if verification_id_u64 > i32::MAX as u64 {
        return None;
    }
    let verification_id = verification_id_u64 as i32;

    // 6. Recompute the expected 20-bit tag
    let mut tag_mac =
        <HmacSha256 as KeyInit>::new_from_slice(secret.as_bytes()).expect("invalid HMAC key");
    tag_mac.update(b"approval-code-tag:v1:");
    tag_mac.update(verification_id.to_string().as_bytes());
    let tag_bytes = tag_mac.finalize().into_bytes();

    let mut tag_arr = [0u8; 4];
    tag_arr.copy_from_slice(&tag_bytes[..4]);
    let expected_tag = (u32::from_be_bytes(tag_arr) >> 12) & ((1u32 << 20) - 1);

    // 7. Compare supplied vs. expected tag
    if supplied_tag != expected_tag {
        return None;
    }

    Some(verification_id)
}

// is_approval_code() is true if the text is a valid, correctly signed approval code.
pub fn is_approval_code(code: &str) -> bool {
    decode_approval_code(code).is_some()
}

// decode_base32_fixed() is the reverse of encode_base32_fixed(): it reads base-32 text back
// into a number. Returns None if any character is not in the alphabet.
fn decode_base32_fixed(s: &str) -> Option<u64> {
    let mut value = 0u64;

    for ch in s.chars() {
        let idx = approval_code_char_index(ch)?;
        value = (value << 5) | idx as u64;
    }

    Some(value)
}

// approval_code_char_index() returns the position (0..31) of a character in the alphabet.
// Case-insensitive, so "abc-def-ghj" works the same as "ABC-DEF-GHJ".
fn approval_code_char_index(ch: char) -> Option<u8> {
    let upper = ch.to_ascii_uppercase() as u8;
    APPROVAL_CODE_ALPHABET
        .iter()
        .position(|&c| c == upper)
        .map(|i| i as u8)
}

// endregion: Check Approval Code

// Approval Code Release Rule Tests region
// region: Approval Code Release Rule Tests
// These tests need the database in DATABASE_URL, with migrations applied. Each test works
// inside a transaction that is never committed, so nothing is left behind.
#[cfg(test)]
mod release_rule_tests {
    use super::*;
    use sea_orm::{Database, DatabaseTransaction, Statement};

    const DONE: i32 = 99;

    struct Ctx {
        member: i32,
        dentist_a: i32,
        dentist_b: i32,
        clinic: i32,
        extraction: i32,
        temp_filling: i32,
        perm_filling_tooth: i32,
        checkup: i32,
        root_fragment: i32,
        backjob: i32,
        first_time: i32,
    }

    async fn scalar(txn: &DatabaseTransaction, sql: String) -> i32 {
        txn.query_one_raw(Statement::from_string(txn.get_database_backend(), sql))
            .await
            .unwrap()
            .expect("row not found")
            .try_get("", "id")
            .unwrap()
    }

    async fn begin() -> (DatabaseTransaction, Ctx) {
        dotenvy::dotenv().ok();
        let url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
        let txn = Database::connect(url)
            .await
            .expect("connect")
            .begin()
            .await
            .unwrap();
        let by_name = |t: &str, n: &str| format!("SELECT id FROM {t} WHERE name = '{n}'");
        let ctx = Ctx {
            // A member with no verifications, so existing data can't interfere.
            member: scalar(
                &txn,
                "SELECT id FROM master_list_member m WHERE NOT EXISTS \
                (SELECT 1 FROM verification v WHERE v.member_id = m.id) ORDER BY id LIMIT 1"
                    .into(),
            )
            .await,
            dentist_a: scalar(&txn, "SELECT id FROM dentist ORDER BY id LIMIT 1".into()).await,
            dentist_b: scalar(
                &txn,
                "SELECT id FROM dentist ORDER BY id OFFSET 1 LIMIT 1".into(),
            )
            .await,
            clinic: scalar(
                &txn,
                "SELECT id FROM dental_clinic ORDER BY id LIMIT 1".into(),
            )
            .await,
            extraction: scalar(&txn, by_name("dental_service", "Simple Tooth Extraction")).await,
            temp_filling: scalar(&txn, by_name("dental_service", "Temporary Fillings")).await,
            perm_filling_tooth: scalar(
                &txn,
                by_name("dental_service", "Permanent Fillings (per Tooth)"),
            )
            .await,
            checkup: scalar(&txn, by_name("dental_service", "Checkup/ Consultation")).await,
            root_fragment: scalar(&txn, by_name("tooth_service_type", "Root Fragment")).await,
            backjob: scalar(&txn, by_name("tooth_service_type", "Backjob")).await,
            first_time: scalar(&txn, by_name("tooth_service_type", "First Time")).await,
        };
        // Neutralise R2 (endorsement limit) so these tests only exercise R4, R5 and R6.
        txn.execute_unprepared("UPDATE dental_service SET is_unlimited = TRUE")
            .await
            .unwrap();
        (txn, ctx)
    }

    fn day(s: &str) -> Date {
        s.parse().unwrap()
    }

    // Inserts a verification. released = true makes it a released (Done, with code) one.
    async fn insert(
        txn: &DatabaseTransaction,
        c: &Ctx,
        dentist: i32,
        service: i32,
        date: &str,
        tooth: Option<&str>,
        service_type: Option<i32>,
        released: bool,
    ) -> i32 {
        let (status, code) = if released {
            (DONE, "'TESTCODE'")
        } else {
            (1, "NULL")
        };
        let tooth = tooth.map_or("NULL".to_string(), |t| format!("'{t}'"));
        let service_type = service_type.map_or("NULL".to_string(), |t| t.to_string());
        scalar(
            txn,
            format!(
                "INSERT INTO verification (created_by, dentist_id, member_id, dental_service_id, \
                 date_service_performed, status_id, approval_code, tooth_id, tooth_service_type_id, \
                 dental_clinic_id) VALUES ('test', {dentist}, {}, {service}, '{date}', {status}, \
                 {code}, {tooth}, {service_type}, {}) RETURNING id",
                c.member, c.clinic
            ),
        )
        .await
    }

    // Runs the real release check and returns its reject code (0 = ok).
    async fn code(
        txn: &DatabaseTransaction,
        id: i32,
        date: &str,
        tooth: Option<&str>,
        service_type: Option<i32>,
    ) -> i32 {
        check_approval_code_release(
            txn,
            id,
            day(date),
            tooth.map(String::from),
            vec![],
            service_type,
        )
        .await
        .unwrap()
        .code
    }

    // --- R4: another dentist, same service/tooth/date ---
    #[tokio::test]
    async fn r4_blocks_other_dentist_duplicate() {
        let (txn, c) = begin().await;
        insert(
            &txn,
            &c,
            c.dentist_a,
            c.checkup,
            "2026-01-10",
            Some("11"),
            None,
            true,
        )
        .await;
        let v = insert(
            &txn,
            &c,
            c.dentist_b,
            c.checkup,
            "2026-01-10",
            Some("11"),
            None,
            false,
        )
        .await;
        assert_eq!(code(&txn, v, "2026-01-10", Some("11"), None).await, 4);
    }

    #[tokio::test]
    async fn r4_allows_different_tooth() {
        let (txn, c) = begin().await;
        insert(
            &txn,
            &c,
            c.dentist_a,
            c.checkup,
            "2026-01-10",
            Some("11"),
            None,
            true,
        )
        .await;
        let v = insert(
            &txn,
            &c,
            c.dentist_b,
            c.checkup,
            "2026-01-10",
            Some("12"),
            None,
            false,
        )
        .await;
        assert_eq!(code(&txn, v, "2026-01-10", Some("12"), None).await, 0);
    }

    #[tokio::test]
    async fn r4_waived_for_temporary_fillings_any_type() {
        let (txn, c) = begin().await;
        insert(
            &txn,
            &c,
            c.dentist_a,
            c.temp_filling,
            "2026-01-10",
            Some("11"),
            None,
            true,
        )
        .await;
        let v = insert(
            &txn,
            &c,
            c.dentist_b,
            c.temp_filling,
            "2026-01-10",
            Some("11"),
            None,
            false,
        )
        .await;
        assert_eq!(code(&txn, v, "2026-01-10", Some("11"), None).await, 0);
    }

    // --- R5: same dentist, same service type ---
    #[tokio::test]
    async fn r5_blocks_same_dentist_same_type() {
        let (txn, c) = begin().await;
        insert(
            &txn,
            &c,
            c.dentist_a,
            c.checkup,
            "2026-01-10",
            Some("11"),
            Some(c.first_time),
            true,
        )
        .await;
        let v = insert(
            &txn,
            &c,
            c.dentist_a,
            c.checkup,
            "2026-01-10",
            Some("11"),
            Some(c.first_time),
            false,
        )
        .await;
        assert_eq!(
            code(&txn, v, "2026-01-10", Some("11"), Some(c.first_time)).await,
            5
        );
    }

    #[tokio::test]
    async fn r5_allows_same_dentist_different_type() {
        let (txn, c) = begin().await;
        insert(
            &txn,
            &c,
            c.dentist_a,
            c.checkup,
            "2026-01-10",
            Some("11"),
            Some(c.first_time),
            true,
        )
        .await;
        let v = insert(
            &txn,
            &c,
            c.dentist_a,
            c.checkup,
            "2026-01-10",
            Some("11"),
            Some(c.root_fragment),
            false,
        )
        .await;
        assert_eq!(
            code(&txn, v, "2026-01-10", Some("11"), Some(c.root_fragment)).await,
            0
        );
    }

    #[tokio::test]
    async fn r5_waived_for_permanent_filling_only_with_backjob() {
        let (txn, c) = begin().await;
        // Backjob: waived.
        insert(
            &txn,
            &c,
            c.dentist_a,
            c.perm_filling_tooth,
            "2026-01-10",
            Some("11"),
            Some(c.backjob),
            true,
        )
        .await;
        let v = insert(
            &txn,
            &c,
            c.dentist_a,
            c.perm_filling_tooth,
            "2026-01-10",
            Some("11"),
            Some(c.backjob),
            false,
        )
        .await;
        assert_eq!(
            code(&txn, v, "2026-01-10", Some("11"), Some(c.backjob)).await,
            0
        );
        // First Time: NOT waived (exception is Backjob-specific).
        insert(
            &txn,
            &c,
            c.dentist_a,
            c.perm_filling_tooth,
            "2026-01-11",
            Some("12"),
            Some(c.first_time),
            true,
        )
        .await;
        let v2 = insert(
            &txn,
            &c,
            c.dentist_a,
            c.perm_filling_tooth,
            "2026-01-11",
            Some("12"),
            Some(c.first_time),
            false,
        )
        .await;
        assert_eq!(
            code(&txn, v2, "2026-01-11", Some("12"), Some(c.first_time)).await,
            5
        );
    }

    // --- R6: extracted tooth ---
    #[tokio::test]
    async fn r6_blocks_service_after_extraction() {
        let (txn, c) = begin().await;
        insert(
            &txn,
            &c,
            c.dentist_a,
            c.extraction,
            "2026-01-10",
            Some("11"),
            None,
            true,
        )
        .await;
        let v = insert(
            &txn,
            &c,
            c.dentist_b,
            c.checkup,
            "2026-02-01",
            Some("11"),
            None,
            false,
        )
        .await;
        assert_eq!(code(&txn, v, "2026-02-01", Some("11"), None).await, 8);
    }

    #[tokio::test]
    async fn r6_allows_service_dated_before_extraction() {
        let (txn, c) = begin().await;
        insert(
            &txn,
            &c,
            c.dentist_a,
            c.extraction,
            "2026-01-10",
            Some("11"),
            None,
            true,
        )
        .await;
        let v = insert(
            &txn,
            &c,
            c.dentist_b,
            c.checkup,
            "2025-12-01",
            Some("11"),
            None,
            false,
        )
        .await;
        assert_eq!(code(&txn, v, "2025-12-01", Some("11"), None).await, 0);
    }

    #[tokio::test]
    async fn r6_allows_service_on_same_day_as_extraction() {
        let (txn, c) = begin().await;
        insert(
            &txn,
            &c,
            c.dentist_a,
            c.extraction,
            "2026-01-10",
            Some("11"),
            None,
            true,
        )
        .await;
        let v = insert(
            &txn,
            &c,
            c.dentist_b,
            c.checkup,
            "2026-01-10",
            Some("11"),
            None,
            false,
        )
        .await;
        assert_eq!(code(&txn, v, "2026-01-10", Some("11"), None).await, 0);
    }

    #[tokio::test]
    async fn r6_ignores_other_teeth_and_unreleased_extractions() {
        let (txn, c) = begin().await;
        insert(
            &txn,
            &c,
            c.dentist_a,
            c.extraction,
            "2026-01-10",
            Some("11"),
            None,
            true,
        )
        .await;
        let other_tooth = insert(
            &txn,
            &c,
            c.dentist_b,
            c.checkup,
            "2026-02-01",
            Some("12"),
            None,
            false,
        )
        .await;
        assert_eq!(
            code(&txn, other_tooth, "2026-02-01", Some("12"), None).await,
            0
        );
        // An unreleased extraction on tooth 21 must not block anything.
        insert(
            &txn,
            &c,
            c.dentist_a,
            c.extraction,
            "2026-01-10",
            Some("21"),
            None,
            false,
        )
        .await;
        let v = insert(
            &txn,
            &c,
            c.dentist_b,
            c.checkup,
            "2026-02-01",
            Some("21"),
            None,
            false,
        )
        .await;
        assert_eq!(code(&txn, v, "2026-02-01", Some("21"), None).await, 0);
    }

    #[tokio::test]
    async fn r6_uses_earliest_extraction() {
        let (txn, c) = begin().await;
        insert(
            &txn,
            &c,
            c.dentist_a,
            c.extraction,
            "2026-03-01",
            Some("11"),
            None,
            true,
        )
        .await;
        insert(
            &txn,
            &c,
            c.dentist_b,
            c.extraction,
            "2026-01-01",
            Some("11"),
            None,
            true,
        )
        .await;
        // After the earlier extraction (Jan 1) but before the later one (Mar 1): blocked.
        let v = insert(
            &txn,
            &c,
            c.dentist_a,
            c.checkup,
            "2026-02-01",
            Some("11"),
            None,
            false,
        )
        .await;
        assert_eq!(code(&txn, v, "2026-02-01", Some("11"), None).await, 8);
    }

    #[tokio::test]
    async fn r6_waived_for_root_fragment_extraction_only() {
        let (txn, c) = begin().await;
        insert(
            &txn,
            &c,
            c.dentist_a,
            c.extraction,
            "2026-01-10",
            Some("11"),
            None,
            true,
        )
        .await;
        // Second extraction with Root Fragment on the extracted tooth: R6 waived.
        let rf = insert(
            &txn,
            &c,
            c.dentist_b,
            c.extraction,
            "2026-02-01",
            Some("11"),
            Some(c.root_fragment),
            false,
        )
        .await;
        assert_eq!(
            code(&txn, rf, "2026-02-01", Some("11"), Some(c.root_fragment)).await,
            0
        );
        // Same extraction with no service type: R6 still applies.
        let plain = insert(
            &txn,
            &c,
            c.dentist_b,
            c.extraction,
            "2026-02-01",
            Some("11"),
            None,
            false,
        )
        .await;
        assert_eq!(code(&txn, plain, "2026-02-01", Some("11"), None).await, 8);
    }

    #[tokio::test]
    async fn r6_does_not_apply_without_a_tooth() {
        let (txn, c) = begin().await;
        insert(
            &txn,
            &c,
            c.dentist_a,
            c.extraction,
            "2026-01-10",
            Some("11"),
            None,
            true,
        )
        .await;
        let v = insert(
            &txn,
            &c,
            c.dentist_b,
            c.checkup,
            "2026-02-01",
            None,
            None,
            false,
        )
        .await;
        assert_eq!(code(&txn, v, "2026-02-01", None, None).await, 0);
    }
}
// endregion: Approval Code Release Rule Tests

// Edit Verification Tests region
// region: Edit Verification Tests
// These tests need the database in DATABASE_URL, with migrations applied. Each test works
// inside a transaction that is never committed, so nothing is left behind.
#[cfg(test)]
mod edit_verification_tests {
    use super::*;
    use sea_orm::{Database, DatabaseTransaction, Statement};

    struct Ctx {
        member: i32,
        dentist_a: i32,
        dentist_b: i32,
        clinic: i32,
        extraction: i32,
        checkup: i32,
        perm_filling_tooth: i32,
        perm_filling_surface: i32,
        // A regular, active service that records surfaces. None if the database has none.
        surface_service: Option<i32>,
        high_end: i32,
        surface: i32,
    }

    async fn scalar(txn: &DatabaseTransaction, sql: String) -> i32 {
        txn.query_one_raw(Statement::from_string(txn.get_database_backend(), sql))
            .await
            .unwrap()
            .expect("row not found")
            .try_get("", "id")
            .unwrap()
    }

    async fn begin() -> (DatabaseTransaction, Ctx) {
        dotenvy::dotenv().ok();
        let url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
        let txn = Database::connect(url)
            .await
            .expect("connect")
            .begin()
            .await
            .unwrap();
        let by_name = |t: &str, n: &str| format!("SELECT id FROM {t} WHERE name = '{n}'");
        let ctx = Ctx {
            member: scalar(
                &txn,
                "SELECT id FROM master_list_member m WHERE NOT EXISTS \
                (SELECT 1 FROM verification v WHERE v.member_id = m.id) ORDER BY id LIMIT 1"
                    .into(),
            )
            .await,
            dentist_a: scalar(&txn, "SELECT id FROM dentist ORDER BY id LIMIT 1".into()).await,
            dentist_b: scalar(
                &txn,
                "SELECT id FROM dentist ORDER BY id OFFSET 1 LIMIT 1".into(),
            )
            .await,
            clinic: scalar(
                &txn,
                "SELECT id FROM dental_clinic ORDER BY id LIMIT 1".into(),
            )
            .await,
            extraction: scalar(&txn, by_name("dental_service", "Simple Tooth Extraction")).await,
            checkup: scalar(&txn, by_name("dental_service", "Checkup/ Consultation")).await,
            perm_filling_tooth: scalar(
                &txn,
                by_name("dental_service", "Permanent Fillings (per Tooth)"),
            )
            .await,
            perm_filling_surface: scalar(
                &txn,
                by_name("dental_service", "Permanent Fillings (per Surface)"),
            )
            .await,
            surface_service: txn
                .query_one_raw(Statement::from_string(
                    txn.get_database_backend(),
                    format!(
                        "SELECT id FROM dental_service WHERE record_surface AND active \
                         AND type_id <> {HIGH_END_SERVICE_TYPE_ID} ORDER BY id LIMIT 1"
                    ),
                ))
                .await
                .unwrap()
                .map(|row| row.try_get("", "id").unwrap()),
            high_end: scalar(
                &txn,
                format!(
                    "SELECT id FROM dental_service WHERE type_id = {HIGH_END_SERVICE_TYPE_ID} \
                     AND active ORDER BY id LIMIT 1"
                ),
            )
            .await,
            surface: scalar(
                &txn,
                "SELECT id FROM tooth_surface ORDER BY id LIMIT 1".into(),
            )
            .await,
        };
        // Neutralise R2 (endorsement limit) so these tests only exercise the edit logic.
        txn.execute_unprepared("UPDATE dental_service SET is_unlimited = TRUE")
            .await
            .unwrap();
        (txn, ctx)
    }

    // Inserts a verification with the given status. status 99 gets an approval code.
    async fn insert(
        txn: &DatabaseTransaction,
        c: &Ctx,
        dentist: i32,
        service: i32,
        date: &str,
        tooth: Option<&str>,
        status: i32,
    ) -> i32 {
        let code = if status == STATUS_DONE {
            "'TESTCODE'"
        } else {
            "NULL"
        };
        let tooth = tooth.map_or("NULL".to_string(), |t| format!("'{t}'"));
        scalar(
            txn,
            format!(
                "INSERT INTO verification (created_by, dentist_id, member_id, dental_service_id, \
                 date_service_performed, status_id, approval_code, tooth_id, dental_clinic_id) \
                 VALUES ('test', {dentist}, {}, {service}, '{date}', {status}, {code}, {tooth}, {}) \
                 RETURNING id",
                c.member, c.clinic
            ),
        )
        .await
    }

    async fn add_surface(txn: &DatabaseTransaction, verification_id: i32, surface_id: i32) {
        txn.execute_unprepared(&format!(
            "INSERT INTO verification_tooth_surfaces (verification_id, tooth_surface_id) \
             VALUES ({verification_id}, {surface_id})"
        ))
        .await
        .unwrap();
    }

    async fn edit(
        txn: &DatabaseTransaction,
        id: i32,
        service: i32,
        tooth: Option<&str>,
    ) -> EditVerificationResponse {
        apply_verification_edit(
            txn,
            id,
            EditVerificationRequest {
                dental_service_id: service,
                tooth_id: tooth.map(String::from),
            },
            "editor@test",
        )
        .await
        .expect("edit should not produce an http error")
    }

    async fn stored(txn: &DatabaseTransaction, id: i32) -> verification::Model {
        verification::Entity::find_by_id(id)
            .one(txn)
            .await
            .unwrap()
            .unwrap()
    }

    async fn log_count(txn: &DatabaseTransaction, id: i32) -> u64 {
        verification_edit_log::Entity::find()
            .filter(verification_edit_log::Column::VerificationId.eq(id))
            .count(txn)
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn edits_tooth_and_writes_audit_row() {
        let (txn, c) = begin().await;
        let v = insert(
            &txn,
            &c,
            c.dentist_a,
            c.extraction,
            "2026-02-01",
            Some("11"),
            STATUS_DONE,
        )
        .await;

        let res = edit(&txn, v, c.extraction, Some("12")).await;
        assert_eq!(res.reject_code, 0);

        let row = stored(&txn, v).await;
        assert_eq!(row.tooth_id.as_deref(), Some("12"));
        // The approval code and status are untouched.
        assert_eq!(row.approval_code.as_deref(), Some("TESTCODE"));
        assert_eq!(row.status_id, STATUS_DONE);

        let log = verification_edit_log::Entity::find()
            .filter(verification_edit_log::Column::VerificationId.eq(v))
            .one(&txn)
            .await
            .unwrap()
            .expect("audit row");
        assert_eq!(log.edited_by, "editor@test");
        assert_eq!(log.old_tooth_id.as_deref(), Some("11"));
        assert_eq!(log.new_tooth_id.as_deref(), Some("12"));
        assert_eq!(log.old_dental_service_id, c.extraction);
        assert_eq!(log.new_dental_service_id, c.extraction);
    }

    #[tokio::test]
    async fn unchanged_edit_writes_nothing() {
        let (txn, c) = begin().await;
        let v = insert(
            &txn,
            &c,
            c.dentist_a,
            c.extraction,
            "2026-02-01",
            Some("11"),
            STATUS_DONE,
        )
        .await;

        let res = edit(&txn, v, c.extraction, Some("11")).await;
        assert_eq!(res.reject_code, 0);
        assert_eq!(log_count(&txn, v).await, 0);
    }

    #[tokio::test]
    async fn rejects_verification_that_is_not_done() {
        let (txn, c) = begin().await;
        let v = insert(
            &txn,
            &c,
            c.dentist_a,
            c.extraction,
            "2026-02-01",
            Some("11"),
            1,
        )
        .await;

        let res = edit(&txn, v, c.extraction, Some("12")).await;
        assert_eq!(res.reject_code, -1);
        assert_eq!(stored(&txn, v).await.tooth_id.as_deref(), Some("11"));
        assert_eq!(log_count(&txn, v).await, 0);
    }

    #[tokio::test]
    async fn blocks_regular_to_high_end_and_back() {
        let (txn, c) = begin().await;
        let regular = insert(
            &txn,
            &c,
            c.dentist_a,
            c.checkup,
            "2026-02-01",
            None,
            STATUS_DONE,
        )
        .await;
        let res = edit(&txn, regular, c.high_end, None).await;
        assert_eq!(res.reject_code, -1);

        let high_end = insert(
            &txn,
            &c,
            c.dentist_a,
            c.high_end,
            "2026-02-02",
            None,
            STATUS_DONE,
        )
        .await;
        let res = edit(&txn, high_end, c.checkup, None).await;
        assert_eq!(res.reject_code, -1);

        assert_eq!(stored(&txn, regular).await.dental_service_id, c.checkup);
        assert_eq!(stored(&txn, high_end).await.dental_service_id, c.high_end);
    }

    #[tokio::test]
    async fn missing_tooth_is_a_bad_request_when_service_records_tooth() {
        let (txn, c) = begin().await;
        let v = insert(
            &txn,
            &c,
            c.dentist_a,
            c.extraction,
            "2026-02-01",
            Some("11"),
            STATUS_DONE,
        )
        .await;

        let err = apply_verification_edit(
            &txn,
            v,
            EditVerificationRequest {
                dental_service_id: c.extraction,
                tooth_id: Some("  ".into()),
            },
            "editor@test",
        )
        .await
        .unwrap_err();
        assert_eq!(err.0, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn unknown_service_is_a_bad_request() {
        let (txn, c) = begin().await;
        let v = insert(
            &txn,
            &c,
            c.dentist_a,
            c.extraction,
            "2026-02-01",
            Some("11"),
            STATUS_DONE,
        )
        .await;

        let err = apply_verification_edit(
            &txn,
            v,
            EditVerificationRequest {
                dental_service_id: -1,
                tooth_id: Some("11".into()),
            },
            "editor@test",
        )
        .await
        .unwrap_err();
        assert_eq!(err.0, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn unknown_verification_is_not_found() {
        let (txn, c) = begin().await;
        let err = apply_verification_edit(
            &txn,
            -1,
            EditVerificationRequest {
                dental_service_id: c.extraction,
                tooth_id: Some("11".into()),
            },
            "editor@test",
        )
        .await
        .unwrap_err();
        assert_eq!(err.0, StatusCode::NOT_FOUND);
    }

    // R4: another dentist already has the same service on the target tooth that day.
    #[tokio::test]
    async fn r4_blocks_moving_onto_a_tooth_another_dentist_already_has() {
        let (txn, c) = begin().await;
        insert(
            &txn,
            &c,
            c.dentist_b,
            c.extraction,
            "2026-02-01",
            Some("12"),
            STATUS_DONE,
        )
        .await;
        let v = insert(
            &txn,
            &c,
            c.dentist_a,
            c.extraction,
            "2026-02-01",
            Some("11"),
            STATUS_DONE,
        )
        .await;

        let res = edit(&txn, v, c.extraction, Some("12")).await;
        assert_eq!(res.reject_code, 4);
        assert_eq!(stored(&txn, v).await.tooth_id.as_deref(), Some("11"));
        assert_eq!(log_count(&txn, v).await, 0);
    }

    // R6: the target tooth was extracted earlier, so a later service on it is blocked.
    #[tokio::test]
    async fn r6_blocks_moving_onto_an_already_extracted_tooth() {
        let (txn, c) = begin().await;
        insert(
            &txn,
            &c,
            c.dentist_b,
            c.extraction,
            "2026-01-10",
            Some("12"),
            STATUS_DONE,
        )
        .await;
        let v = insert(
            &txn,
            &c,
            c.dentist_a,
            c.perm_filling_tooth,
            "2026-02-01",
            Some("11"),
            STATUS_DONE,
        )
        .await;

        let res = edit(&txn, v, c.perm_filling_tooth, Some("12")).await;
        assert_eq!(res.reject_code, 8);
    }

    // The verification is excluded from its own comparisons, so re-saving the same tooth with a
    // different procedure doesn't conflict with its own current values.
    #[tokio::test]
    async fn a_verification_does_not_conflict_with_itself() {
        let (txn, c) = begin().await;
        let v = insert(
            &txn,
            &c,
            c.dentist_a,
            c.extraction,
            "2026-02-01",
            Some("11"),
            STATUS_DONE,
        )
        .await;

        let res = edit(&txn, v, c.perm_filling_tooth, Some("11")).await;
        assert_eq!(res.reject_code, 0);
        assert_eq!(
            stored(&txn, v).await.dental_service_id,
            c.perm_filling_tooth
        );
    }

    // Changing to a procedure that doesn't record a tooth clears the tooth and the surfaces.
    #[tokio::test]
    async fn changing_to_a_service_without_tooth_clears_tooth_and_surfaces() {
        let (txn, c) = begin().await;
        let v = insert(
            &txn,
            &c,
            c.dentist_a,
            c.perm_filling_surface,
            "2026-02-01",
            Some("11"),
            STATUS_DONE,
        )
        .await;
        add_surface(&txn, v, c.surface).await;

        // The checkup doesn't record a tooth or surfaces, and is regular like the filling,
        // so this isn't a high-end change.
        let res = edit(&txn, v, c.checkup, None).await;
        assert_eq!(res.reject_code, 0);

        let row = stored(&txn, v).await;
        assert_eq!(row.dental_service_id, c.checkup);
        assert_eq!(row.tooth_id, None);
        let surfaces = verification_tooth_surfaces::Entity::find()
            .filter(verification_tooth_surfaces::Column::VerificationId.eq(v))
            .count(&txn)
            .await
            .unwrap();
        assert_eq!(surfaces, 0);
    }

    // A procedure that needs surfaces can't be chosen if the verification has none stored,
    // because the dialog can't supply them.
    #[tokio::test]
    async fn blocks_service_that_needs_surfaces_when_none_are_stored() {
        let (txn, c) = begin().await;
        let Some(surface_service) = c.surface_service else {
            eprintln!("skipped: no active regular service records surfaces in this database");
            return;
        };
        let v = insert(
            &txn,
            &c,
            c.dentist_a,
            c.extraction,
            "2026-02-01",
            Some("11"),
            STATUS_DONE,
        )
        .await;

        let res = edit(&txn, v, surface_service, Some("11")).await;
        assert_eq!(res.reject_code, -1);
        assert_eq!(stored(&txn, v).await.dental_service_id, c.extraction);
    }
}
// endregion: Edit Verification Tests
