mod common;

use backend::{
    entity::{oauth_identity, user},
    services::microsoft::find_or_link_user,
};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, IntoActiveModel, PaginatorTrait, QueryFilter, Set,
};

const ISSUER: &str = "https://login.microsoftonline.com/tenant-456/v2.0";

#[tokio::test]
async fn first_microsoft_sign_in_links_the_account_by_email() {
    let Some(db) = common::test_db().await else {
        return;
    };
    let employee = common::insert_user(&db, user::Role::Employee, None, "Ada", "Lovelace").await;
    let subject = common::unique("subject");

    let found = find_or_link_user(&db, ISSUER, &subject, Some(&employee.email.to_uppercase()))
        .await
        .unwrap()
        .expect("the user should be found by email");
    assert_eq!(found.id, employee.id);

    let links = oauth_identity::Entity::find()
        .filter(oauth_identity::Column::UserId.eq(employee.id))
        .count(&db)
        .await
        .unwrap();
    assert_eq!(links, 1);
}

#[tokio::test]
async fn next_microsoft_sign_in_uses_the_link_without_email() {
    let Some(db) = common::test_db().await else {
        return;
    };
    let employee = common::insert_user(&db, user::Role::Employee, None, "Ada", "Lovelace").await;
    let subject = common::unique("subject");
    find_or_link_user(&db, ISSUER, &subject, Some(&employee.email))
        .await
        .unwrap();

    let found = find_or_link_user(&db, ISSUER, &subject, None)
        .await
        .unwrap()
        .expect("the linked user should be found");
    assert_eq!(found.id, employee.id);
}

#[tokio::test]
async fn microsoft_sign_in_with_an_unknown_email_finds_nobody() {
    let Some(db) = common::test_db().await else {
        return;
    };
    let subject = common::unique("subject");
    let email = format!("{}@test.local", common::unique("nobody"));

    let found = find_or_link_user(&db, ISSUER, &subject, Some(&email))
        .await
        .unwrap();
    assert!(found.is_none());
}

#[tokio::test]
async fn microsoft_sign_in_of_a_deactivated_user_finds_nobody() {
    let Some(db) = common::test_db().await else {
        return;
    };
    let employee = common::insert_user(&db, user::Role::Employee, None, "Ada", "Lovelace").await;
    let email = employee.email.clone();
    let mut active_model = employee.into_active_model();
    active_model.is_active = Set(false);
    active_model.update(&db).await.unwrap();

    let subject = common::unique("subject");
    let found = find_or_link_user(&db, ISSUER, &subject, Some(&email))
        .await
        .unwrap();
    assert!(found.is_none());
}
