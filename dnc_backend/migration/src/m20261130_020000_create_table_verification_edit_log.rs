use sea_orm_migration::prelude::*;

use crate::m20251221_124454_create_table_dental_services::DentalService;

#[derive(DeriveMigrationName)]
pub struct Migration;

/*
verification_edit_log is an audit trail of edits made to a verification AFTER it was created
(for example, correcting the procedure or tooth number after an approval code was released).

One row is written per successful edit. It stores the old and new values of the editable
fields, who made the edit and when.

verification_id intentionally has no ON DELETE CASCADE: the log must not disappear silently
if a verification is ever removed, so deleting a verification that has log rows is blocked.
*/
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(VerificationEditLog::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(VerificationEditLog::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(VerificationEditLog::VerificationId)
                            .integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(VerificationEditLog::EditedBy)
                            .string()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(VerificationEditLog::EditedOn)
                            .timestamp_with_time_zone()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .col(
                        ColumnDef::new(VerificationEditLog::OldDentalServiceId)
                            .integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(VerificationEditLog::NewDentalServiceId)
                            .integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(VerificationEditLog::OldToothId)
                            .string()
                            .null(),
                    )
                    .col(
                        ColumnDef::new(VerificationEditLog::NewToothId)
                            .string()
                            .null(),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_verification_edit_log_verification_id")
                            .from(
                                VerificationEditLog::Table,
                                VerificationEditLog::VerificationId,
                            )
                            .to(Verification::Table, Verification::Id)
                            .on_delete(ForeignKeyAction::Restrict),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_verification_edit_log_old_dental_service_id")
                            .from(
                                VerificationEditLog::Table,
                                VerificationEditLog::OldDentalServiceId,
                            )
                            .to(DentalService::Table, DentalService::Id)
                            .on_delete(ForeignKeyAction::Restrict),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_verification_edit_log_new_dental_service_id")
                            .from(
                                VerificationEditLog::Table,
                                VerificationEditLog::NewDentalServiceId,
                            )
                            .to(DentalService::Table, DentalService::Id)
                            .on_delete(ForeignKeyAction::Restrict),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_verification_edit_log_verification_id")
                    .table(VerificationEditLog::Table)
                    .col(VerificationEditLog::VerificationId)
                    .to_owned(),
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(
                Table::drop()
                    .table(VerificationEditLog::Table)
                    .if_exists()
                    .to_owned(),
            )
            .await?;
        Ok(())
    }
}

#[derive(DeriveIden)]
pub enum VerificationEditLog {
    Table,
    Id,
    VerificationId,
    EditedBy,
    EditedOn,
    OldDentalServiceId,
    NewDentalServiceId,
    OldToothId,
    NewToothId,
}

#[derive(DeriveIden)]
enum Verification {
    Table,
    Id,
}
