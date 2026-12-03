pub use sea_orm_migration::prelude::*;

mod m20251205_063628_create_table_dataobject;
mod m20251205_075427_create_table_permission;
mod m20251205_075435_create_table_role;
mod m20251205_075445_create_table_role_permission;
mod m20251205_075454_create_table_user;
mod m20251221_124454_create_table_dental_services;
mod m20251221_124505_create_table_clinic_capabilities;
mod m20260108_051749_create_table_hmo;
mod m20260119_112338_create_table_dentist_contract;
mod m20260119_112532_create_table_dentist_contract_service_rates;
mod m20260119_131647_add_dentist_contract_permission_and_role_permissions;
mod m20260126_063012_create_tables_dental_clinic;
mod m20260126_151643_add_dental_clinic_permission_and_role_permissions;
mod m20260126_161604_create_table_dentists;
mod m20260129_023740_insert_dentist_and_dental_clinics_from_xlsx;
mod m20260205_013824_create_dentist_hmo_relations;
mod m20260220_082933_create_endorsement_tables;
mod m20260220_122937_add_endorsement_permission_and_role_permissions;
mod m20260307_083354_add_endorsement_rates_masterlists;
mod m20260309_060904_add_endorsement_rates_mls_permissions_and_role_permissions;
mod m20260319_052702_add_verification_tables;
mod m20260320_142702_add_verification_permissions_and_role_permissions;
mod m20260321_115732_add_dentist_company_relations;
mod m20260323_150430_endorsement_billing_rule_table;
mod m20260326_172948_alter_table_verifications_fk_status_id;
mod m20260331_062346_update_dental_services_that_need_tooth_for_verification;
mod m20260331_160341_alter_table_verification_add_tooth_id_column;
mod m20260408_060317_alter_table_verification_add_tooth_service_type_and_tooth_surface;
mod m20260412_120637_alter_table_high_end_files_add_description;
mod m20260412_132526_alter_table_high_end_files_add_orignal_filename;
mod m20260412_150517_alter_insert_verification_status_waiting_for_dentist_approval;
mod m20260413_070829_insert_high_end_verification_dataobject;
mod m20260413_151404_alter_table_high_end_verification_info_add_col_dentist_notes;
mod m20260413_190143_alter_table_high_end_verification_info_create_unique_index_on_verification_id;
mod m20260414_084326_add_verification_status_dentist_ok_waiting_for_approval_code;
mod m20260415_085040_alter_table_dental_service_add_record_surface;
mod m20260420_153627_edit_tooth_service_type_labels;
mod m20260420_153657_add_dental_service_root_canal_retreatment;
mod m20260421_041419_add_verification_limit_to_dental_service;
mod m20260421_055136_create_table_accomplishment_reconciliation;
mod m20260421_090717_add_acc_reconciliation_permission_and_role_permissions;
mod m20260423_055557_alter_acc_reconciliation_for_member_info;
mod m20260423_121709_alter_acc_reconciliation_add_company_id;
mod m20260428_075409_create_csr_role_add_rights;
mod m20260428_081748_create_accounting_role_add_rights;
mod m20260428_142434_create_dashboard_object_and_permissions;
mod m20260507_045752_create_app_config_table;
mod m20260507_061037_create_app_config_billing_key_values;
mod m20260507_063127_create_reports_and_reports_type_tables;
mod m20260507_075843_create_hmo_billing_data_table;
mod m20260508_105459_create_dentist_payments_table;
mod m20260515_031729_alter_verification_add_clinic_id;
mod m20260522_062747_alter_user_and_verification_tables;
mod m20260525_125047_create_view_verification_with_details;
mod m20260525_125143_create_unified_view_of_verification_and_acc_reconciliation;
mod m20260604_033257_create_view_dentists_jobs_count_per_month;
mod m20260608_083301_create_table_verification_tooth_surfaces;
mod m20260609_094757_alter_table_acc_reconciliation;
mod m20260622_055235_update_dentist_payments_unique_index;
mod m20260624_064339_create_dentist_applications_table;
mod m20260624_125338_create_contact_us_messages_table;
mod m20260701_035605_alter_table_dentist_applications_table;
mod m20260713_161522_alter_contact_us_messages;
mod m20261129_054054_create_treatment_code_release_rules_exceptions;
mod m20261130_020000_create_table_verification_edit_log;
mod m20261203_000000_rename_simple_tooth_extraction_to_tooth_extraction;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20251205_063628_create_table_dataobject::Migration),
            Box::new(m20251205_075427_create_table_permission::Migration),
            Box::new(m20251205_075435_create_table_role::Migration),
            Box::new(m20251205_075445_create_table_role_permission::Migration),
            Box::new(m20251205_075454_create_table_user::Migration),
            Box::new(m20251221_124454_create_table_dental_services::Migration),
            Box::new(m20251221_124505_create_table_clinic_capabilities::Migration),
            Box::new(m20260108_051749_create_table_hmo::Migration),
            Box::new(m20260119_112338_create_table_dentist_contract::Migration),
            Box::new(m20260119_112532_create_table_dentist_contract_service_rates::Migration),
            Box::new(m20260119_131647_add_dentist_contract_permission_and_role_permissions::Migration),
            Box::new(m20260126_063012_create_tables_dental_clinic::Migration),
            Box::new(m20260126_151643_add_dental_clinic_permission_and_role_permissions::Migration),
            Box::new(m20260126_161604_create_table_dentists::Migration),
            Box::new(m20260129_023740_insert_dentist_and_dental_clinics_from_xlsx::Migration),
            Box::new(m20260205_013824_create_dentist_hmo_relations::Migration),
            Box::new(m20260220_082933_create_endorsement_tables::Migration),
            Box::new(m20260220_122937_add_endorsement_permission_and_role_permissions::Migration),
            Box::new(m20260307_083354_add_endorsement_rates_masterlists::Migration),
            Box::new(m20260309_060904_add_endorsement_rates_mls_permissions_and_role_permissions::Migration),
            Box::new(m20260319_052702_add_verification_tables::Migration),
            Box::new(m20260320_142702_add_verification_permissions_and_role_permissions::Migration),
            Box::new(m20260321_115732_add_dentist_company_relations::Migration),
            Box::new(m20260323_150430_endorsement_billing_rule_table::Migration),
            Box::new(m20260326_172948_alter_table_verifications_fk_status_id::Migration),
            Box::new(m20260331_062346_update_dental_services_that_need_tooth_for_verification::Migration),
            Box::new(m20260331_160341_alter_table_verification_add_tooth_id_column::Migration),
            Box::new(m20260408_060317_alter_table_verification_add_tooth_service_type_and_tooth_surface::Migration),
            Box::new(m20260412_120637_alter_table_high_end_files_add_description::Migration),
            Box::new(m20260412_132526_alter_table_high_end_files_add_orignal_filename::Migration),
            Box::new(m20260412_150517_alter_insert_verification_status_waiting_for_dentist_approval::Migration),
            Box::new(m20260413_070829_insert_high_end_verification_dataobject::Migration),
            Box::new(m20260413_151404_alter_table_high_end_verification_info_add_col_dentist_notes::Migration),
            Box::new(m20260413_190143_alter_table_high_end_verification_info_create_unique_index_on_verification_id::Migration),
            Box::new(m20260414_084326_add_verification_status_dentist_ok_waiting_for_approval_code::Migration),
            Box::new(m20260415_085040_alter_table_dental_service_add_record_surface::Migration),
            Box::new(m20260420_153627_edit_tooth_service_type_labels::Migration),
            Box::new(m20260420_153657_add_dental_service_root_canal_retreatment::Migration),
            Box::new(m20260421_041419_add_verification_limit_to_dental_service::Migration),
            Box::new(m20260421_055136_create_table_accomplishment_reconciliation::Migration),
            Box::new(m20260421_090717_add_acc_reconciliation_permission_and_role_permissions::Migration),
            Box::new(m20260423_055557_alter_acc_reconciliation_for_member_info::Migration),
            Box::new(m20260423_121709_alter_acc_reconciliation_add_company_id::Migration),
            Box::new(m20260428_075409_create_csr_role_add_rights::Migration),
            Box::new(m20260428_081748_create_accounting_role_add_rights::Migration),
            Box::new(m20260428_142434_create_dashboard_object_and_permissions::Migration),
            Box::new(m20260507_045752_create_app_config_table::Migration),
            Box::new(m20260507_061037_create_app_config_billing_key_values::Migration),
            Box::new(m20260507_063127_create_reports_and_reports_type_tables::Migration),
            Box::new(m20260507_075843_create_hmo_billing_data_table::Migration),
            Box::new(m20260508_105459_create_dentist_payments_table::Migration),
            Box::new(m20260515_031729_alter_verification_add_clinic_id::Migration),
            Box::new(m20260522_062747_alter_user_and_verification_tables::Migration),
            Box::new(m20260525_125047_create_view_verification_with_details::Migration),
            Box::new(m20260525_125143_create_unified_view_of_verification_and_acc_reconciliation::Migration),
            Box::new(m20260604_033257_create_view_dentists_jobs_count_per_month::Migration),
            Box::new(m20260608_083301_create_table_verification_tooth_surfaces::Migration),
            Box::new(m20260609_094757_alter_table_acc_reconciliation::Migration),
            Box::new(m20260622_055235_update_dentist_payments_unique_index::Migration),
            Box::new(m20260624_064339_create_dentist_applications_table::Migration),
            Box::new(m20260624_125338_create_contact_us_messages_table::Migration),
            Box::new(m20260701_035605_alter_table_dentist_applications_table::Migration),
            Box::new(m20260713_161522_alter_contact_us_messages::Migration),
            Box::new(m20261129_054054_create_treatment_code_release_rules_exceptions::Migration),
            Box::new(m20261130_020000_create_table_verification_edit_log::Migration),
            Box::new(m20261203_000000_rename_simple_tooth_extraction_to_tooth_extraction::Migration),
        ]
    }
}
