use sea_orm_migration::prelude::*;

// The client renamed the dental service "Simple Tooth Extraction" to "Tooth Extraction"
// (there is no "Complex Tooth Extraction"). This brings fresh databases in line with
// production. It only changes the name; databases already renamed are left untouched
// because no row matches the WHERE clause.
#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        db.execute_unprepared(
            r#"
            UPDATE dental_service
            SET name = 'Tooth Extraction'
            WHERE name = 'Simple Tooth Extraction';
            "#,
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        db.execute_unprepared(
            r#"
            UPDATE dental_service
            SET name = 'Simple Tooth Extraction'
            WHERE name = 'Tooth Extraction';
            "#,
        )
        .await?;
        Ok(())
    }
}
