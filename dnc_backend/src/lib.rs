pub mod handlers;
pub use handlers::{Claims, LoginRequest, LoginResponse};
mod db;
mod entities;
pub mod jobs;
#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseConnection,
}
use axum::{
    Router, middleware,
    routing::{get, patch, post, put},
};
use axum::{
    extract::{DefaultBodyLimit, Request},
    middleware::Next,
    response::Response,
};

use handlers::boiler::{healthcheck, hello_world, test_posting_json, whoami};
use handlers::login::login_handler;
use sea_orm::DatabaseConnection;

use axum_tracing_opentelemetry::middleware::{OtelAxumLayer, OtelInResponseLayer};
use handlers::{
    create_role, get_all_dentist_contracts, get_clinic_capabilities, get_dental_services,
    get_dentist_contract, get_role_permissions, get_roles, get_users, patch_clinic_capability,
    patch_role, patch_user, post_clinic_capability, post_user,
};
use http::request::Parts;
use http::{HeaderName, HeaderValue, Method};
use tower_http::cors::{AllowOrigin, CorsLayer};
impl AppState {
    pub async fn new() -> Self {
        let the_db = db::init_db().await.unwrap();
        Self { db: the_db }
    }
}

use crate::handlers::delete_master_lists_for_endorsement_id;
use crate::handlers::get_all_verifications;
use crate::handlers::get_dental_clinic_names_for_dentist;
use crate::handlers::get_dentist_hmo_service_audit_matrix_handler;
use crate::handlers::get_endorsements_for_dentist_id_handler;
use crate::handlers::get_master_list_members_for_endorsement;
use crate::handlers::get_master_list_meta_data_for_endorsement_id;
use crate::handlers::public::contact_us::submit_contact_us_message_handler;
use crate::handlers::public::dentist_applications::submit_dentist_application_handler;
use crate::handlers::public::find_dentist::search_public_dentists_handler;
use crate::handlers::save_member_name_for_company;
use crate::handlers::test_generate_hmo_billing_reports;
use crate::handlers::{
    add_clinic_capability_to_clinic, get_clinic_capabilities_for_clinic,
    remove_clinic_capability_from_clinic,
};
use crate::handlers::{
    add_dentist_clinic, get_exclusive_to_hmos_from_dentist_id, get_not_hmos_from_dentist_id,
};
use crate::handlers::{
    add_except_for_company, get_not_companies_from_dentist_id, remove_except_for_company,
};
use crate::handlers::{
    add_except_for_hmo, add_exclusive_to_hmo, remove_dentist_clinic, remove_exclusive_to_hmo,
};
use crate::handlers::{
    add_exclusive_to_company, get_exclusive_to_companies_from_dentist_id,
    remove_exclusive_to_company,
};
use crate::handlers::{
    cancel_verification, create_master_list_member, create_verification,
    get_service_counts_for_member_id,
};
use crate::handlers::{
    check_approval_code, get_data_objects, get_dental_service_types, patch_dental_service,
    post_dental_service,
};
use crate::handlers::{create_acc_reconciliation, get_acc_recons};
use crate::handlers::{
    create_dental_clinic, get_dental_clinic_by_id, get_dental_clinics, patch_dental_clinic,
};
use crate::handlers::{
    create_dentist, get_all_account_types, get_dentist_clinic_positions, patch_dentist,
};
use crate::handlers::{
    create_endorsement, get_all_endorsements, get_endorsement_by_id, patch_endorsement,
};
use crate::handlers::{
    delete_billing_rule, get_billing_rules_for_endorsement_id, patch_billing_rule,
    post_billing_rule,
};
use crate::handlers::{
    delete_dentist_payment_handler, get_dentist_retainer_payables_handler,
    make_dentist_payment_handler,
};
use crate::handlers::{
    download_dentist_application_document_handler, get_dentist_applications_handler,
};
use crate::handlers::{
    download_generated_report, get_csr_verification_activity_counts,
    get_generated_hmo_billing_reports,
};
use crate::handlers::{download_high_end_file, list_uploaded_high_end_files, upload_high_end_file};
use crate::handlers::{
    download_utilization_report, get_companies_for_hmo_id,
    get_master_lists_with_members_for_endorsement, get_utilization_report,
};
use crate::handlers::{
    edit_verification, get_verification_dental_services, post_high_end_verification_approval,
};
use crate::handlers::{
    get_all_clinics_and_capabilities, get_endorsement_billing_period_types, get_endorsement_types,
};
use crate::handlers::{
    get_all_dentist_clinics, get_clinics_for_dentist_id, get_dentist_from_id,
    get_dentists_for_clinic_id,
};
use crate::handlers::{
    get_all_dentist_histories, get_all_dentist_status, get_all_tax_classifications,
    get_all_tax_types,
};
use crate::handlers::{
    get_all_dentists, get_dentist_names, get_region_by_id, patch_region, post_region,
    set_clinic_capabilities_for_clinic,
};
use crate::handlers::{
    get_all_dentists_for_csr, get_contact_us_messages_handler, get_endorsements_for_csr,
    update_dentist_application_status_handler,
};
use crate::handlers::{
    get_all_endorsement_counts, patch_endorsement_rate, post_endorsement_count,
    put_endorsement_rate,
};
use crate::handlers::{
    get_all_endorsement_rates, get_endorsement_companies, post_endorsement_company,
    post_endorsement_rate,
};
use crate::handlers::{
    get_all_member_names_from_company, get_done_verifications, reconcile_verification,
    unreconcile_verification,
};
use crate::handlers::{
    get_approval_code_for_verification_id, get_high_end_verifications, get_master_list_member,
    patch_master_list_member,
};
use crate::handlers::{
    get_cities, get_cities_by_province, get_provinces, get_regions, patch_dentist_contract_rates,
};
use crate::handlers::{
    get_contract_file_for_dentist_id, remove_except_for_hmo, save_contract_file_for_dentist_id,
};
use crate::handlers::{
    get_csr_verification_activity_unit_counts,
    get_dentist_clinics_reconciled_jobs_count_last_12_months,
};
use crate::handlers::{
    get_dentist_hmo_service_audit_matrix_excel_handler, get_dentist_payment_matrix_handler,
};
use crate::handlers::{get_endorsements_for_hmo_id, set_master_list_member_active};
use crate::handlers::{
    get_hmo_by_id, get_hmos, patch_dentist_contract, patch_hmo, post_dentist_contract, post_hmo,
};
use crate::handlers::{
    get_service_counts_for_endorsement_id, get_used_service_counts_for_member_id,
};
use crate::handlers::{get_tooth_service_types, get_tooth_surfaces};
use crate::handlers::{
    patch_endorsement_count, put_endorsement_count, upload_endorsement_master_list,
};
use axum::routing::delete;
use handlers::JwtConfig;
use handlers::require_jwt;
use jsonwebtoken::{Algorithm, DecodingKey, Validation};
use std::sync::Arc;

fn protected_routes() -> Router<AppState> {
    Router::<AppState>::new()
        .route("/test_post", post(test_posting_json))
        .route("/whoami", get(whoami))
        .route("/dental_services", get(get_dental_services))
        .route("/dental_services/", post(post_dental_service))
        .route("/dental_services/{:id}", patch(patch_dental_service))
        .route("/dental_service_types", get(get_dental_service_types))
        .route("/clinic_capabilities", get(get_clinic_capabilities))
        .route("/clinic_capabilities/", post(post_clinic_capability))
        .route("/clinic_capabilities/{:id}", patch(patch_clinic_capability))
        .route("/users", get(get_users))
        .route("/users/", post(post_user))
        .route("/users/{:id}", patch(patch_user))
        .route("/roles", get(get_roles))
        .route("/roles/", post(create_role))
        .route("/roles/{:id}", patch(patch_role))
        .route("/role_permissions", get(get_role_permissions))
        .route("/data_objects", get(get_data_objects))
        .route("/hmos", get(get_hmos))
        .route("/hmos/{:id}", get(get_hmo_by_id))
        .route("/hmos/{:id}", patch(patch_hmo))
        .route("/hmos/{:id}/endorsements", get(get_endorsements_for_hmo_id))
        .route("/hmos/", post(post_hmo))
        .route("/hmos/{hmo_id}/companies", get(get_companies_for_hmo_id))
        .route("/dentist_contracts", get(get_all_dentist_contracts))
        .route("/dentist_contracts/{:id}", get(get_dentist_contract))
        .route("/dentist_contracts/", post(post_dentist_contract))
        .route("/dentist_contracts/{:id}", patch(patch_dentist_contract))
        .route(
            "/dentist_contracts/{:id}/rates",
            patch(patch_dentist_contract_rates),
        )
        .route("/cities", get(get_cities))
        .route("/provinces", get(get_provinces))
        .route(
            "/provinces/{:province_id}/cities",
            get(get_cities_by_province),
        )
        .route("/regions", get(get_regions))
        .route("/regions/{:id}", get(get_region_by_id))
        .route("/regions/", post(post_region))
        .route("/regions/{:id}", patch(patch_region))
        .route("/dental_clinics/", get(get_dental_clinics))
        .route("/dental_clinics/{id}", get(get_dental_clinic_by_id))
        .route("/dental_clinics/", post(create_dental_clinic))
        .route("/dental_clinics/{id}", patch(patch_dental_clinic))
        .route(
            "/dental_clinics/{:clinic_id}/capabilities",
            get(get_clinic_capabilities_for_clinic),
        )
        .route(
            "/dental_clinics/{:clinic_id}/capabilities/",
            post(add_clinic_capability_to_clinic),
        )
        .route(
            "/dental_clinics/{:clinic_id}/capabilities/{:capability_id}",
            delete(remove_clinic_capability_from_clinic),
        )
        .route(
            "/dental/_clinics/{:clinic_id}/capabilities",
            patch(set_clinic_capabilities_for_clinic),
        )
        .route(
            "/dental_clinics/dentist/{dentist_id}/names",
            get(get_dental_clinic_names_for_dentist),
        )
        .route("/bank_account_types", get(get_all_account_types))
        .route("/dentists/", get(get_all_dentists))
        .route("/dentist-names", get(get_dentist_names))
        .route("/dentists/{:id}", get(get_dentist_from_id))
        .route("/dentists/{:id}", patch(patch_dentist))
        .route(
            "/dentists/{:id}/endorsements",
            get(get_endorsements_for_dentist_id_handler),
        )
        .route(
            "/dentist_clinics/positions",
            get(get_dentist_clinic_positions),
        )
        .route("/dentist_clinics/", get(get_all_dentist_clinics))
        .route(
            "/dentists/{:dentist_id}/clinics",
            get(get_clinics_for_dentist_id),
        )
        .route("/dentists/{:dentist_id}/clinics", post(add_dentist_clinic))
        .route(
            "/dentists/{:dentist_id}/clinics/{:clinic_id}",
            delete(remove_dentist_clinic),
        )
        .route(
            "/dental_clinics/{:clinic_id}/dentists",
            get(get_dentists_for_clinic_id),
        )
        .route("/dentist_histories/", get(get_all_dentist_histories))
        .route("/dentist_statuses/", get(get_all_dentist_status))
        .route("/tax_classifications/", get(get_all_tax_classifications))
        .route("/tax_types/", get(get_all_tax_types))
        .route(
            "/dentists/{:dentist_id}/hmos/exclusive",
            get(get_exclusive_to_hmos_from_dentist_id),
        )
        .route(
            "/dentists/{dentist_id}/companies/exclusive",
            get(get_exclusive_to_companies_from_dentist_id),
        )
        .route(
            "/dentists/{:dentist_id}/hmos/exclusive/{:hmo_id}",
            post(add_exclusive_to_hmo),
        )
        .route(
            "/dentists/{dentist_id}/companies/exclusive/{company_id}",
            post(add_exclusive_to_company),
        )
        .route(
            "/dentists/{:dentist_id}/hmos/exclusive/{:hmo_id}",
            delete(remove_exclusive_to_hmo),
        )
        .route(
            "/dentists/{dentist_id}/companies/exclusive/{company_id}",
            delete(remove_exclusive_to_company),
        )
        .route(
            "/dentists/{:dentist_id}/hmos/except",
            get(get_not_hmos_from_dentist_id),
        )
        .route(
            "/dentists/{:dentist_id}/hmos/except/{:hmo_id}",
            post(add_except_for_hmo),
        )
        .route(
            "/dentists/{:dentist_id}/hmos/except/{:hmo_id}",
            delete(remove_except_for_hmo),
        )
        .route(
            "/dentists/{dentist_id}/companies/except",
            get(get_not_companies_from_dentist_id),
        )
        .route(
            "/dentists/{dentist_id}/companies/except/{company_id}",
            post(add_except_for_company),
        )
        .route(
            "/dentists/{dentist_id}/companies/except/{company_id}",
            delete(remove_except_for_company),
        )
        .route(
            "/dentists/{:dentist_id}/contract-file",
            post(save_contract_file_for_dentist_id).layer(DefaultBodyLimit::max(100 * 1024 * 1024)),
        )
        .route(
            "/dentists/{:dentist_id}/contract-file/{:file_name}",
            get(get_contract_file_for_dentist_id),
        )
        .route("/dentists/", post(create_dentist))
        .route("/extended_clinics", get(get_all_clinics_and_capabilities))
        .route("/endorsement_types", get(get_endorsement_types))
        .route(
            "/endorsement_billing_period_types",
            get(get_endorsement_billing_period_types),
        )
        .route(
            "/endorsements",
            get(get_all_endorsements).post(create_endorsement),
        )
        .route(
            "/endorsements/{id}",
            get(get_endorsement_by_id).patch(patch_endorsement),
        )
        .route(
            "/endorsements/companies",
            get(get_endorsement_companies).post(post_endorsement_company),
        )
        .route(
            "/endorsements/{endorsement_id}/rates",
            get(get_all_endorsement_rates).post(post_endorsement_rate),
        )
        .route(
            "/endorsements/{endorsement_id}/rates/{rate_id}",
            put(put_endorsement_rate).patch(patch_endorsement_rate),
        )
        .route(
            "/endorsements/{endorsement_id}/counts",
            get(get_all_endorsement_counts).post(post_endorsement_count),
        )
        .route(
            "/endorsements/{endorsement_id}/counts/{count_id}",
            put(put_endorsement_count).patch(patch_endorsement_count),
        )
        .route(
            "/endorsements/{endorsement_id}/master_list",
            post(upload_endorsement_master_list),
        )
        .route(
            "/endorsements/{endorsement_id}/master_list_metadata",
            get(get_master_list_meta_data_for_endorsement_id),
        )
        .route(
            "/endorsements/{endorsement_id}/master_list",
            delete(delete_master_lists_for_endorsement_id),
        )
        .route(
            "/endorsements/{endorsement_id}/master_list_members",
            get(get_master_list_members_for_endorsement),
        )
        .route(
            "/endorsements/{endorsement_id}/master_lists_with_members",
            get(get_master_lists_with_members_for_endorsement),
        )
        .route(
            "/endorsements/master_list_members/{master_list_member_id}/active",
            patch(set_master_list_member_active),
        )
        .route(
            "/endorsements/{endorsement_id}/billing_rules",
            get(get_billing_rules_for_endorsement_id).post(post_billing_rule),
        )
        .route(
            "/endorsements/{endorsement_id}/billing_rules/id",
            patch(patch_billing_rule).delete(delete_billing_rule),
        )
        .route(
            "/endorsements/{endorsement_id}/service_counts",
            get(get_service_counts_for_endorsement_id),
        )
        .route(
            "/master_list_members/{master_list_member_id}/used_service_counts",
            get(get_used_service_counts_for_member_id),
        )
        .route(
            "/master_list_members/{master_list_member_id}/service_counts",
            get(get_service_counts_for_member_id),
        )
        .route("/master_list_members", post(create_master_list_member))
        .route("/master_list_members/{id}", get(get_master_list_member))
        .route("/master_list_members/{id}", patch(patch_master_list_member))
        .route("/verifications", get(get_all_verifications))
        .route("/verifications", post(create_verification))
        .route(
            "/verifications/{verification_id}/cancel",
            post(cancel_verification),
        )
        .route(
            "/verifications/{verification_id}/approval_code",
            post(get_approval_code_for_verification_id),
        )
        .route("/verifications/{verification_id}", patch(edit_verification))
        .route(
            "/verification_dental_services",
            get(get_verification_dental_services),
        )
        .route("/tooth_service_types", get(get_tooth_service_types))
        .route("/tooth_surfaces", get(get_tooth_surfaces))
        .route(
            "/verifications/{verification_id}/high_end_files",
            post(upload_high_end_file).get(list_uploaded_high_end_files),
        )
        .route(
            "/high_end_files/{high_end_file_id}/download",
            get(download_high_end_file),
        )
        .route("/high_end_verifications", get(get_high_end_verifications))
        .route(
            "/high_end_verifications/{verification_id}/approval",
            post(post_high_end_verification_approval),
        )
        .route("/acc_recon/verifications", get(get_done_verifications))
        .route("/acc_recon/{id}/reconcile", post(reconcile_verification))
        .route(
            "/acc_recon/{id}/unreconcile",
            post(unreconcile_verification),
        )
        .route(
            "/endorsements/companies/{company_id}/members",
            get(get_all_member_names_from_company).post(save_member_name_for_company),
        )
        .route(
            "/acc_recon",
            post(create_acc_reconciliation).get(get_acc_recons),
        )
        .route("/approval_codes/check/{code}", get(check_approval_code))
        .route(
            "/utilization_reports/company/{company_id}",
            get(get_utilization_report),
        )
        .route(
            "/utilization_reports/company/{company_id}/download",
            get(download_utilization_report),
        )
        /*
        HMO Billing Reports
         */
        .route("/hmo_billing/", get(get_generated_hmo_billing_reports))
        .route(
            "/hmo_billing/download/{file_name}",
            get(download_generated_report),
        )
        .route(
            "/generate_hmo_billings",
            get(test_generate_hmo_billing_reports),
        )
        /*
        Dashboard
        */
        .route(
            "/dashboard/csr_verification_activity",
            get(get_csr_verification_activity_counts),
        )
        .route(
            "/dashboard/csr_verification_activity_unit_counts",
            get(get_csr_verification_activity_unit_counts),
        )
        /*
        Dentist Retainer
        */
        .route(
            "/dentist_clinics/reconciled_jobs",
            get(get_dentist_clinics_reconciled_jobs_count_last_12_months),
        )
        /*
        Dentist Claims
         */
        .route(
            "/dentists/claims_matrix",
            get(get_dentist_hmo_service_audit_matrix_handler),
        )
        .route(
            "/dentists/claims_matrix/download",
            get(get_dentist_hmo_service_audit_matrix_excel_handler),
        )
        /*
        Dentist Payments
         */
        .route(
            "/dentists/payments/matrix",
            get(get_dentist_payment_matrix_handler),
        )
        .route(
            "/dentists/payments/make_payment",
            get(make_dentist_payment_handler),
        )
        .route(
            "/dentists/payments/{payment_id}",
            get(delete_dentist_payment_handler),
        )
        .route(
            "/dentists/retainer_payables",
            get(get_dentist_retainer_payables_handler),
        )
        /*
        Website Internal Handlers
         */
        .route(
            "/website/dentist_applications",
            get(get_dentist_applications_handler),
        )
        .route(
            "/website/dentist_applications/{application_id}/status",
            patch(update_dentist_application_status_handler),
        )
        .route(
            "/website/dentist_applications/{application_id}/documents/{document_type}",
            get(download_dentist_application_document_handler),
        )
        .route(
            "/website/contact_us_messages",
            get(get_contact_us_messages_handler),
        )
        /*
        Additional CSR handlers
         */
        .route("/csr/dentists", get(get_all_dentists_for_csr))
        .route("/csr/endorsements", get(get_endorsements_for_csr))
}

async fn log_origin(req: Request, next: Next) -> Response {
    if let Some(o) = req.headers().get(http::header::ORIGIN) {
        tracing::info!("Origin: {:?}", o);
    } else {
        tracing::info!("Origin: <none>");
    }
    next.run(req).await
}

pub fn build_app(my_state: AppState) -> Router {
    // 1. Define CORS policy
    let allowed_hosts: Vec<String> = std::env::var("ALLOW_HOSTS")
        .unwrap_or_default()
        .split(",")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    tracing::info!("Allowed hosts: {:?}", allowed_hosts);

    let cors = CorsLayer::new()
        // allow Angular dev origin
        .allow_origin(AllowOrigin::predicate(
            move |origin: &HeaderValue, _parts: &Parts| {
                allowed_hosts
                    .iter()
                    .any(|allowed| origin.as_bytes() == allowed.as_bytes())
            },
        ))
        // allow methods
        .allow_methods(vec![
            Method::GET,
            Method::POST,
            Method::PATCH,
            Method::PUT,
            Method::DELETE,
            Method::OPTIONS,
        ])
        // allow the headers the frontend sends
        .allow_headers(vec![
            http::header::AUTHORIZATION,
            http::header::CONTENT_TYPE,
            HeaderName::from_static("traceparent"),
            HeaderName::from_static("tracestate"),
            HeaderName::from_static("baggage"),
        ]);

    let mut validation = Validation::new(Algorithm::HS512);
    validation.validate_exp = true;

    let jwt_cfg = Arc::new(JwtConfig {
        decoding_key: DecodingKey::from_secret(std::env::var("JWT_SECRET").unwrap().as_bytes()),
        validation,
    });
    let protected: Router<AppState> =
        protected_routes().layer(middleware::from_fn_with_state(jwt_cfg.clone(), require_jwt));

    Router::new()
        .nest("/api", protected)
        .route("/hello", get(hello_world))
        .route("/healthcheck", get(healthcheck))
        .route("/login", post(login_handler))
        .route(
            "/public/dentist_applications",
            post(submit_dentist_application_handler),
        )
        .route(
            "/public/dentists/search",
            get(search_public_dentists_handler),
        )
        .route(
            "/public/contact_messages",
            post(submit_contact_us_message_handler),
        )
        .with_state(my_state)
        .layer(OtelInResponseLayer::default())
        .layer(OtelAxumLayer::default())
        .layer(middleware::from_fn(log_origin))
        .layer(cors)
}
