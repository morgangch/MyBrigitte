use std::collections::HashMap;

use chrono::Utc;

use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, DatabaseConnection, EntityTrait, IntoActiveModel,
    QueryFilter, TransactionTrait, prelude::Uuid, sea_query::Expr,
};

use crate::{
    auth::{
        jwt::create_token,
        password::{hash_password, verify_dummy_password, verify_password},
    },
    entity::user,
    error::ApiError,
    services::{auth_session, login_lockout},
};

pub struct LoginTokens {
    pub access_token: String,
    pub refresh_token: String,
}

pub async fn login(
    db: &DatabaseConnection,
    email: &str,
    password: &str,
    jwt_secret: &str,
) -> Result<LoginTokens, ApiError> {
    let user = user::Entity::find()
        .filter(Expr::cust_with_values("lower(email) = lower($1)", [email]))
        .one(db)
        .await
        .map_err(ApiError::from_db)?;

    let Some(user) = user else {
        verify_dummy_password(password);
        return Err(ApiError::InvalidCredentials);
    };

    let Some(hash) = user.password_hash.as_deref() else {
        verify_dummy_password(password);
        return Err(ApiError::InvalidCredentials);
    };

    let password_ok = verify_password(password, hash);
    if login_lockout::is_locked(&user) || !user.is_active {
        return Err(ApiError::InvalidCredentials);
    }

    if !password_ok {
        login_lockout::record_failure(db, user.id).await?;
        return Err(ApiError::InvalidCredentials);
    }

    if user.failed_login_count > 0 || user.locked_until.is_some() {
        login_lockout::reset(db, user.id).await?;
    }

    let access_token =
        create_token(&user.id.to_string(), jwt_secret).map_err(|_| ApiError::Internal)?;
    let refresh_token = auth_session::create_session(db, user.id).await?;

    Ok(LoginTokens {
        access_token,
        refresh_token,
    })
}
pub async fn refresh(
    db: &DatabaseConnection,
    token: &str,
    jwt_secret: &str,
) -> Result<LoginTokens, ApiError> {
    let session = auth_session::find_session(db, token)
        .await?
        .ok_or(ApiError::Unauthorized)?;

    if session.revoked_at.is_some() {
        auth_session::revoke_all_sessions(db, session.user_id).await?;
        return Err(ApiError::Unauthorized);
    }

    if session.expires_at < Utc::now() {
        return Err(ApiError::Unauthorized);
    }

    let txn = db.begin().await.map_err(ApiError::from_db)?;

    if !auth_session::revoke_session(&txn, session.id).await? {
        return Err(ApiError::Unauthorized);
    }

    let user = user::Entity::find_by_id(session.user_id)
        .one(&txn)
        .await
        .map_err(ApiError::from_db)?
        .ok_or(ApiError::Unauthorized)?;

    if !user.is_active {
        return Err(ApiError::Unauthorized);
    }

    let access_token =
        create_token(&user.id.to_string(), jwt_secret).map_err(|_| ApiError::Internal)?;
    let refresh_token = auth_session::create_session(&txn, user.id).await?;

    txn.commit().await.map_err(ApiError::from_db)?;

    Ok(LoginTokens {
        access_token,
        refresh_token,
    })
}

pub async fn logout(db: &DatabaseConnection, token: &str) -> Result<(), ApiError> {
    if let Some(session) = auth_session::find_session(db, token).await? {
        auth_session::revoke_session(db, session.id).await?;
    }
    Ok(())
}
pub async fn change_password(
    db: &DatabaseConnection,
    user_id: Uuid,
    current_password: Option<&str>,
    new_password: &str,
) -> Result<(), ApiError> {
    let found = user::Entity::find_by_id(user_id)
        .one(db)
        .await
        .map_err(ApiError::from_db)?
        .filter(|found| found.is_active)
        .ok_or(ApiError::Unauthorized)?;

    let mut fields = HashMap::new();
    check_new_password(&mut fields, new_password);
    if let Some(stored_hash) = &found.password_hash {
        match current_password {
            None => {
                fields.insert("current_password".to_string(), "required".to_string());
            }
            Some(current) if !verify_password(current, stored_hash) => {
                fields.insert("current_password".to_string(), "incorrect".to_string());
            }
            Some(_) => {}
        }
    }
    if !fields.is_empty() {
        return Err(ApiError::ValidationFailed(fields));
    }

    let new_hash = hash_password(new_password).map_err(|_| ApiError::Internal)?;
    let mut active_model = found.into_active_model();
    active_model.password_hash = Set(Some(new_hash));
    active_model.updated_at = Set(Utc::now().fixed_offset());
    active_model.update(db).await.map_err(ApiError::from_db)?;
    Ok(())
}

pub const MIN_PASSWORD_LENGTH: usize = 12;

fn check_new_password(fields: &mut HashMap<String, String>, new_password: &str) {
    if new_password.chars().count() < MIN_PASSWORD_LENGTH {
        fields.insert("new_password".to_string(), "too short".to_string());
    }
}
