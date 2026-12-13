use chrono::{TimeDelta, Utc};
use sea_orm::{
    ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter,
    entity::prelude::Uuid,
    sea_query::{Expr, ExprTrait},
};

use crate::{entity::user, error::ApiError};

const MAX_FAILED_LOGINS: i32 = 5;
const LOCK_MINUTES: i64 = 15;

pub fn is_locked(user: &user::Model) -> bool {
    user.locked_until.is_some_and(|until| until > Utc::now())
}

pub async fn record_failure(db: &DatabaseConnection, user_id: Uuid) -> Result<(), ApiError> {
    let failures = Expr::col(user::Column::FailedLoginCount).add(1);
    let reaches_limit = failures.clone().gte(MAX_FAILED_LOGINS);
    let lock_end = Utc::now() + TimeDelta::minutes(LOCK_MINUTES);

    user::Entity::update_many()
        .col_expr(
            user::Column::FailedLoginCount,
            Expr::case(reaches_limit.clone(), 0)
                .finally(failures)
                .into(),
        )
        .col_expr(
            user::Column::LockedUntil,
            Expr::case(reaches_limit, lock_end)
                .finally(Expr::col(user::Column::LockedUntil))
                .into(),
        )
        .filter(user::Column::Id.eq(user_id))
        .exec(db)
        .await
        .map_err(ApiError::from_db)?;
    Ok(())
}

pub async fn reset(db: &DatabaseConnection, user_id: Uuid) -> Result<(), ApiError> {
    user::Entity::update_many()
        .col_expr(user::Column::FailedLoginCount, Expr::value(0))
        .col_expr(user::Column::LockedUntil, Expr::null())
        .filter(user::Column::Id.eq(user_id))
        .exec(db)
        .await
        .map_err(ApiError::from_db)?;
    Ok(())
}
