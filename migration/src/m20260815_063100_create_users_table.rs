use sea_orm_migration::prelude::*;
use sea_orm_migration::sea_query::{ColumnDef, TableCreateStatement};

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20260815_063100_create_users_table"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        let mut stmt = TableCreateStatement::new();
        stmt.table(Users::Table)
            .if_not_exists()
            .col(ColumnDef::new(Users::Id).integer().not_null().auto_increment().primary_key())
            .col(ColumnDef::new(Users::Username).string_len(50).not_null().unique_key())
            .col(ColumnDef::new(Users::Email).string_len(100).not_null().unique_key())
            .col(ColumnDef::new(Users::PasswordHash).string().not_null())
            .col(ColumnDef::new(Users::CreatedAt).timestamp().not_null())
            .col(ColumnDef::new(Users::UpdatedAt).timestamp().not_null());
        _manager.create_table(stmt).await
    }

    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        todo!();
    }
}

#[derive(Iden)]
pub enum Users{
    Table,
    Id,
    Username,
    Email,
    PasswordHash,
    CreatedAt,
    UpdatedAt
}
