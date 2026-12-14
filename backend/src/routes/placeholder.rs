use axum::{Router, routing::get};

use crate::{AppState, handlers::placeholder};

/// Example answers for the routes not implemented yet (see [`crate::placeholder`]).
///
/// When a real route lands, delete its line here: Axum panics at startup when two merged routers
/// declare the same method on the same path.
pub fn placeholder_routes() -> Router<AppState> {
    Router::new()
        .route("/me/work-sessions", get(placeholder::my_work_sessions))
        .route("/me/schedule", get(placeholder::my_schedule))
        .route("/me/work-policy", get(placeholder::my_work_policy))
        .route("/me/stats", get(placeholder::my_stats))
        .route("/teams", get(placeholder::list_teams))
        .route("/teams/{id}", get(placeholder::get_team))
        .route("/presence", get(placeholder::presence))
        .route("/stats", get(placeholder::stats))
        .route("/alerts", get(placeholder::alerts))
}
