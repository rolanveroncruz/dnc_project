use sea_orm_migration::prelude::*;

use crate::m20251221_124454_create_table_dental_services::DentalService;
use crate::m20260408_060317_alter_table_verification_add_tooth_service_type_and_tooth_surface::ToothServiceType;

#[derive(DeriveMigrationName)]
pub struct Migration;

/*
treatment_code_release_rules_exceptions lists the combinations of
(dental_service, tooth_service_type) that are exempt from a given approval code release rule.

Rules referenced by rule_code:
  R4 - Same service/tooth/surface/date was already released by another dentist.
  R5 - Same service/tooth/surface/date/service type was already released by the same dentist.
  R6 - The tooth was already extracted (a released extraction exists with an earlier service date).

tooth_service_type_id is nullable: NULL means the exception applies regardless of
the option chosen in the "Comments" dropdown of the Approval Code Request.
*/
const ALLOWED_RULE_CODES: [&str; 3] = ["R4", "R5", "R6"];

const UNIQUE_INDEX_NAME: &str = "uq_tcr_rules_exceptions_service_type_rule";

// Seed data: (candidate dental_service names, tooth_service_type name or None for "any", rule codes).
// Names are resolved to ids at migration time, so a missing name fails the migration
// instead of silently skipping the row. Some databases use different names for the same
// service, so several candidates can be listed; the first one that exists is used.
const SEED_EXCEPTIONS: [(&[&str], Option<&str>, &[&str]); 5] = [
    (
        &["Simple Tooth Extraction", "Tooth Extraction"],
        Some("Root Fragment"),
        &["R4", "R5", "R6"],
    ),
    (
        &["Permanent Fillings (per Tooth)"],
        Some("Backjob"),
        &["R4", "R5"],
    ),
    (
        &["Permanent Fillings (per Surface)"],
        Some("Backjob"),
        &["R4", "R5"],
    ),
    (&["Temporary Fillings"], None, &["R4", "R5"]),
    (
        &["Recementation of Jacket Crown", "Recementation of Crown"],
        None,
        &["R4", "R5"],
    ),
];

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        Self::create_table(manager).await?;
        Self::create_indexes(manager).await?;
        Self::seed_exceptions(manager).await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(
                Table::drop()
                    .table(TreatmentCodeReleaseRulesExceptions::Table)
                    .if_exists()
                    .to_owned(),
            )
            .await?;
        Ok(())
    }
}

impl Migration {
    async fn seed_exceptions(manager: &SchemaManager<'_>) -> Result<(), DbErr> {
        let db = manager.get_connection();

        for (service_names, service_type_name, rule_codes) in SEED_EXCEPTIONS {
            let service_id = Self::find_id_by_any_name(db, "dental_service", service_names).await?;
            let service_type_id = match service_type_name {
                Some(name) => Some(Self::find_id_by_name(db, "tooth_service_type", name).await?),
                None => None,
            };

            for rule_code in rule_codes {
                let insert = Query::insert()
                    .into_table(TreatmentCodeReleaseRulesExceptions::Table)
                    .columns([
                        TreatmentCodeReleaseRulesExceptions::DentalServiceId,
                        TreatmentCodeReleaseRulesExceptions::ToothServiceTypeId,
                        TreatmentCodeReleaseRulesExceptions::RuleCode,
                    ])
                    .values_panic([
                        service_id.into(),
                        service_type_id.into(),
                        (*rule_code).into(),
                    ])
                    .to_owned();
                manager.exec_stmt(insert).await?;
            }
        }
        Ok(())
    }

    async fn find_id_by_any_name(
        db: &SchemaManagerConnection<'_>,
        table: &str,
        names: &[&str],
    ) -> Result<i32, DbErr> {
        for name in names {
            if let Ok(id) = Self::find_id_by_name(db, table, name).await {
                return Ok(id);
            }
        }
        Err(DbErr::Custom(format!(
            "{table} row not found for any of {names:?}"
        )))
    }

    async fn find_id_by_name(
        db: &SchemaManagerConnection<'_>,
        table: &str,
        name: &str,
    ) -> Result<i32, DbErr> {
        let select = Query::select()
            .column(Alias::new("id"))
            .from(Alias::new(table))
            .and_where(Expr::col(Alias::new("name")).eq(name))
            .to_owned();

        let row = db
            .query_one(&select)
            .await?
            .ok_or_else(|| DbErr::Custom(format!("{table} row with name '{name}' not found")))?;
        row.try_get("", "id")
    }

    async fn create_table(manager: &SchemaManager<'_>) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(TreatmentCodeReleaseRulesExceptions::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(TreatmentCodeReleaseRulesExceptions::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(TreatmentCodeReleaseRulesExceptions::DentalServiceId)
                            .integer()
                            .not_null(),
                    )
                    .col(
                        // NULL = exception applies for any tooth service type.
                        ColumnDef::new(TreatmentCodeReleaseRulesExceptions::ToothServiceTypeId)
                            .integer()
                            .null(),
                    )
                    .col(
                        ColumnDef::new(TreatmentCodeReleaseRulesExceptions::RuleCode)
                            .string()
                            .not_null(),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_tcr_rules_exceptions_dental_service_id")
                            .from(
                                TreatmentCodeReleaseRulesExceptions::Table,
                                TreatmentCodeReleaseRulesExceptions::DentalServiceId,
                            )
                            .to(DentalService::Table, DentalService::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_tcr_rules_exceptions_tooth_service_type_id")
                            .from(
                                TreatmentCodeReleaseRulesExceptions::Table,
                                TreatmentCodeReleaseRulesExceptions::ToothServiceTypeId,
                            )
                            .to(ToothServiceType::Table, ToothServiceType::Id)
                            .on_delete(ForeignKeyAction::Restrict),
                    )
                    .check(
                        Expr::col(TreatmentCodeReleaseRulesExceptions::RuleCode)
                            .is_in(ALLOWED_RULE_CODES),
                    )
                    .to_owned(),
            )
            .await?;
        Ok(())
    }

    async fn create_indexes(manager: &SchemaManager<'_>) -> Result<(), DbErr> {
        // Lookup index used by the release checks:
        // "is there an exception for this service, this rule, (and this service type)?"
        manager
            .create_index(
                Index::create()
                    .name("idx_tcr_rules_exceptions_service_rule")
                    .table(TreatmentCodeReleaseRulesExceptions::Table)
                    .col(TreatmentCodeReleaseRulesExceptions::DentalServiceId)
                    .col(TreatmentCodeReleaseRulesExceptions::RuleCode)
                    .to_owned(),
            )
            .await?;

        // Index on the FK column that isn't covered by the indexes above.
        manager
            .create_index(
                Index::create()
                    .name("idx_tcr_rules_exceptions_tooth_service_type_id")
                    .table(TreatmentCodeReleaseRulesExceptions::Table)
                    .col(TreatmentCodeReleaseRulesExceptions::ToothServiceTypeId)
                    .to_owned(),
            )
            .await?;

        // Prevent duplicate exceptions. A plain UNIQUE index treats NULLs as distinct,
        // so duplicate "any service type" rows would slip through. COALESCE maps NULL
        // to 0 (no tooth_service_type row has id 0) so NULLs compare as equal.
        manager
            .get_connection()
            .execute_unprepared(&format!(
                r#"
                CREATE UNIQUE INDEX {UNIQUE_INDEX_NAME}
                ON treatment_code_release_rules_exceptions
                (dental_service_id, COALESCE(tooth_service_type_id, 0), rule_code)
                "#
            ))
            .await?;

        Ok(())
    }
}

#[derive(DeriveIden)]
pub enum TreatmentCodeReleaseRulesExceptions {
    Table,
    Id,
    DentalServiceId,
    ToothServiceTypeId,
    RuleCode,
}
