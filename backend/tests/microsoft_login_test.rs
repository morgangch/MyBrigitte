mod common;

use axum::{
    body::Body,
    http::{
        Request, StatusCode,
        header::{COOKIE, LOCATION, SET_COOKIE},
    },
    response::Response,
};
use backend::{AppState, config::MicrosoftConfig, create_app};
use tower::ServiceExt;

fn state_with_microsoft() -> AppState {
    let mut state = AppState::disconnect(common::TEST_SECRET.to_string());
    state.microsoft = Some(MicrosoftConfig {
        client_id: "client-123".to_string(),
        client_secret: "super-secret-value".to_string(),
        tenant_id: "tenant-456".to_string(),
        redirect_uri: "http://localhost:3001/auth/microsoft/callback".to_string(),
    });
    state
}

async fn get_login(state: AppState) -> Response {
    let request = Request::builder()
        .uri("/auth/microsoft")
        .body(Body::empty())
        .unwrap();
    create_app()
        .with_state(state)
        .oneshot(request)
        .await
        .unwrap()
}

#[tokio::test]
async fn microsoft_login_redirects_to_the_tenant() {
    let response = get_login(state_with_microsoft()).await;
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    let location = response.headers()[LOCATION].to_str().unwrap();
    assert!(
        location.starts_with("https://login.microsoftonline.com/tenant-456/oauth2/v2.0/authorize?")
    );
}

#[tokio::test]
async fn microsoft_login_cookie_matches_the_redirect() {
    let response = get_login(state_with_microsoft()).await;
    let location = response.headers()[LOCATION].to_str().unwrap();
    let cookie = response.headers()[SET_COOKIE].to_str().unwrap();
    let value = cookie
        .strip_prefix("microsoft_login=")
        .unwrap()
        .split(';')
        .next()
        .unwrap();
    let mut parts = value.split('.');
    let state = parts.next().unwrap();
    let nonce = parts.next().unwrap();
    assert!(location.contains(&format!("state={state}")));
    assert!(location.contains(&format!("nonce={nonce}")));
}

#[tokio::test]
async fn microsoft_login_without_settings_is_not_found() {
    let state = AppState::disconnect(common::TEST_SECRET.to_string());
    let response = get_login(state).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn microsoft_login_sends_the_challenge_of_the_cookie_verifier() {
    let response = get_login(state_with_microsoft()).await;
    let location = response.headers()[LOCATION].to_str().unwrap();
    let cookie = response.headers()[SET_COOKIE].to_str().unwrap();
    let value = cookie
        .strip_prefix("microsoft_login=")
        .unwrap()
        .split(';')
        .next()
        .unwrap();
    let verifier = value.split('.').nth(2).unwrap();
    let challenge = backend::auth::microsoft::code_challenge(verifier);
    assert!(location.contains(&format!("code_challenge={challenge}")));
}

async fn get_callback(query: &str, cookie: Option<&str>) -> Response {
    let mut request = Request::builder().uri(format!("/auth/microsoft/callback?{query}"));
    if let Some(cookie) = cookie {
        request = request.header(COOKIE, cookie);
    }
    create_app()
        .with_state(state_with_microsoft())
        .oneshot(request.body(Body::empty()).unwrap())
        .await
        .unwrap()
}

fn set_cookies(response: &Response) -> Vec<String> {
    response
        .headers()
        .get_all(SET_COOKIE)
        .iter()
        .map(|value| value.to_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
async fn microsoft_callback_after_a_cancel_redirects_to_login() {
    let response = get_callback("error=access_denied", None).await;
    assert_eq!(response.status(), StatusCode::FOUND);
    assert_eq!(
        response.headers()[LOCATION],
        "/login?error=microsoft_cancelled"
    );
}

#[tokio::test]
async fn microsoft_callback_with_another_error_is_a_failure() {
    let response = get_callback("error=server_error", None).await;
    assert_eq!(
        response.headers()[LOCATION],
        "/login?error=microsoft_failed"
    );
}

#[tokio::test]
async fn microsoft_callback_without_its_cookie_is_an_invalid_state() {
    let response = get_callback("code=abc&state=state-abc", None).await;
    assert_eq!(
        response.headers()[LOCATION],
        "/login?error=microsoft_invalid_state"
    );
}

#[tokio::test]
async fn microsoft_callback_with_another_state_is_rejected() {
    let cookie = "microsoft_login=state-abc.nonce-xyz.verifier-789";
    let response = get_callback("code=abc&state=forged-state", Some(cookie)).await;
    assert_eq!(
        response.headers()[LOCATION],
        "/login?error=microsoft_invalid_state"
    );
}

#[tokio::test]
async fn failed_microsoft_callback_clears_its_cookie_and_signs_nobody_in() {
    let response = get_callback("error=access_denied", None).await;
    let cookies = set_cookies(&response);
    assert!(
        cookies
            .iter()
            .any(|cookie| cookie.starts_with("microsoft_login=;"))
    );
    assert!(
        !cookies
            .iter()
            .any(|cookie| cookie.starts_with("refresh_token="))
    );
}
