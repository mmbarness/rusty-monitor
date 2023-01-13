use sea_orm_migration::prelude::*;
use crate::m20230103_133250_create_users_table::Users;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // let column = ColumnDef::new("column_name", Numeric::new(5, 2));
        manager
            .create_table(
                Table::create()
                    .table(UserPref::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(UserPref::Id)
                            .integer()
                            .unique_key()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(UserPref::UserId)
                            .integer()
                            .not_null()
                    )
                    .col(
                        ColumnDef::new(UserPref::Code)
                            .text()
                            .not_null()
                    )
                    .col(
                        ColumnDef::new(UserPref::Value)
                            .float()
                            .not_null()
                    )
                    .foreign_key(
                        & mut ForeignKey::create()
                            .name("FK_owner")
                            .from(UserPref::Table, UserPref::UserId)
                            .to(Users::Table, Users::Id)
                            .on_delete(ForeignKeyAction::Cascade)
                            .on_update(ForeignKeyAction::Cascade)
                            .to_owned()
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(UserPref::Table).to_owned())
            .await
    }
}

/// Learn more at https://docs.rs/sea-query#iden
#[derive(Iden)]
enum UserPref {
    Table,
    Id,
    UserId,
    Code,
    Value,
}
