use crate::{
    api_keys, audit,
    authz::Authenticated,
    mailers::auth::AuthMailer,
    models::{
        _entities::users,
        users::{LoginParams, RegisterParams},
    },
    sessions,
    views::auth::{CurrentResponse, LoginResponse},
};
use axum::http::{header, HeaderMap, HeaderValue};
use axum::routing::delete;
use loco_rs::prelude::*;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::OnceLock;

pub static EMAIL_DOMAIN_RE: OnceLock<Regex> = OnceLock::new();

fn get_allow_email_domain_re() -> &'static Regex {
    EMAIL_DOMAIN_RE.get_or_init(|| {
        Regex::new(r"@example\.com$|@gmail\.com$").expect("Failed to compile regex")
    })
}

fn client_ip(headers: &HeaderMap) -> String {
    headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(',').next())
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "unknown".to_string())
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ForgotParams {
    pub email: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ResetParams {
    pub token: String,
    pub password: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct MagicLinkParams {
    pub email: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ResendVerificationParams {
    pub email: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ChangePasswordParams {
    pub old_password: String,
    pub new_password: String,
}

/// Minimum length enforced for password changes (Frappe's policy baseline).
const MIN_PASSWORD_LEN: usize = 8;

fn attach_cookies(payload: impl Serialize, cookies: &[String]) -> Result<Response> {
    let mut response = format::json(payload)?;
    for cookie in cookies {
        let value = HeaderValue::from_str(cookie).map_err(|_| Error::InternalServerError)?;
        response.headers_mut().append(header::SET_COOKIE, value);
    }
    Ok(response)
}

fn session_cookies(token: &str, csrf: &str, max_age: u64, email: &str) -> Vec<String> {
    vec![
        sessions::cookie("sid", token, Some(max_age), true),
        sessions::cookie("csrf_token", csrf, Some(max_age), false),
        // Frappe's desk reads document.cookie "user_id" to detect expiry.
        sessions::cookie("user_id", &encode_cookie_value(email), Some(max_age), false),
    ]
}

fn encode_cookie_value(value: &str) -> String {
    value
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'@' => {
                (byte as char).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

fn cleared_cookies() -> Vec<String> {
    vec![
        sessions::cookie("sid", "", Some(0), true),
        sessions::cookie("csrf_token", "", Some(0), false),
        sessions::cookie("user_id", "", Some(0), false),
    ]
}

async fn create_session_response(
    ctx: &AppContext,
    user: &users::Model,
    headers: &HeaderMap,
) -> Result<Response> {
    let (token, _sid, csrf) =
        sessions::issue_token(ctx, user, sessions::user_agent(headers).as_deref()).await?;
    let max_age = ctx.config.get_jwt_config()?.expiration;
    let body = LoginResponse::new(user, &token, &csrf);
    attach_cookies(body, &session_cookies(&token, &csrf, max_age, &user.email))
}

/// Register function creates a new user with the given parameters and sends a
/// welcome email to the user
#[debug_handler]
async fn register(
    State(ctx): State<AppContext>,
    Json(params): Json<RegisterParams>,
) -> Result<Response> {
    let res = users::Model::create_with_password(&ctx.db, &params).await;

    let user = match res {
        Ok(user) => user,
        Err(err) => {
            tracing::info!(
                message = err.to_string(),
                user_email = &params.email,
                "could not register user",
            );
            return format::json(());
        }
    };

    let user = user
        .into_active_model()
        .set_email_verification_sent(&ctx.db)
        .await?;

    if let Err(err) = api_keys::ensure(&ctx, &user.email, &user.api_key).await {
        tracing::warn!("could not provision api key: {err}");
    }
    if let Err(err) = crate::users_sync::ensure_user_row(&ctx, &user.email).await {
        tracing::warn!("could not mirror user into tabUser: {err}");
    }

    AuthMailer::send_welcome(&ctx, &user).await?;

    format::json(())
}

/// Verify register user. if the user not verified his email, he can't login to
/// the system.
#[debug_handler]
async fn verify(State(ctx): State<AppContext>, Path(token): Path<String>) -> Result<Response> {
    let Ok(user) = users::Model::find_by_verification_token(&ctx.db, &token).await else {
        return unauthorized("invalid token");
    };

    if user.email_verified_at.is_some() {
        tracing::info!(pid = user.pid.to_string(), "user already verified");
    } else {
        let active_model = user.into_active_model();
        let user = active_model.verified(&ctx.db).await?;
        tracing::info!(pid = user.pid.to_string(), "user verified");
    }

    format::json(())
}

/// In case the user forgot his password  this endpoints generate a forgot token
/// and send email to the user. In case the email not found in our DB, we are
/// returning a valid request for security reasons (not exposing users DB
/// list).
#[debug_handler]
async fn forgot(
    State(ctx): State<AppContext>,
    Json(params): Json<ForgotParams>,
) -> Result<Response> {
    let Ok(user) = users::Model::find_by_email(&ctx.db, &params.email).await else {
        // we don't want to expose our users email. if the email is invalid we still
        // returning success to the caller
        return format::json(());
    };

    let user = user
        .into_active_model()
        .set_forgot_password_sent(&ctx.db)
        .await?;

    AuthMailer::forgot_password(&ctx, &user).await?;

    format::json(())
}

/// reset user password by the given parameters
#[debug_handler]
async fn reset(State(ctx): State<AppContext>, Json(params): Json<ResetParams>) -> Result<Response> {
    let Ok(user) = users::Model::find_by_reset_token(&ctx.db, &params.token).await else {
        // we don't want to expose our users email. if the email is invalid we still
        // returning success to the caller
        tracing::info!("reset token not found");

        return format::json(());
    };
    user.into_active_model()
        .reset_password(&ctx.db, &params.password)
        .await?;

    format::json(())
}

/// Creates a user login, opens a session and returns its JWT (also set as the
/// `sid` cookie for Frappe-style clients).
#[debug_handler]
async fn login(
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Json(params): Json<LoginParams>,
) -> Result<Response> {
    let ip = client_ip(&headers);
    let platform = headers
        .get(header::USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_string();
    let Ok(user) = users::Model::find_by_email(&ctx.db, &params.email).await else {
        tracing::debug!(
            email = params.email,
            "login attempt with non-existent email"
        );
        audit::record_login(&ctx, &params.email, "Failed", &ip, &platform).await;
        return unauthorized("Invalid credentials!");
    };

    if !user.verify_password(&params.password) {
        audit::record_login(&ctx, &user.email, "Failed", &ip, &platform).await;
        return unauthorized("unauthorized!");
    }

    if !crate::users_sync::is_enabled(&ctx, &user.email)
        .await
        .unwrap_or(true)
    {
        audit::record_login(&ctx, &user.email, "Failed", &ip, &platform).await;
        return unauthorized("User is disabled");
    }

    // Backfill API credentials for accounts created before api keys existed.
    if let Err(err) = api_keys::ensure(&ctx, &user.email, &user.api_key).await {
        tracing::warn!("could not provision api key on login: {err}");
    }

    audit::record_login(&ctx, &user.email, "Success", &ip, &platform).await;
    if let Ok(db) = crate::shared::turso_db(&ctx) {
        if let Ok(registry) = crate::shared::registry(&ctx) {
            audit::record(
                db.connection(),
                &registry,
                &user.email,
                "Login",
                "User",
                &user.email,
                &ip,
            )
            .await;
        }
    }
    create_session_response(&ctx, &user, &headers).await
}

#[debug_handler]
async fn current(auth: Authenticated, State(ctx): State<AppContext>) -> Result<Response> {
    let user = users::Model::find_by_pid(&ctx.db, &auth.pid).await?;
    let roles = crate::authz::roles_for(&ctx, &user.email).await?;
    format::json(CurrentResponse::new(&user, roles))
}

/// Self-service password change. Other sessions of the user are revoked so a
/// stale device cannot keep using an old password's session.
#[debug_handler]
async fn change_password(
    auth: Authenticated,
    State(ctx): State<AppContext>,
    Json(params): Json<ChangePasswordParams>,
) -> Result<Response> {
    if params.new_password.chars().count() < MIN_PASSWORD_LEN {
        return bad_request(format!(
            "Password must be at least {MIN_PASSWORD_LEN} characters"
        ));
    }
    let user = users::Model::find_by_pid(&ctx.db, &auth.pid)
        .await
        .map_err(|_| Error::Unauthorized("Invalid session".into()))?;
    if !user.verify_password(&params.old_password) {
        return bad_request("Old password is incorrect");
    }
    let email = user.email.clone();
    user.into_active_model()
        .reset_password(&ctx.db, &params.new_password)
        .await?;
    sessions::remove_for_user(&ctx, &email, auth.sid()).await?;
    format::json(json!({ "message": "Password updated" }))
}

/// Closes the current session and clears the Desk cookies.
#[debug_handler]
async fn logout(auth: Authenticated, State(ctx): State<AppContext>) -> Result<Response> {
    if let Some(sid) = auth.sid() {
        sessions::remove(&ctx, sid).await?;
    }
    if let Ok(user) = users::Model::find_by_pid(&ctx.db, &auth.pid).await {
        let ip = "unknown";
        audit::record_login(&ctx, &user.email, "Logout", ip, "").await;
        if let Ok(db) = crate::shared::turso_db(&ctx) {
            if let Ok(registry) = crate::shared::registry(&ctx) {
                audit::record(
                    db.connection(),
                    &registry,
                    &user.email,
                    "Logout",
                    "User",
                    &user.email,
                    ip,
                )
                .await;
            }
        }
    }
    attach_cookies(json!({ "message": "Logged Out" }), &cleared_cookies())
}

#[debug_handler]
async fn list_sessions(auth: Authenticated, State(ctx): State<AppContext>) -> Result<Response> {
    let user = users::Model::find_by_pid(&ctx.db, &auth.pid).await?;
    let rows = sessions::list(&ctx, &user.email).await?;
    format::json(json!({ "data": rows, "current": auth.sid() }))
}

#[debug_handler]
async fn revoke_session(
    auth: Authenticated,
    State(ctx): State<AppContext>,
    Path(sid): Path<String>,
) -> Result<Response> {
    let user = users::Model::find_by_pid(&ctx.db, &auth.pid).await?;
    if !sessions::owned_by(&ctx, &sid, &user.email).await? {
        return format::json(json!({ "message": "Session not found" }));
    }
    sessions::remove(&ctx, &sid).await?;
    format::json(json!({ "message": "Session revoked" }))
}

/// API key/secret pair for SDK and `Authorization: token <key>:<secret>` use.
#[debug_handler]
async fn api_credentials(auth: Authenticated, State(ctx): State<AppContext>) -> Result<Response> {
    let user = users::Model::find_by_pid(&ctx.db, &auth.pid).await?;
    let (api_key, api_secret) = api_keys::ensure(&ctx, &user.email, &user.api_key).await?;
    format::json(json!({ "api_key": api_key, "api_secret": api_secret }))
}

/// Magic link authentication provides a secure and passwordless way to log in to the application.
///
/// # Flow
/// 1. **Request a Magic Link**:
///    A registered user sends a POST request to `/magic-link` with their email.
///    If the email exists, a short-lived, one-time-use token is generated and sent to the user's email.
///    For security and to avoid exposing whether an email exists, the response always returns 200, even if the email is invalid.
///
/// 2. **Click the Magic Link**:
///    The user clicks the link (/magic-link/{token}), which validates the token and its expiration.
///    If valid, the server generates a JWT and responds with a [`LoginResponse`].
///    If invalid or expired, an unauthorized response is returned.
///
/// This flow enhances security by avoiding traditional passwords and providing a seamless login experience.
async fn magic_link(
    State(ctx): State<AppContext>,
    Json(params): Json<MagicLinkParams>,
) -> Result<Response> {
    let email_regex = get_allow_email_domain_re();
    if !email_regex.is_match(&params.email) {
        tracing::debug!(
            email = params.email,
            "The provided email is invalid or does not match the allowed domains"
        );
        return bad_request("invalid request");
    }

    let Ok(user) = users::Model::find_by_email(&ctx.db, &params.email).await else {
        // we don't want to expose our users email. if the email is invalid we still
        // returning success to the caller
        tracing::debug!(email = params.email, "user not found by email");
        return format::empty_json();
    };

    let user = user.into_active_model().create_magic_link(&ctx.db).await?;
    AuthMailer::send_magic_link(&ctx, &user).await?;

    format::empty_json()
}

/// Verifies a magic link token and authenticates the user.
async fn magic_link_verify(
    Path(token): Path<String>,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
) -> Result<Response> {
    let Ok(user) = users::Model::find_by_magic_token(&ctx.db, &token).await else {
        // we don't want to expose our users email. if the email is invalid we still
        // returning success to the caller
        return unauthorized("unauthorized!");
    };

    let user = user.into_active_model().clear_magic_link(&ctx.db).await?;
    create_session_response(&ctx, &user, &headers).await
}

#[debug_handler]
async fn resend_verification_email(
    State(ctx): State<AppContext>,
    Json(params): Json<ResendVerificationParams>,
) -> Result<Response> {
    let Ok(user) = users::Model::find_by_email(&ctx.db, &params.email).await else {
        tracing::info!(
            email = params.email,
            "User not found for resend verification"
        );
        return format::json(());
    };

    if user.email_verified_at.is_some() {
        tracing::info!(
            pid = user.pid.to_string(),
            "User already verified, skipping resend"
        );
        return format::json(());
    }

    let user = user
        .into_active_model()
        .set_email_verification_sent(&ctx.db)
        .await?;

    AuthMailer::send_welcome(&ctx, &user).await?;
    tracing::info!(pid = user.pid.to_string(), "Verification email re-sent");

    format::json(())
}

#[derive(Debug, Deserialize)]
struct UserPermissionParams {
    allow: String,
    for_value: String,
    #[serde(default)]
    applicable_for: String,
}

#[derive(Debug, Deserialize)]
struct SetPasswordParams {
    new_password: String,
}

async fn admin_only(
    ctx: &AppContext,
    auth: &Authenticated,
) -> Result<crate::permissions::UserContext> {
    let user = crate::authz::user_context(ctx, auth).await?;
    if !user.is_admin() {
        return Err(Error::CustomError(
            axum::http::StatusCode::FORBIDDEN,
            loco_rs::controller::ErrorDetail::with_reason("Administrator only"),
        ));
    }
    Ok(user)
}

#[debug_handler]
async fn my_user_permissions(
    auth: Authenticated,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let user = users::Model::find_by_pid(&ctx.db, &auth.pid).await?;
    let rows = crate::user_permissions::list(&ctx, &user.email).await?;
    format::json(json!({ "data": rows }))
}

#[debug_handler]
async fn add_my_user_permission(
    auth: Authenticated,
    State(ctx): State<AppContext>,
    Json(params): Json<UserPermissionParams>,
) -> Result<Response> {
    let user = users::Model::find_by_pid(&ctx.db, &auth.pid).await?;
    crate::user_permissions::add(
        &ctx,
        &user.email,
        &params.allow,
        &params.for_value,
        &params.applicable_for,
    )
    .await?;
    format::json(json!({ "message": "User Permission added" }))
}

#[debug_handler]
async fn remove_my_user_permission(
    auth: Authenticated,
    State(ctx): State<AppContext>,
    Json(params): Json<UserPermissionParams>,
) -> Result<Response> {
    let user = users::Model::find_by_pid(&ctx.db, &auth.pid).await?;
    crate::user_permissions::remove(
        &ctx,
        &user.email,
        &params.allow,
        &params.for_value,
        &params.applicable_for,
    )
    .await?;
    format::json(json!({ "message": "User Permission removed" }))
}

#[debug_handler]
async fn user_permissions(
    auth: Authenticated,
    State(ctx): State<AppContext>,
    Path(email): Path<String>,
) -> Result<Response> {
    admin_only(&ctx, &auth).await?;
    let rows = crate::user_permissions::list(&ctx, &email).await?;
    format::json(json!({ "data": rows }))
}

#[debug_handler]
async fn add_user_permission(
    auth: Authenticated,
    State(ctx): State<AppContext>,
    Path(email): Path<String>,
    Json(params): Json<UserPermissionParams>,
) -> Result<Response> {
    admin_only(&ctx, &auth).await?;
    crate::user_permissions::add(
        &ctx,
        &email,
        &params.allow,
        &params.for_value,
        &params.applicable_for,
    )
    .await?;
    format::json(json!({ "message": "User Permission added" }))
}

#[debug_handler]
async fn remove_user_permission(
    auth: Authenticated,
    State(ctx): State<AppContext>,
    Path(email): Path<String>,
    Json(params): Json<UserPermissionParams>,
) -> Result<Response> {
    admin_only(&ctx, &auth).await?;
    crate::user_permissions::remove(
        &ctx,
        &email,
        &params.allow,
        &params.for_value,
        &params.applicable_for,
    )
    .await?;
    format::json(json!({ "message": "User Permission removed" }))
}

/// Administrator reset of another user's password (Desk user editor).
#[debug_handler]
async fn set_user_password(
    auth: Authenticated,
    State(ctx): State<AppContext>,
    Path(email): Path<String>,
    Json(params): Json<SetPasswordParams>,
) -> Result<Response> {
    admin_only(&ctx, &auth).await?;
    if params.new_password.chars().count() < MIN_PASSWORD_LEN {
        return bad_request(format!(
            "Password must be at least {MIN_PASSWORD_LEN} characters"
        ));
    }
    let user = users::Model::find_by_email(&ctx.db, &email)
        .await
        .map_err(|_| Error::BadRequest(format!("User {email} not found")))?;
    user.into_active_model()
        .reset_password(&ctx.db, &params.new_password)
        .await?;
    let _ = sessions::remove_for_user(&ctx, &email, None).await;
    format::json(json!({ "message": "Password updated" }))
}

fn add_routes(routes: Routes) -> Routes {
    routes
        .add("/register", post(register))
        .add("/verify/{token}", get(verify))
        .add("/login", post(login))
        .add("/forgot", post(forgot))
        .add("/reset", post(reset))
        .add("/current", get(current))
        .add("/me", get(current))
        .add("/magic-link", post(magic_link))
        .add("/magic-link/{token}", get(magic_link_verify))
        .add("/resend-verification-mail", post(resend_verification_email))
        .add("/change-password", post(change_password))
        .add("/logout", post(logout))
        .add("/sessions", get(list_sessions))
        .add("/sessions/{sid}", delete(revoke_session))
        .add("/api-keys", get(api_credentials))
        .add(
            "/user-permissions",
            get(my_user_permissions)
                .post(add_my_user_permission)
                .delete(remove_my_user_permission),
        )
        .add(
            "/users/{email}/permissions",
            get(user_permissions)
                .post(add_user_permission)
                .delete(remove_user_permission),
        )
        .add("/users/{email}/password", post(set_user_password))
}

pub fn routes() -> Routes {
    add_routes(Routes::new().prefix("/api/auth"))
}

/// The embedded Desk sends requests relative to its base path.
pub fn admin_routes() -> Routes {
    add_routes(Routes::new().prefix("/admin/api/auth"))
}
