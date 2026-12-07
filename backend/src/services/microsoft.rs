use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter,
    sea_query::Expr,
};

use crate::{
    entity::{oauth_identity, user},
    error::ApiError,
};

const PROVIDER: &str = "microsoft";

pub async fn find_or_link_user(
    db: &DatabaseConnection,
    issuer: &str,
    subject: &str,
    email: Option<&str>,
) -> Result<Option<user::Model>, ApiError> {
    let linked = oauth_identity::Entity::find()
        .filter(oauth_identity::Column::Provider.eq(PROVIDER))
        .filter(oauth_identity::Column::Issuer.eq(issuer))
        .filter(oauth_identity::Column::Subject.eq(subject))
        .one(db)
        .await
        .map_err(ApiError::from_db)?;
    if let Some(identity) = linked {
        let found = user::Entity::find_by_id(identity.user_id)
            .one(db)
            .await
            .map_err(ApiError::from_db)?;
        return Ok(found.filter(|found| found.is_active));
    }

    let Some(email) = email else {
        return Ok(None);
    };
    let found = user::Entity::find()
        .filter(Expr::cust_with_values("lower(email) = lower($1)", [email]))
        .one(db)
        .await
        .map_err(ApiError::from_db)?;
    let Some(found) = found.filter(|found| found.is_active) else {
        return Ok(None);
    };

    oauth_identity::ActiveModel {
        user_id: Set(found.id),
        provider: Set(PROVIDER.to_string()),
        issuer: Set(issuer.to_string()),
        subject: Set(subject.to_string()),
        ..Default::default()
    }
    .insert(db)
    .await
    .map_err(ApiError::from_db)?;
    Ok(Some(found))
}
