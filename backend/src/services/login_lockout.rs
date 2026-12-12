use chrono::Utc;
use sea_orm::{
    DatabaseConnection, DbBackend, FromQueryResult, Statement,
    entity::prelude::{DateTimeWithTimeZone, Uuid},
};

use crate::{entity::user, error::ApiError};

const RECORD_FAILURE_SQL: &str = "
UPDATE users SET
    failed_login_count = CASE WHEN failed_login_count + 1 >= 5 THEN 0 ELSE failed_login_count + 1 END,
    locked_until = CASE WHEN failed_login_count + 1 >= 5 THEN now() + interval '15 minutes' ELSE locked_until END
WHERE id = $1
RETURNING locked_until";

const RESET_SQL: &str = "
UPDATE users SET failed_login_count = 0, locked_until = NULL
WHERE id = $1
RETURNING locked_until";

#[derive(FromQueryResult)]
struct LockState {
    locked_until: Option<DateTimeWithTimeZone>,
}

pub fn is_locked(user: &user::Model) -> bool {
    user.locked_until.is_some_and(|until| until > Utc::now())
}

pub async fn record_failure(
    db: &DatabaseConnection,
    user_id: Uuid,
) -> Result<Option<DateTimeWithTimeZone>, ApiError> {
    update(db, RECORD_FAILURE_SQL, user_id).await
}

pub async fn reset(
    db: &DatabaseConnection,
    user_id: Uuid,
) -> Result<Option<DateTimeWithTimeZone>, ApiError> {
    update(db, RESET_SQL, user_id).await
}

async fn update(
    db: &DatabaseConnection,
    sql: &str,
    user_id: Uuid,
) -> Result<Option<DateTimeWithTimeZone>, ApiError> {
    let statement = Statement::from_sql_and_values(DbBackend::Postgres, sql, [user_id.into()]);
    let row = LockState::find_by_statement(statement)
        .one(db)
        .await
        .map_err(ApiError::from_db)?;
    Ok(row.and_then(|row| row.locked_until))
}
