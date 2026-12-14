//! Routes of `docs/API.md` not implemented yet, answered with the examples of
//! [`crate::placeholder`]. Access rules are those of the real routes: `/me/*` needs a signed-in
//! user, the others a manager. Query parameters only pick the shape of the answer (`group_by`,
//! `compare`); periods, filters and pagination are ignored. A shape without example data is
//! `501 not_implemented`, which the web client shows as "pas encore disponible".

use axum::{
    Json,
    extract::rejection::{PathRejection, QueryRejection},
    extract::{Path, Query},
};
use sea_orm::prelude::Uuid;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{
    auth::extractor::{AuthUser, ManagerUser},
    error::ApiError,
    placeholder::{self, paris_today},
};

#[derive(Debug, Deserialize)]
pub struct StatsQuery {
    group_by: Option<String>,
    compare: Option<String>,
}

pub async fn my_work_sessions(_user: AuthUser) -> Json<Value> {
    Json(placeholder::my_work_sessions(paris_today()))
}

pub async fn my_schedule(_user: AuthUser) -> Json<Value> {
    Json(placeholder::my_schedule(paris_today()))
}

pub async fn my_work_policy(_user: AuthUser) -> Json<Value> {
    Json(placeholder::my_work_policy())
}

pub async fn my_stats(
    _user: AuthUser,
    query: Result<Query<StatsQuery>, QueryRejection>,
) -> Result<Json<Value>, ApiError> {
    let Query(query) = query?;
    match (query.group_by.as_deref(), query.compare.as_deref()) {
        (None, None) => Ok(Json(placeholder::my_week_stats())),
        (Some("day"), None) => Ok(Json(placeholder::my_daily_stats(paris_today()))),
        _ => Err(ApiError::NotImplemented),
    }
}

pub async fn list_teams(_manager: ManagerUser) -> Json<Value> {
    let teams = placeholder::teams();
    Json(json!({ "total": teams.len(), "items": teams }))
}

/// An id that is malformed or not among the examples is `404`, like a team that does not exist.
pub async fn get_team(
    _manager: ManagerUser,
    path: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<Value>, ApiError> {
    let Path(id) = path.map_err(|_| ApiError::NotFound)?;
    placeholder::teams()
        .into_iter()
        .find(|team| team["id"] == id.to_string())
        .map(Json)
        .ok_or(ApiError::NotFound)
}

pub async fn presence(_manager: ManagerUser) -> Json<Value> {
    Json(placeholder::presence(paris_today()))
}

pub async fn stats(
    _manager: ManagerUser,
    query: Result<Query<StatsQuery>, QueryRejection>,
) -> Result<Json<Value>, ApiError> {
    let Query(query) = query?;
    match (query.group_by.as_deref(), query.compare.as_deref()) {
        (None, None) => Ok(Json(placeholder::report_stats()["current"].clone())),
        (None, Some("previous")) => Ok(Json(placeholder::report_stats())),
        (Some("week"), None) => Ok(Json(placeholder::report_weekly_stats())),
        (Some("team"), None) => Ok(Json(placeholder::team_stats_by_team())),
        _ => Err(ApiError::NotImplemented),
    }
}

pub async fn alerts(_manager: ManagerUser) -> Json<Value> {
    Json(placeholder::alerts())
}
