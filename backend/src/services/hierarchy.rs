use sea_orm::entity::prelude::Uuid;
use sea_orm::{DatabaseConnection, DbBackend, FromQueryResult, Statement};

use crate::error::ApiError;

const CAN_MANAGE_SQL: &str = "
SELECT CASE WHEN $1 = $2 THEN NOT EXISTS (
    SELECT 1 FROM v_manager_scope
    WHERE target_user_id = $2 AND manager_id <> $2
      AND NOT (depth = 0 AND target_role = 'manager')
) ELSE EXISTS (
    SELECT 1 FROM v_manager_scope
    WHERE manager_id = $1 AND target_user_id = $2
      AND NOT (depth = 0 AND target_role = 'manager')
) END AS allowed";

#[derive(FromQueryResult)]
struct Allowed {
    allowed: bool,
}

pub async fn can_manage(
    db: &DatabaseConnection,
    actor_id: Uuid,
    target_id: Uuid,
) -> Result<bool, ApiError> {
    let statement = Statement::from_sql_and_values(
        DbBackend::Postgres,
        CAN_MANAGE_SQL,
        [actor_id.into(), target_id.into()],
    );
    let row = Allowed::find_by_statement(statement)
        .one(db)
        .await
        .map_err(ApiError::from_db)?;
    Ok(row.is_some_and(|row| row.allowed))
}
