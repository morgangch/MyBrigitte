use axum::http::{HeaderMap, header::COOKIE};
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode, decode_header, jwk::JwkSet};
use std::{sync::LazyLock, time::Duration};

use reqwest::{Client, Url};
use serde::Deserialize;

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use sha2::{Digest, Sha256};

use crate::config::MicrosoftConfig;

pub const LOGIN_COOKIE_NAME: &str = "microsoft_login";
const LOGIN_COOKIE_PATH: &str = "/api/auth/microsoft";
const LOGIN_COOKIE_MAX_AGE_SECONDS: u32 = 600;
const HTTP_TIMEOUT: Duration = Duration::from_secs(10);

static HTTP_CLIENT: LazyLock<Client> = LazyLock::new(|| {
    Client::builder()
        .timeout(HTTP_TIMEOUT)
        .build()
        .expect("the Microsoft HTTP client must build")
});

pub fn login_cookie(state: &str, nonce: &str, verifier: &str) -> String {
    format!(
        "{LOGIN_COOKIE_NAME}={state}.{nonce}.{verifier}; HttpOnly; Secure; SameSite=Lax; Path={LOGIN_COOKIE_PATH}; Max-Age={LOGIN_COOKIE_MAX_AGE_SECONDS}"
    )
}

pub fn clear_login_cookie() -> String {
    format!(
        "{LOGIN_COOKIE_NAME}=; HttpOnly; Secure; SameSite=Lax; Path={LOGIN_COOKIE_PATH}; Max-Age=0"
    )
}

pub fn code_challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

pub struct LoginCookie {
    pub state: String,
    pub nonce: String,
    pub verifier: String,
}

pub fn read_login_cookie(headers: &HeaderMap) -> Option<LoginCookie> {
    let value = headers
        .get_all(COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .find_map(|pair| {
            pair.trim()
                .strip_prefix(LOGIN_COOKIE_NAME)?
                .strip_prefix('=')
        })?;
    let mut parts = value.split('.');
    let cookie = LoginCookie {
        state: parts.next()?.to_string(),
        nonce: parts.next()?.to_string(),
        verifier: parts.next()?.to_string(),
    };
    if parts.next().is_some() {
        return None;
    }
    Some(cookie)
}

pub fn authorize_url(config: &MicrosoftConfig, state: &str, nonce: &str, challenge: &str) -> Url {
    let endpoint = format!(
        "https://login.microsoftonline.com/{}/oauth2/v2.0/authorize",
        config.tenant_id
    );
    Url::parse_with_params(
        &endpoint,
        &[
            ("client_id", config.client_id.as_str()),
            ("response_type", "code"),
            ("redirect_uri", config.redirect_uri.as_str()),
            ("response_mode", "query"),
            ("scope", "openid profile email"),
            ("state", state),
            ("nonce", nonce),
            ("code_challenge", challenge),
            ("code_challenge_method", "S256"),
        ],
    )
    .expect("the Microsoft authorize endpoint is a valid URL")
}
#[derive(Deserialize)]
struct MicrosoftTokens {
    id_token: String,
}

pub async fn exchange_code(
    config: &MicrosoftConfig,
    code: &str,
    verifier: &str,
) -> Result<String, String> {
    let endpoint = format!(
        "https://login.microsoftonline.com/{}/oauth2/v2.0/token",
        config.tenant_id
    );
    let response = HTTP_CLIENT
        .post(endpoint)
        .form(&[
            ("client_id", config.client_id.as_str()),
            ("client_secret", config.client_secret.as_str()),
            ("grant_type", "authorization_code"),
            ("code", code),
            ("redirect_uri", config.redirect_uri.as_str()),
            ("code_verifier", verifier),
        ])
        .send()
        .await
        .map_err(|error| error.to_string())?;
    let status = response.status();
    if !status.is_success() {
        let body = response.text().await.unwrap_or_default();
        return Err(format!("token endpoint returned {status}: {body}"));
    }
    let tokens: MicrosoftTokens = response.json().await.map_err(|error| error.to_string())?;
    Ok(tokens.id_token)
}

pub async fn fetch_signing_keys(config: &MicrosoftConfig) -> Result<JwkSet, String> {
    let url = format!(
        "https://login.microsoftonline.com/{}/discovery/v2.0/keys",
        config.tenant_id
    );
    HTTP_CLIENT
        .get(url)
        .send()
        .await
        .map_err(|error| error.to_string())?
        .error_for_status()
        .map_err(|error| error.to_string())?
        .json::<JwkSet>()
        .await
        .map_err(|error| error.to_string())
}

#[derive(Debug, Deserialize)]
pub struct IdTokenClaims {
    pub iss: String,
    pub sub: String,
    pub nonce: String,
    pub email: Option<String>,
    pub preferred_username: Option<String>,
}

pub fn issuer(config: &MicrosoftConfig) -> String {
    format!(
        "https://login.microsoftonline.com/{}/v2.0",
        config.tenant_id
    )
}

pub fn verify_id_token(
    id_token: &str,
    keys: &JwkSet,
    config: &MicrosoftConfig,
    nonce: &str,
) -> Result<IdTokenClaims, String> {
    let header = decode_header(id_token).map_err(|error| error.to_string())?;
    let kid = header.kid.ok_or("id_token without a key id")?;
    let jwk = keys.find(&kid).ok_or("unknown Microsoft signing key")?;
    let key = DecodingKey::from_jwk(jwk).map_err(|error| error.to_string())?;

    let mut validation = Validation::new(Algorithm::RS256);
    validation.set_audience(&[&config.client_id]);
    validation.set_issuer(&[issuer(config)]);

    let claims = decode::<IdTokenClaims>(id_token, &key, &validation)
        .map_err(|error| error.to_string())?
        .claims;
    if claims.nonce != nonce {
        return Err("nonce mismatch".to_string());
    }
    Ok(claims)
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    fn test_config() -> MicrosoftConfig {
        MicrosoftConfig {
            client_id: "client-123".to_string(),
            client_secret: "super-secret-value".to_string(),
            tenant_id: "tenant-456".to_string(),
            redirect_uri: "http://localhost:3001/auth/microsoft/callback".to_string(),
        }
    }

    #[test]
    fn authorize_url_targets_the_tenant_endpoint() {
        let url = authorize_url(&test_config(), "state-abc", "nonce-xyz", "challenge-123");
        assert_eq!(url.host_str(), Some("login.microsoftonline.com"));
        assert_eq!(url.path(), "/tenant-456/oauth2/v2.0/authorize");
    }

    #[test]
    fn authorize_url_carries_the_expected_parameters() {
        let url = authorize_url(&test_config(), "state-abc", "nonce-xyz", "challenge-123");
        let params: HashMap<String, String> = url.query_pairs().into_owned().collect();
        assert_eq!(params["client_id"], "client-123");
        assert_eq!(params["response_type"], "code");
        assert_eq!(
            params["redirect_uri"],
            "http://localhost:3001/auth/microsoft/callback"
        );
        assert_eq!(params["scope"], "openid profile email");
        assert_eq!(params["state"], "state-abc");
        assert_eq!(params["nonce"], "nonce-xyz");
    }

    #[test]
    fn authorize_url_never_contains_the_client_secret() {
        let url = authorize_url(&test_config(), "state-abc", "nonce-xyz", "challenge-123");
        assert!(!url.as_str().contains("super-secret-value"));
    }

    #[test]
    fn login_cookie_holds_state_and_nonce() {
        let cookie = login_cookie("state-abc", "nonce-xyz", "verifier-789");
        assert!(cookie.starts_with("microsoft_login=state-abc.nonce-xyz.verifier-789;"));
    }

    #[test]
    fn login_cookie_is_lax_http_only_and_short_lived() {
        let cookie = login_cookie("state-abc", "nonce-xyz", "verifier-789");
        assert!(cookie.contains("HttpOnly"));
        assert!(cookie.contains("Secure"));
        assert!(cookie.contains("SameSite=Lax"));
        assert!(!cookie.contains("SameSite=Strict"));
        assert!(cookie.contains("Path=/api/auth/microsoft"));
        assert!(cookie.contains("Max-Age=600"));
    }

    #[test]
    fn code_challenge_matches_the_rfc_7636_example() {
        let challenge = code_challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk");
        assert_eq!(challenge, "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
    }

    #[test]
    fn authorize_url_carries_the_pkce_challenge() {
        let url = authorize_url(&test_config(), "state-abc", "nonce-xyz", "challenge-123");
        let params: HashMap<String, String> = url.query_pairs().into_owned().collect();
        assert_eq!(params["code_challenge"], "challenge-123");
        assert_eq!(params["code_challenge_method"], "S256");
    }

    fn headers_with_cookie(value: &str) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(COOKIE, value.parse().unwrap());
        headers
    }

    #[test]
    fn read_login_cookie_finds_its_three_values_among_other_cookies() {
        let headers = headers_with_cookie(
            "theme=dark; microsoft_login=state-abc.nonce-xyz.verifier-789; lang=fr",
        );
        let cookie = read_login_cookie(&headers).unwrap();
        assert_eq!(cookie.state, "state-abc");
        assert_eq!(cookie.nonce, "nonce-xyz");
        assert_eq!(cookie.verifier, "verifier-789");
    }

    #[test]
    fn read_login_cookie_without_the_cookie_returns_none() {
        let headers = headers_with_cookie("theme=dark");
        assert!(read_login_cookie(&headers).is_none());
    }

    #[test]
    fn read_login_cookie_rejects_a_missing_or_extra_part() {
        let missing = headers_with_cookie("microsoft_login=state-abc.nonce-xyz");
        assert!(read_login_cookie(&missing).is_none());
        let extra = headers_with_cookie("microsoft_login=state-abc.nonce-xyz.verifier-789.extra");
        assert!(read_login_cookie(&extra).is_none());
    }

    fn empty_keys() -> JwkSet {
        JwkSet { keys: Vec::new() }
    }

    fn token_with_kid(kid: Option<&str>) -> String {
        use jsonwebtoken::{EncodingKey, Header, encode};

        let header = Header {
            kid: kid.map(str::to_string),
            ..Default::default()
        };
        let key =
            EncodingKey::from_secret(b"secret-de-test-assez-long-pour-hs256-0123456789").unwrap();
        encode(&header, &serde_json::json!({ "sub": "someone" }), &key).unwrap()
    }

    #[test]
    fn issuer_is_the_v2_endpoint_of_the_tenant() {
        assert_eq!(
            issuer(&test_config()),
            "https://login.microsoftonline.com/tenant-456/v2.0"
        );
    }

    #[test]
    fn verify_id_token_rejects_garbage() {
        let result = verify_id_token("not-a-jwt", &empty_keys(), &test_config(), "nonce-xyz");
        assert!(result.is_err());
    }

    #[test]
    fn verify_id_token_rejects_a_token_without_key_id() {
        let token = token_with_kid(None);
        let error =
            verify_id_token(&token, &empty_keys(), &test_config(), "nonce-xyz").unwrap_err();
        assert_eq!(error, "id_token without a key id");
    }

    #[test]
    fn verify_id_token_rejects_an_unknown_signing_key() {
        let token = token_with_kid(Some("unknown"));
        let error =
            verify_id_token(&token, &empty_keys(), &test_config(), "nonce-xyz").unwrap_err();
        assert_eq!(error, "unknown Microsoft signing key");
    }

    #[test]
    fn cleared_login_cookie_expires_now_on_the_same_path() {
        let cookie = clear_login_cookie();
        assert!(cookie.starts_with("microsoft_login=;"));
        assert!(cookie.contains("Path=/api/auth/microsoft"));
        assert!(cookie.contains("Max-Age=0"));
    }
}
