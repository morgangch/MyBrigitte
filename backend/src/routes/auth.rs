use axum::{
    Router,
    routing::{get, post},
};

use crate::{AppState, handlers::auth};

pub fn auth_routes() -> Router<AppState> {
    Router::new()
        .route("/me", get(auth::me))
        .route("/auth/login", post(auth::login))
        .route("/auth/refresh", post(auth::refresh))
        .route("/auth/logout", post(auth::logout))
        .route("/me/password", post(auth::change_password))
}
