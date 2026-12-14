mod common;

use axum::http::StatusCode;
use backend::{auth::jwt::create_token, entity::user::Role};

use common::{TEST_SECRET, call, call_without_db, insert_user, manager_with_team};

const MANAGER_ROUTES: [&str; 5] = [
    "/teams",
    "/teams/7d9d62db-65a5-c8c3-39ec-047d509182b1",
    "/presence",
    "/stats",
    "/alerts",
];

/// `/me/*` placeholders only check the token, so any subject works without a database.
fn some_user_token() -> String {
    create_token("00000000-0000-0000-0000-000000000001", TEST_SECRET).unwrap()
}

#[tokio::test]
async fn every_placeholder_route_requires_a_token() {
    let me_routes = [
        "/me/work-sessions",
        "/me/schedule",
        "/me/work-policy",
        "/me/stats",
    ];
    for uri in me_routes.iter().chain(MANAGER_ROUTES.iter()) {
        let (status, json) = call_without_db("GET", uri, None, None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "GET {uri}");
        assert_eq!(json["error"]["code"], "unauthenticated", "GET {uri}");
    }
}

#[tokio::test]
async fn me_routes_serve_the_examples() {
    let token = some_user_token();

    let (status, sessions) = call_without_db(
        "GET",
        "/me/work-sessions?from=2026-12-14&to=2026-12-20",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(sessions["total"], 7);
    assert!(sessions["items"][6]["end_time"].is_null());

    let (status, schedule) = call_without_db("GET", "/me/schedule", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(schedule.as_array().unwrap().len(), 5);

    let (status, policy) = call_without_db("GET", "/me/work-policy", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(policy["mode"], "fixed");
    assert_eq!(policy["weekly_schedule"].as_array().unwrap().len(), 5);
}

#[tokio::test]
async fn me_stats_shape_follows_group_by() {
    let token = some_user_token();

    let (status, week) = call_without_db("GET", "/me/stats", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(week["worked_minutes"], 1302);

    let (status, days) = call_without_db("GET", "/me/stats?group_by=day", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(days.as_array().unwrap().len(), 5);
    assert!(days[0]["stats"]["worked_minutes"].is_number());

    let (status, json) =
        call_without_db("GET", "/me/stats?group_by=week", Some(&token), None).await;
    assert_eq!(status, StatusCode::NOT_IMPLEMENTED);
    assert_eq!(json["error"]["code"], "not_implemented");
}

// With a database: the manager routes read the caller's role.

#[tokio::test]
async fn an_employee_is_forbidden_on_manager_placeholders() {
    let Some(db) = common::test_db().await else {
        return;
    };
    let employee = insert_user(&db, Role::Employee, None, "Eli", "Employee").await;
    let token = common::token_for(&employee);

    for uri in MANAGER_ROUTES {
        let (status, json) = call(&db, "GET", uri, Some(&token), None).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "GET {uri}");
        assert_eq!(json["error"]["code"], "forbidden", "GET {uri}");
    }
}

#[tokio::test]
async fn a_manager_gets_the_teams_examples() {
    let Some(db) = common::test_db().await else {
        return;
    };
    let (_, _, token) = manager_with_team(&db).await;

    let (status, teams) = call(&db, "GET", "/teams?limit=200", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(teams["total"], 6);
    assert_eq!(teams["items"].as_array().unwrap().len(), 6);

    let id = teams["items"][1]["id"].as_str().unwrap();
    let (status, team) = call(&db, "GET", &format!("/teams/{id}"), Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(team, teams["items"][1]);

    for uri in [
        "/teams/00000000-0000-0000-0000-000000000001",
        "/teams/not-a-uuid",
    ] {
        let (status, json) = call(&db, "GET", uri, Some(&token), None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "GET {uri}");
        assert_eq!(json["error"]["code"], "not_found", "GET {uri}");
    }
}

#[tokio::test]
async fn a_manager_gets_presence_stats_and_alerts_examples() {
    let Some(db) = common::test_db().await else {
        return;
    };
    let (_, _, token) = manager_with_team(&db).await;

    let (status, presence) = call(&db, "GET", "/presence", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(presence.as_array().unwrap().len(), 9);

    let (status, alerts) = call(
        &db,
        "GET",
        "/alerts?from=2026-09-01&to=2026-09-30",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(alerts["total"], 4);

    let period = "from=2026-09-01&to=2026-09-30";
    let (status, comparison) = call(
        &db,
        "GET",
        &format!("/stats?{period}&compare=previous"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(comparison["current"]["worked_minutes"].is_number());
    assert!(comparison["previous"]["worked_minutes"].is_number());

    let (status, current) = call(&db, "GET", &format!("/stats?{period}"), Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(current, comparison["current"]);

    let (status, weeks) = call(
        &db,
        "GET",
        &format!("/stats?{period}&group_by=week"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(weeks[0]["week_start"].is_string());

    let (status, by_team) = call(
        &db,
        "GET",
        &format!("/stats?{period}&group_by=team"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(by_team.as_array().unwrap().len(), 6);

    let (status, json) = call(
        &db,
        "GET",
        &format!("/stats?{period}&group_by=user"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_IMPLEMENTED);
    assert_eq!(json["error"]["code"], "not_implemented");
}
