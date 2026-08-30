pub use sea_orm_migration::prelude::*;

mod m20260815_063100_create_users_table;
mod m20260815_063229_create_users_token_table;
mod m20260815_063236_create_users_roles_table;
mod m20260815_063247_create_users_permissions_table;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20260815_063100_create_users_table::Migration),
            Box::new(m20260815_063229_create_users_token_table::Migration),
            Box::new(m20260815_063236_create_users_roles_table::Migration),
            Box::new(m20260815_063247_create_users_permissions_table::Migration),
        ]
    }
}
