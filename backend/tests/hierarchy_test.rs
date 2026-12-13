mod common;

use backend::{
    entity::{team, user},
    services::hierarchy::can_manage,
};
use sea_orm::{ActiveModelTrait, DatabaseConnection, IntoActiveModel, Set};

async fn child_team(db: &DatabaseConnection, parent: &team::Model) -> team::Model {
    let mut child = common::insert_team(db).await.into_active_model();
    child.parent_team_id = Set(Some(parent.id));
    child.update(db).await.unwrap()
}

#[tokio::test]
async fn manager_can_manage_an_employee_of_their_team() {
    let Some(db) = common::test_db().await else {
        return;
    };
    let (manager, team, _) = common::manager_with_team(&db).await;
    let employee =
        common::insert_user(&db, user::Role::Employee, Some(team.id), "Ada", "Lovelace").await;

    assert!(can_manage(&db, manager.id, employee.id).await.unwrap());
}

#[tokio::test]
async fn manager_can_manage_anyone_in_a_team_below() {
    let Some(db) = common::test_db().await else {
        return;
    };
    let (manager, team, _) = common::manager_with_team(&db).await;
    let child = child_team(&db, &team).await;
    let sub_manager =
        common::insert_user(&db, user::Role::Manager, Some(child.id), "Max", "Sub").await;
    let employee =
        common::insert_user(&db, user::Role::Employee, Some(child.id), "Ada", "Lovelace").await;

    assert!(can_manage(&db, manager.id, sub_manager.id).await.unwrap());
    assert!(can_manage(&db, manager.id, employee.id).await.unwrap());
}

#[tokio::test]
async fn manager_cannot_manage_a_peer_manager() {
    let Some(db) = common::test_db().await else {
        return;
    };
    let (manager, team, _) = common::manager_with_team(&db).await;
    let peer = common::insert_user(&db, user::Role::Manager, Some(team.id), "Pia", "Peer").await;

    assert!(!can_manage(&db, manager.id, peer.id).await.unwrap());
}

#[tokio::test]
async fn manager_cannot_manage_another_team() {
    let Some(db) = common::test_db().await else {
        return;
    };
    let (manager, _, _) = common::manager_with_team(&db).await;
    let other = common::insert_team(&db).await;
    let employee =
        common::insert_user(&db, user::Role::Employee, Some(other.id), "Ada", "Lovelace").await;

    assert!(!can_manage(&db, manager.id, employee.id).await.unwrap());
}

#[tokio::test]
async fn employee_cannot_manage_a_colleague() {
    let Some(db) = common::test_db().await else {
        return;
    };
    let team = common::insert_team(&db).await;
    let employee =
        common::insert_user(&db, user::Role::Employee, Some(team.id), "Ada", "Lovelace").await;
    let colleague =
        common::insert_user(&db, user::Role::Employee, Some(team.id), "Bob", "Colleague").await;

    assert!(!can_manage(&db, employee.id, colleague.id).await.unwrap());
}

#[tokio::test]
async fn user_with_a_manager_above_cannot_manage_themselves() {
    let Some(db) = common::test_db().await else {
        return;
    };
    let (_, team, _) = common::manager_with_team(&db).await;
    let child = child_team(&db, &team).await;
    let employee =
        common::insert_user(&db, user::Role::Employee, Some(team.id), "Ada", "Lovelace").await;
    let sub_manager =
        common::insert_user(&db, user::Role::Manager, Some(child.id), "Max", "Sub").await;

    assert!(!can_manage(&db, employee.id, employee.id).await.unwrap());
    assert!(
        !can_manage(&db, sub_manager.id, sub_manager.id)
            .await
            .unwrap()
    );
}

#[tokio::test]
async fn top_manager_can_manage_themselves() {
    let Some(db) = common::test_db().await else {
        return;
    };
    let (manager, _, _) = common::manager_with_team(&db).await;

    assert!(can_manage(&db, manager.id, manager.id).await.unwrap());
}
