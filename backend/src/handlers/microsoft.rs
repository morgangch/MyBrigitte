use axum::{
    extract::{Query, State},
    http::{
        HeaderMap, StatusCode,
        header::{LOCATION, SET_COOKIE},
    },
    response::{AppendHeaders, IntoResponse, Redirect, Response},
};
use serde::Deserialize;

use crate::{
    AppState,
    auth::{cookie::refresh_cookie, microsoft, refresh::generate_refresh_token},
    error::ApiError,
    services::{auth_session, microsoft as microsoft_service},
};

pub async fn login(State(state): State<AppState>) -> Result<impl IntoResponse, ApiError> {
    let config = state.microsoft.as_ref().ok_or(ApiError::NotFound)?;
    let login_state = generate_refresh_token();
    let nonce = generate_refresh_token();
    let verifier = generate_refresh_token();
    let challenge = microsoft::code_challenge(&verifier);
    let url = microsoft::authorize_url(config, &login_state, &nonce, &challenge);
    Ok((
        [(
            SET_COOKIE,
            microsoft::login_cookie(&login_state, &nonce, &verifier),
        )],
        Redirect::to(url.as_str()),
    ))
}

#[derive(Deserialize)]
pub struct CallbackQuery {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
}

pub async fn callback(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<CallbackQuery>,
) -> Response {
    let mut cookies = vec![(SET_COOKIE, microsoft::clear_login_cookie())];
    let location = match sign_in(&state, &headers, query).await {
        Ok(refresh_token) => {
            cookies.push((SET_COOKIE, refresh_cookie(&refresh_token)));
            "/".to_string()
        }
        Err(reason) => format!("/login?error={reason}"),
    };
    (
        StatusCode::FOUND,
        [(LOCATION, location)],
        AppendHeaders(cookies),
    )
        .into_response()
}

async fn sign_in(
    state: &AppState,
    headers: &HeaderMap,
    query: CallbackQuery,
) -> Result<String, &'static str> {
    if let Some(error) = query.error {
        return Err(match error.as_str() {
            "access_denied" => "microsoft_cancelled",
            _ => failed(format!("Microsoft returned {error}")),
        });
    }
    let config = state.microsoft.as_ref().ok_or("microsoft_failed")?;
    let cookie = microsoft::read_login_cookie(headers).ok_or("microsoft_invalid_state")?;
    if query.state.as_deref() != Some(cookie.state.as_str()) {
        return Err("microsoft_invalid_state");
    }
    let code = query.code.ok_or("microsoft_failed")?;

    let id_token = microsoft::exchange_code(config, &code, &cookie.verifier)
        .await
        .map_err(failed)?;
    let keys = microsoft::fetch_signing_keys(config)
        .await
        .map_err(failed)?;
    let claims =
        microsoft::verify_id_token(&id_token, &keys, config, &cookie.nonce).map_err(failed)?;

    let email = claims
        .email
        .as_deref()
        .or(claims.preferred_username.as_deref());
    let user = microsoft_service::find_or_link_user(&state.db, &claims.iss, &claims.sub, email)
        .await
        .map_err(|_| "microsoft_failed")?
        .ok_or("microsoft_unknown_account")?;
    auth_session::create_session(&state.db, user.id)
        .await
        .map_err(|_| "microsoft_failed")
}

fn failed(error: String) -> &'static str {
    // `error` can hold the callback's `?error=` value or Microsoft's response body:
    // Debug formatting escapes line breaks, so a caller cannot forge log lines.
    eprintln!("Microsoft sign-in failed: {error:?}");
    "microsoft_failed"
}
