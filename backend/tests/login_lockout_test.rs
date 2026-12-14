mod common;

use axum::http::StatusCode;
use backend::{auth::password::hash_password, entity::user};
use chrono::{TimeDelta, Utc};
use sea_orm::{ActiveModelTrait, DatabaseConnection, EntityTrait, IntoActiveModel, Set};

const PASSWORD: &str = "correct horse battery";

async fn user_with_password(db: &DatabaseConnection) -> user::Model {
    let created = common::insert_user(db, user::Role::Employee, None, "Ada", "Lovelace").await;
    let mut active_model = created.into_active_model();
    active_model.password_hash = Set(Some(hash_password(PASSWORD).unwrap()));
    active_model.update(db).await.unwrap()
}

async fn login(db: &DatabaseConnection, email: &str, password: &str) -> StatusCode {
    let body = serde_json::json!({ "email": email, "password": password });
    let (status, _) = common::call(db, "POST", "/auth/login", None, Some(body)).await;
    status
}

async fn reload(db: &DatabaseConnection, user: &user::Model) -> user::Model {
    user::Entity::find_by_id(user.id)
        .one(db)
        .await
        .unwrap()
        .unwrap()
}

#[tokio::test]
async fn failed_login_increments_the_counter() {
    let Some(db) = common::test_db().await else {
        return;
    };
    let user = user_with_password(&db).await;

    assert_eq!(
        login(&db, &user.email, "wrong").await,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(reload(&db, &user).await.failed_login_count, 1);
}

#[tokio::test]
async fn five_failed_logins_lock_the_account() {
    let Some(db) = common::test_db().await else {
        return;
    };
    let user = user_with_password(&db).await;
    for _ in 0..5 {
        login(&db, &user.email, "wrong").await;
    }

    let locked = reload(&db, &user).await;
    assert!(locked.locked_until.is_some_and(|until| until > Utc::now()));
    assert_eq!(
        login(&db, &user.email, PASSWORD).await,
        StatusCode::UNAUTHORIZED
    );
}

#[tokio::test]
async fn expired_lock_lets_the_user_sign_in_again() {
    let Some(db) = common::test_db().await else {
        return;
    };
    let user = user_with_password(&db).await;
    for _ in 0..5 {
        login(&db, &user.email, "wrong").await;
    }
    let mut active_model = reload(&db, &user).await.into_active_model();
    active_model.locked_until = Set(Some((Utc::now() - TimeDelta::minutes(1)).into()));
    active_model.update(&db).await.unwrap();

    assert_eq!(login(&db, &user.email, PASSWORD).await, StatusCode::OK);
    let after = reload(&db, &user).await;
    assert_eq!(after.failed_login_count, 0);
    assert!(after.locked_until.is_none());
}

#[tokio::test]
async fn successful_login_resets_the_counter() {
    let Some(db) = common::test_db().await else {
        return;
    };
    let user = user_with_password(&db).await;
    for _ in 0..4 {
        login(&db, &user.email, "wrong").await;
    }

    assert_eq!(login(&db, &user.email, PASSWORD).await, StatusCode::OK);
    assert_eq!(reload(&db, &user).await.failed_login_count, 0);
}
