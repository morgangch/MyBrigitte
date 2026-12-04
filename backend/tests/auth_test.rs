mod common;

use axum::http::StatusCode;

#[tokio::test]
async fn me_without_token_is_unauthorized() {
    let (status, json) = common::get_json("/me").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(json["error"]["code"], "unauthenticated");
}

#[tokio::test]
async fn me_with_invalid_token_is_unauthorized() {
    let (status, _) = common::get_json_with_token("/me", "pas-un-jwt").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

// POST /auth/login, against the test database.

async fn user_with_password(db: &sea_orm::DatabaseConnection, password: &str) -> String {
    use backend::{auth::password::hash_password, entity::user};
    use sea_orm::{ActiveModelTrait, IntoActiveModel, Set};

    let created = common::insert_user(db, user::Role::Employee, None, "Ada", "Lovelace").await;
    let email = created.email.clone();
    let mut active_model = created.into_active_model();
    active_model.password_hash = Set(Some(hash_password(password).unwrap()));
    active_model.update(db).await.unwrap();
    email
}

#[tokio::test]
async fn login_with_wrong_password_is_invalid_credentials() {
    let Some(db) = common::test_db().await else {
        return;
    };
    let email = user_with_password(&db, "correct horse battery").await;

    let body = serde_json::json!({ "email": email, "password": "wrong" });
    let (status, json) = common::call(&db, "POST", "/auth/login", None, Some(body)).await;

    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(json["error"]["code"], "invalid_credentials");
}

#[tokio::test]
async fn login_with_unknown_email_is_invalid_credentials() {
    let Some(db) = common::test_db().await else {
        return;
    };

    let body = serde_json::json!({ "email": "nobody@test.local", "password": "whatever" });
    let (status, json) = common::call(&db, "POST", "/auth/login", None, Some(body)).await;

    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(json["error"]["code"], "invalid_credentials");
}

#[tokio::test]
async fn login_ignores_email_case() {
    let Some(db) = common::test_db().await else {
        return;
    };
    let email = user_with_password(&db, "correct horse battery").await;

    let body =
        serde_json::json!({ "email": email.to_uppercase(), "password": "correct horse battery" });
    let (status, json) = common::call(&db, "POST", "/auth/login", None, Some(body)).await;

    assert_eq!(status, StatusCode::OK);
    assert!(json["access_token"].is_string());
}
#[tokio::test]
async fn login_creates_a_session_storing_only_the_token_hash() {
    use backend::{auth::refresh::hash_refresh_token, entity::auth_session, services::auth};
    use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};

    let Some(db) = common::test_db().await else {
        return;
    };
    let email = user_with_password(&db, "correct horse battery").await;

    let tokens = auth::login(&db, &email, "correct horse battery", common::TEST_SECRET)
        .await
        .unwrap();

    let session = auth_session::Entity::find()
        .filter(
            auth_session::Column::RefreshTokenHash.eq(hash_refresh_token(&tokens.refresh_token)),
        )
        .one(&db)
        .await
        .unwrap()
        .expect("login must create a session");

    assert_ne!(session.refresh_token_hash, tokens.refresh_token);
    assert!(session.revoked_at.is_none());
    let hours = (session.expires_at - session.created_at).num_hours();
    assert!((167..=168).contains(&hours));
}

#[tokio::test]
async fn failed_login_creates_no_session() {
    use backend::{
        entity::{auth_session, user},
        services::auth,
    };
    use sea_orm::{ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter};

    let Some(db) = common::test_db().await else {
        return;
    };
    let email = user_with_password(&db, "correct horse battery").await;

    let result = auth::login(&db, &email, "wrong", common::TEST_SECRET).await;
    assert!(result.is_err());

    let created = user::Entity::find()
        .filter(user::Column::Email.eq(&email))
        .one(&db)
        .await
        .unwrap()
        .unwrap();
    let sessions = auth_session::Entity::find()
        .filter(auth_session::Column::UserId.eq(created.id))
        .count(&db)
        .await
        .unwrap();
    assert_eq!(sessions, 0);
}

#[tokio::test]
async fn login_returns_a_bearer_token_response() {
    let Some(db) = common::test_db().await else {
        return;
    };
    let email = user_with_password(&db, "correct horse battery").await;

    let body = serde_json::json!({ "email": email, "password": "correct horse battery" });
    let (status, json) = common::call(&db, "POST", "/auth/login", None, Some(body)).await;

    assert_eq!(status, StatusCode::OK);
    assert!(json["access_token"].is_string());
    assert_eq!(json["token_type"], "Bearer");
    assert_eq!(json["expires_in"], 900);
}

// GET /me, against the test database.

#[tokio::test]
async fn me_returns_the_profile_without_the_password_hash() {
    let Some(db) = common::test_db().await else {
        return;
    };
    let team = common::insert_team(&db).await;
    let user = common::insert_user(
        &db,
        backend::entity::user::Role::Employee,
        Some(team.id),
        "Ada",
        "Lovelace",
    )
    .await;

    let token = common::token_for(&user);
    let (status, json) = common::call(&db, "GET", "/me", Some(&token), None).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["id"], user.id.to_string());
    assert_eq!(json["email"], user.email);
    assert_eq!(json["team"]["id"], team.id.to_string());
    assert_eq!(json["has_password"], false);
    assert!(json.get("password_hash").is_none());
}

#[tokio::test]
async fn me_reports_has_password_for_a_user_with_a_password() {
    let Some(db) = common::test_db().await else {
        return;
    };
    let email = user_with_password(&db, "correct horse battery").await;
    let body = serde_json::json!({ "email": email, "password": "correct horse battery" });
    let (_, login) = common::call(&db, "POST", "/auth/login", None, Some(body)).await;
    let token = login["access_token"].as_str().unwrap();

    let (status, json) = common::call(&db, "GET", "/me", Some(token), None).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["has_password"], true);
}

#[tokio::test]
async fn me_for_a_deactivated_user_is_unauthorized() {
    use sea_orm::{ActiveModelTrait, IntoActiveModel, Set};

    let Some(db) = common::test_db().await else {
        return;
    };
    let user = common::insert_user(
        &db,
        backend::entity::user::Role::Employee,
        None,
        "Ada",
        "Lovelace",
    )
    .await;
    let token = common::token_for(&user);
    let mut active_model = user.into_active_model();
    active_model.is_active = Set(false);
    active_model.update(&db).await.unwrap();

    let (status, json) = common::call(&db, "GET", "/me", Some(&token), None).await;

    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(json["error"]["code"], "unauthenticated");
}

// POST /auth/logout, against the test database.

#[tokio::test]
async fn logout_revokes_the_session_so_refresh_fails() {
    use backend::{auth::refresh::hash_refresh_token, entity::auth_session, services::auth};
    use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};

    let Some(db) = common::test_db().await else {
        return;
    };
    let email = user_with_password(&db, "correct horse battery").await;
    let tokens = auth::login(&db, &email, "correct horse battery", common::TEST_SECRET)
        .await
        .unwrap();

    auth::logout(&db, &tokens.refresh_token).await.unwrap();

    let session = auth_session::Entity::find()
        .filter(
            auth_session::Column::RefreshTokenHash.eq(hash_refresh_token(&tokens.refresh_token)),
        )
        .one(&db)
        .await
        .unwrap()
        .expect("the session should still exist");
    assert!(session.revoked_at.is_some());

    let result = auth::refresh(&db, &tokens.refresh_token, common::TEST_SECRET).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn logout_with_an_unknown_token_is_not_an_error() {
    let Some(db) = common::test_db().await else {
        return;
    };

    let result = backend::services::auth::logout(&db, "unknown-token").await;
    assert!(result.is_ok());
}

// POST /me/password, against the test database.

async fn access_token(db: &sea_orm::DatabaseConnection, email: &str, password: &str) -> String {
    let body = serde_json::json!({ "email": email, "password": password });
    let (_, json) = common::call(db, "POST", "/auth/login", None, Some(body)).await;
    json["access_token"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn change_password_sets_a_first_password_without_the_current_one() {
    let Some(db) = common::test_db().await else {
        return;
    };
    let user = common::insert_user(
        &db,
        backend::entity::user::Role::Employee,
        None,
        "Ada",
        "Lovelace",
    )
    .await;
    let token = common::token_for(&user);

    let body = serde_json::json!({ "new_password": "first strong password" });
    let (status, _) = common::call(&db, "POST", "/me/password", Some(&token), Some(body)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let login = serde_json::json!({ "email": user.email, "password": "first strong password" });
    let (status, _) = common::call(&db, "POST", "/auth/login", None, Some(login)).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn change_password_replaces_the_old_one() {
    let Some(db) = common::test_db().await else {
        return;
    };
    let email = user_with_password(&db, "correct horse battery").await;
    let token = access_token(&db, &email, "correct horse battery").await;

    let body = serde_json::json!({
        "current_password": "correct horse battery",
        "new_password": "brand new strong password",
    });
    let (status, _) = common::call(&db, "POST", "/me/password", Some(&token), Some(body)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let old = serde_json::json!({ "email": email, "password": "correct horse battery" });
    let (status, _) = common::call(&db, "POST", "/auth/login", None, Some(old)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let new = serde_json::json!({ "email": email, "password": "brand new strong password" });
    let (status, _) = common::call(&db, "POST", "/auth/login", None, Some(new)).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn change_password_rejects_a_wrong_or_missing_current_password() {
    let Some(db) = common::test_db().await else {
        return;
    };
    let email = user_with_password(&db, "correct horse battery").await;
    let token = access_token(&db, &email, "correct horse battery").await;

    let wrong = serde_json::json!({
        "current_password": "not the right one",
        "new_password": "brand new strong password",
    });
    let (status, json) = common::call(&db, "POST", "/me/password", Some(&token), Some(wrong)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(json["error"]["code"], "validation_failed");
    assert_eq!(json["error"]["fields"]["current_password"], "incorrect");

    let missing = serde_json::json!({ "new_password": "brand new strong password" });
    let (status, json) =
        common::call(&db, "POST", "/me/password", Some(&token), Some(missing)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(json["error"]["fields"]["current_password"], "required");
}

#[tokio::test]
async fn change_password_rejects_a_new_password_under_twelve_characters() {
    let Some(db) = common::test_db().await else {
        return;
    };
    let user = common::insert_user(
        &db,
        backend::entity::user::Role::Employee,
        None,
        "Ada",
        "Lovelace",
    )
    .await;
    let token = common::token_for(&user);

    let body = serde_json::json!({ "new_password": "short" });
    let (status, json) = common::call(&db, "POST", "/me/password", Some(&token), Some(body)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(json["error"]["fields"]["new_password"], "too short");
}

#[tokio::test]
async fn change_password_without_token_is_unauthorized() {
    let body = serde_json::json!({ "new_password": "first strong password" });
    let (status, json) = common::call_without_db("POST", "/me/password", None, Some(body)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(json["error"]["code"], "unauthenticated");
}
