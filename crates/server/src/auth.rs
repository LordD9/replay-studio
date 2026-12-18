use std::collections::{HashMap, VecDeque};
use std::fmt;
use std::net::{IpAddr, SocketAddr};
use std::sync::{LazyLock, Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use argon2::password_hash::SaltString;
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use axum::Json;
use axum::extract::connect_info::ConnectInfo;
use axum::extract::{Path, Query, Request, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Extension, Router};
use rand_core::{OsRng, RngCore};
use serde::{Deserialize, Serialize};
use store::{Account, AccountId, Device, DeviceId, Sha256Hex};
use subtle::ConstantTimeEq;
use ts_rs::TS;

use crate::api::{ApiError, AppState, TokenQuery, is_media_content};
use crate::ui;

const SESSION_COOKIE: &str = "rs_session";
/// Prefix of every device token, so a leaked one is recognisable in logs and by secret scanners.
pub const DEVICE_TOKEN_PREFIX: &str = "rs_";
const SESSION_TTL_S: i64 = 30 * 24 * 60 * 60;
const MAX_FAILURES: usize = 5;
const FAILURE_WINDOW: Duration = Duration::from_secs(15 * 60);
/// Beyond this many tracked keys, keys whose failures all expired are dropped.
const MAX_TRACKED_KEYS: usize = 4096;
const MIN_PASSWORD_CHARS: usize = 8;
/// Bounds the argon2 work an attacker can ask for.
const MAX_PASSWORD_CHARS: usize = 1024;
const MAX_NAME_CHARS: usize = 64;

/// Who sent a request, once its credentials are checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Caller {
    /// A browser with a session cookie. `session` is the SHA-256 of the cookie.
    Session { account: AccountId, session: Sha256Hex },
    /// A machine with a device token.
    Device { account: AccountId, device: DeviceId },
    /// `REPLAY_STUDIO_TOKEN`, accepted only while no account exists.
    Bootstrap,
}

impl Caller {
    fn account(&self) -> Option<AccountId> {
        match self {
            Caller::Session { account, .. } | Caller::Device { account, .. } => Some(*account),
            Caller::Bootstrap => None,
        }
    }
}

/// Where a request comes from. Forwarded headers count only from a loopback peer, the reverse proxy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Peer {
    ip: Option<IpAddr>,
    https: bool,
}

impl Peer {
    fn of(request: &Request) -> Self {
        let peer = request.extensions().get::<ConnectInfo<SocketAddr>>().map(|c| c.0.ip());
        let proxied = peer.is_some_and(|ip| ip.is_loopback());
        let header = |name| request.headers().get(name).and_then(|v: &HeaderValue| v.to_str().ok());
        let forwarded_ip = header("x-forwarded-for")
            .and_then(|list| list.rsplit(',').next())
            .and_then(|ip| ip.trim().parse::<IpAddr>().ok());
        let https = header("x-forwarded-proto").is_some_and(|proto| proto.eq_ignore_ascii_case("https"));
        Self { ip: if proxied { forwarded_ip.or(peer) } else { peer }, https: proxied && https }
    }
}

/// A password from a request body. Its `Debug` never shows it.
#[derive(Clone, Deserialize)]
#[serde(transparent)]
pub(crate) struct Password(String);

impl fmt::Debug for Password {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Password(..)")
    }
}

/// `GET /api/v1/auth/state`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "state", rename_all = "snake_case")]
#[ts(export)]
pub enum AuthState {
    /// No account exists. `POST /api/v1/auth/setup` with the bootstrap token creates the admin.
    SetupRequired,
    LoggedOut,
    LoggedIn {
        account: Account,
    },
}

/// Answer of `POST /api/v1/auth/devices`. The token is shown here once and never again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct NewDevice {
    pub device: Device,
    pub token: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct LoginRequest {
    username: String,
    password: Password,
}

/// A device token sent in a body. Its `Debug` hides it.
#[derive(Clone, Deserialize)]
#[serde(transparent)]
pub(crate) struct DeviceToken(String);

impl fmt::Debug for DeviceToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceToken(..)")
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct NewDeviceRequest {
    name: String,
    /// With `password`, pairs a device without a session.
    username: Option<String>,
    password: Option<Password>,
    /// The token this PC used until now. When it is a live token of the same account, that device gets the
    /// new token in place, so pairing again never adds a device.
    replaces: Option<DeviceToken>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct PasswordChange {
    current_password: Password,
    new_password: Password,
}

#[derive(Debug, thiserror::Error)]
pub enum SecretError {
    #[error("no randomness from the OS: {0}")]
    Random(String),
    #[error("cannot hash the password: {0}")]
    Hash(String),
}

fn random_hex(bytes: usize) -> Result<String, SecretError> {
    let mut buf = vec![0u8; bytes];
    OsRng.try_fill_bytes(&mut buf).map_err(|e| SecretError::Random(e.to_string()))?;
    Ok(buf.iter().map(|b| format!("{b:02x}")).collect())
}

pub(crate) fn hash_password(password: &str) -> Result<String, SecretError> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|e| SecretError::Hash(e.to_string()))
}

fn verify_password(password: &str, hash: &str) -> bool {
    PasswordHash::new(hash).is_ok_and(|parsed| Argon2::default().verify_password(password.as_bytes(), &parsed).is_ok())
}

/// Checked against when the username is unknown, so both failures cost one argon2 verification.
static DUMMY_HASH: LazyLock<String> =
    LazyLock::new(|| hash_password("no account has this password").unwrap_or_default());

pub(crate) fn one_time_password() -> Result<String, SecretError> {
    random_hex(12)
}

pub(crate) fn now_unix() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum AttemptKey {
    Username(String),
    Ip(IpAddr),
}

/// Failed logins per username and per IP over the last [`FAILURE_WINDOW`].
#[derive(Debug, Default)]
pub(crate) struct Attempts {
    failures: Mutex<HashMap<AttemptKey, VecDeque<Instant>>>,
}

impl Attempts {
    fn keys(username: &str, ip: Option<IpAddr>) -> Vec<AttemptKey> {
        let mut keys = vec![AttemptKey::Username(username.to_ascii_lowercase())];
        keys.extend(ip.map(AttemptKey::Ip));
        keys
    }

    /// How long until one more attempt is allowed, when one of `keys` already failed [`MAX_FAILURES`] times.
    fn blocked(&self, keys: &[AttemptKey], now: Instant) -> Option<Duration> {
        let mut failures = self.failures.lock().unwrap_or_else(PoisonError::into_inner);
        keys.iter()
            .filter_map(|key| {
                let times = failures.get_mut(key)?;
                times.retain(|t| now.duration_since(*t) < FAILURE_WINDOW);
                if times.len() < MAX_FAILURES {
                    return None;
                }
                times.front().map(|t| FAILURE_WINDOW.saturating_sub(now.duration_since(*t)))
            })
            .max()
    }

    fn fail(&self, keys: Vec<AttemptKey>, now: Instant) {
        let mut failures = self.failures.lock().unwrap_or_else(PoisonError::into_inner);
        if failures.len() > MAX_TRACKED_KEYS {
            failures.retain(|_, times| times.back().is_some_and(|t| now.duration_since(*t) < FAILURE_WINDOW));
        }
        for key in keys {
            failures.entry(key).or_default().push_back(now);
        }
    }

    fn succeed(&self, username: &str) {
        let key = AttemptKey::Username(username.to_ascii_lowercase());
        self.failures.lock().unwrap_or_else(PoisonError::into_inner).remove(&key);
    }
}

fn valid_name(raw: &str, what: &str) -> Result<String, ApiError> {
    let name = raw.trim();
    let chars = name.chars().count();
    if chars == 0 || chars > MAX_NAME_CHARS || name.chars().any(char::is_control) {
        return Err(ApiError::BadRequest(format!("{what} must be 1 to {MAX_NAME_CHARS} characters")));
    }
    Ok(name.to_owned())
}

fn valid_new_password(password: &Password) -> Result<(), ApiError> {
    let chars = password.0.chars().count();
    if (MIN_PASSWORD_CHARS..=MAX_PASSWORD_CHARS).contains(&chars) {
        Ok(())
    } else {
        Err(ApiError::BadRequest(format!(
            "the password must be {MIN_PASSWORD_CHARS} to {MAX_PASSWORD_CHARS} characters"
        )))
    }
}

fn session_cookie(value: &str, max_age_s: i64, peer: Peer) -> HeaderValue {
    let secure = if peer.https { "; Secure" } else { "" };
    let cookie = format!("{SESSION_COOKIE}={value}; Path=/; HttpOnly; SameSite=Lax; Max-Age={max_age_s}{secure}");
    HeaderValue::from_str(&cookie).unwrap_or_else(|_| HeaderValue::from_static(""))
}

fn cookie_value(headers: &HeaderMap) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .find_map(|pair| pair.trim().strip_prefix(SESSION_COOKIE)?.strip_prefix('='))
        .filter(|v| !v.is_empty())
        .map(str::to_owned)
}

fn bearer(request: &Request) -> Option<String> {
    let from_header = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(str::to_owned);
    from_header.or_else(|| {
        is_media_content(request.uri().path())
            .then(|| Query::<TokenQuery>::try_from_uri(request.uri()).ok())
            .flatten()
            .and_then(|Query(q)| q.token)
    })
}

/// The `Origin` of the request names the host it was sent to.
fn same_origin(request: &Request) -> bool {
    let header = |name| request.headers().get(name).and_then(|v: &HeaderValue| v.to_str().ok());
    let host = header(header::HOST).or_else(|| request.uri().authority().map(|a| a.as_str()));
    let origin = header(header::ORIGIN).and_then(|o| o.split_once("://")).map(|(_, rest)| rest.trim_end_matches('/'));
    matches!((origin, host), (Some(origin), Some(host)) if origin.eq_ignore_ascii_case(host))
}

/// Routes that answer without credentials: they create them, or say which are needed.
fn is_public(method: &Method, path: &str) -> bool {
    matches!(
        (method.as_str(), path),
        ("GET", "/api/v1/auth/state")
            | ("POST", "/api/v1/auth/setup" | "/api/v1/auth/login" | "/api/v1/auth/logout" | "/api/v1/auth/devices")
    )
}

/// A checked session, with the cookie to send again when its expiry moved.
struct Resolved {
    caller: Caller,
    renew: Option<String>,
}

impl AppState {
    async fn resolve(&self, bearer: Option<String>, cookie: Option<String>) -> Result<Option<Resolved>, ApiError> {
        let set_up = self.set_up();
        if let Some(token) = bearer {
            if !set_up
                && let Some(bootstrap) = self.bootstrap()
                && bool::from(token.as_bytes().ct_eq(bootstrap.as_bytes()))
            {
                return Ok(Some(Resolved { caller: Caller::Bootstrap, renew: None }));
            }
            if !set_up || !token.starts_with(DEVICE_TOKEN_PREFIX) {
                return Ok(None);
            }
            let hash = Sha256Hex::of(token.as_bytes());
            let owner = self.with_store(move |s| s.use_device(&hash)).await?;
            return Ok(owner
                .map(|o| Resolved { caller: Caller::Device { account: o.account, device: o.device }, renew: None }));
        }
        let Some(cookie) = cookie.filter(|_| set_up) else { return Ok(None) };
        let session = Sha256Hex::of(cookie.as_bytes());
        let key = session.clone();
        let hit = self.with_store(move |s| s.touch_session(&key, now_unix(), SESSION_TTL_S)).await?;
        Ok(hit.map(|hit| Resolved {
            caller: Caller::Session { account: hit.account, session },
            renew: hit.renewed.then_some(cookie),
        }))
    }

    /// Checks a username and password, under the rate limit. Unknown users and wrong passwords get the same
    /// error after the same work.
    async fn check_login(&self, peer: Peer, username: &str, password: &Password) -> Result<Account, ApiError> {
        let now = Instant::now();
        if let Some(wait) = self.attempts().blocked(&Attempts::keys(username, peer.ip), now) {
            tracing::warn!(username, ip = ?peer.ip, "login refused: too many failed attempts");
            return Err(ApiError::TooManyAttempts { retry_after_s: wait.as_secs() + 1 });
        }
        let name = username.to_owned();
        let found = self.with_store(move |s| s.credentials(&name)).await?;
        let password = password.0.clone();
        let hash = found.as_ref().map_or_else(|| DUMMY_HASH.clone(), |c| c.password_hash.clone());
        let verified = tokio::task::spawn_blocking(move || {
            password.chars().count() <= MAX_PASSWORD_CHARS && verify_password(&password, &hash)
        })
        .await
        .map_err(|_| ApiError::Worker)?;
        match found {
            Some(credentials) if verified => {
                self.attempts().succeed(username);
                Ok(credentials.account)
            }
            _ => {
                self.attempts().fail(Attempts::keys(username, peer.ip), now);
                tracing::warn!(username, ip = ?peer.ip, "login refused: wrong username or password");
                Err(ApiError::WrongCredentials)
            }
        }
    }

    async fn open_session(&self, account: &Account, peer: Peer) -> Result<HeaderValue, ApiError> {
        let id = random_hex(32).map_err(ApiError::Secret)?;
        let hash = Sha256Hex::of(id.as_bytes());
        let account_id = account.id;
        self.with_store(move |s| s.create_session(&hash, account_id, now_unix() + SESSION_TTL_S)).await?;
        Ok(session_cookie(&id, SESSION_TTL_S, peer))
    }

    async fn new_device(
        &self,
        account: AccountId,
        name: String,
        replaces: Option<DeviceToken>,
    ) -> Result<NewDevice, ApiError> {
        let token = format!("{DEVICE_TOKEN_PREFIX}{}", random_hex(32).map_err(ApiError::Secret)?);
        let hash = Sha256Hex::of(token.as_bytes());
        let old = replaces.map(|DeviceToken(old)| Sha256Hex::of(old.as_bytes()));
        let (device, replaced) = self
            .with_store(move |s| {
                if let Some(old) = old
                    && let Some(device) = s.replace_device(account, &old, &name, &hash)?
                {
                    return Ok((device, true));
                }
                Ok((s.create_device(account, &name, &hash)?, false))
            })
            .await?;
        let what = if replaced { "device token replaced" } else { "device token created" };
        tracing::info!(account = account.0, device = device.id.0, name = device.name, "{what}");
        Ok(NewDevice { device, token })
    }
}

/// Checks the credentials of every request, then lets through the public routes, the UI, and the guarded
/// routes that carry valid credentials. A server with no account and no bootstrap token guards nothing; it
/// only listens on loopback.
pub(crate) async fn authenticate(State(state): State<AppState>, mut request: Request, next: Next) -> Response {
    let peer = Peer::of(&request);
    let bearer = bearer(&request);
    let cookie = cookie_value(request.headers());
    let state_changing = !matches!(*request.method(), Method::GET | Method::HEAD | Method::OPTIONS);
    let from_browser = bearer.is_none() && (cookie.is_some() || request.headers().contains_key(header::ORIGIN));
    if state_changing && from_browser && !same_origin(&request) {
        return ApiError::Forbidden("cross-site request refused").into_response();
    }
    let resolved = match state.resolve(bearer, cookie).await {
        Ok(resolved) => resolved,
        Err(e) => return e.into_response(),
    };
    let path = request.uri().path();
    let guarded = ui::is_guarded(path) && !is_public(request.method(), path);
    let open = !state.set_up() && state.bootstrap().is_none();
    if guarded && resolved.is_none() && !open {
        return ApiError::Unauthorized.into_response();
    }
    request.extensions_mut().insert(peer);
    let renew = resolved.as_ref().and_then(|r| r.renew.clone());
    if let Some(resolved) = resolved {
        request.extensions_mut().insert(resolved.caller);
    }
    let mut response = next.run(request).await;
    if let Some(cookie) = renew
        && !response.headers().contains_key(header::SET_COOKIE)
    {
        response.headers_mut().insert(header::SET_COOKIE, session_cookie(&cookie, SESSION_TTL_S, peer));
    }
    response
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/auth/state", get(auth_state))
        .route("/api/v1/auth/setup", post(setup))
        .route("/api/v1/auth/login", post(login))
        .route("/api/v1/auth/logout", post(logout))
        .route("/api/v1/auth/password", post(change_password))
        .route("/api/v1/auth/devices", get(list_devices).post(create_device))
        .route("/api/v1/auth/devices/{id}", delete(revoke_device))
}

type MaybeCaller = Option<Extension<Caller>>;

fn account_of(caller: &MaybeCaller) -> Result<AccountId, ApiError> {
    caller.as_ref().and_then(|Extension(c)| c.account()).ok_or(ApiError::Unauthorized)
}

async fn auth_state(State(state): State<AppState>, caller: MaybeCaller) -> Result<Json<AuthState>, ApiError> {
    if !state.set_up() {
        return Ok(Json(AuthState::SetupRequired));
    }
    let Some(id) = caller.as_ref().and_then(|Extension(c)| c.account()) else {
        return Ok(Json(AuthState::LoggedOut));
    };
    let account = state.with_store(move |s| s.account(id)).await?;
    Ok(Json(account.map_or(AuthState::LoggedOut, |account| AuthState::LoggedIn { account })))
}

async fn setup(
    State(state): State<AppState>,
    Extension(peer): Extension<Peer>,
    caller: MaybeCaller,
    Json(body): Json<LoginRequest>,
) -> Result<Response, ApiError> {
    if state.set_up() {
        return Err(ApiError::Store(store::Error::AlreadySetUp));
    }
    if state.bootstrap().is_none() {
        return Err(ApiError::Forbidden("set REPLAY_STUDIO_TOKEN on the server to create the first account"));
    }
    if !matches!(caller, Some(Extension(Caller::Bootstrap))) {
        return Err(ApiError::Unauthorized);
    }
    let username = valid_name(&body.username, "the username")?;
    valid_new_password(&body.password)?;
    let password = body.password.0;
    let hash = tokio::task::spawn_blocking(move || hash_password(&password))
        .await
        .map_err(|_| ApiError::Worker)?
        .map_err(ApiError::Secret)?;
    let account = state.with_store(move |s| s.create_first_account(&username, &hash, store::Role::Admin)).await?;
    state.mark_set_up();
    tracing::info!(username = account.username, "admin account created");
    let cookie = state.open_session(&account, peer).await?;
    Ok((StatusCode::CREATED, [(header::SET_COOKIE, cookie)], Json(account)).into_response())
}

async fn login(
    State(state): State<AppState>,
    Extension(peer): Extension<Peer>,
    Json(body): Json<LoginRequest>,
) -> Result<Response, ApiError> {
    let account = state.check_login(peer, &body.username, &body.password).await?;
    tracing::info!(username = account.username, ip = ?peer.ip, "logged in");
    let cookie = state.open_session(&account, peer).await?;
    Ok(([(header::SET_COOKIE, cookie)], Json(account)).into_response())
}

async fn logout(
    State(state): State<AppState>,
    Extension(peer): Extension<Peer>,
    caller: MaybeCaller,
) -> Result<Response, ApiError> {
    if let Some(Extension(Caller::Session { session, .. })) = caller {
        state.with_store(move |s| s.delete_session(&session)).await?;
    }
    Ok((StatusCode::NO_CONTENT, [(header::SET_COOKIE, session_cookie("", 0, peer))]).into_response())
}

async fn change_password(
    State(state): State<AppState>,
    Extension(peer): Extension<Peer>,
    caller: MaybeCaller,
    Json(body): Json<PasswordChange>,
) -> Result<StatusCode, ApiError> {
    let id = account_of(&caller)?;
    let account = state.with_store(move |s| s.account(id)).await?.ok_or(ApiError::Unauthorized)?;
    valid_new_password(&body.new_password)?;
    state.check_login(peer, &account.username, &body.current_password).await?;
    let password = body.new_password.0;
    let hash = tokio::task::spawn_blocking(move || hash_password(&password))
        .await
        .map_err(|_| ApiError::Worker)?
        .map_err(ApiError::Secret)?;
    let keep = match caller {
        Some(Extension(Caller::Session { session, .. })) => Some(session),
        _ => None,
    };
    state.with_store(move |s| s.set_password(id, &hash, keep.as_ref())).await?;
    tracing::info!(username = account.username, "password changed, other sessions ended");
    Ok(StatusCode::NO_CONTENT)
}

async fn list_devices(State(state): State<AppState>, caller: MaybeCaller) -> Result<Json<Vec<Device>>, ApiError> {
    let id = account_of(&caller)?;
    Ok(Json(state.with_store(move |s| s.devices(id)).await?))
}

/// From a session, `{"name"}`. Without one, `{"name", "username", "password"}` pairs a device in one call.
async fn create_device(
    State(state): State<AppState>,
    Extension(peer): Extension<Peer>,
    caller: MaybeCaller,
    Json(body): Json<NewDeviceRequest>,
) -> Result<(StatusCode, Json<NewDevice>), ApiError> {
    let name = valid_name(&body.name, "the device name")?;
    let account = match (body.username, body.password, caller) {
        (Some(username), Some(password), _) => state.check_login(peer, &username, &password).await?.id,
        (None, None, Some(Extension(Caller::Session { account, .. }))) => account,
        (None, None, Some(Extension(Caller::Device { .. }))) => {
            return Err(ApiError::Forbidden("a device token cannot create device tokens, log in"));
        }
        (None, None, _) => return Err(ApiError::Unauthorized),
        _ => return Err(ApiError::BadRequest("send both `username` and `password`, or neither".to_owned())),
    };
    Ok((StatusCode::CREATED, Json(state.new_device(account, name, body.replaces).await?)))
}

async fn revoke_device(
    State(state): State<AppState>,
    caller: MaybeCaller,
    Path(device): Path<i64>,
) -> Result<StatusCode, ApiError> {
    let account = account_of(&caller)?;
    let revoked = state.with_store(move |s| s.revoke_device(account, DeviceId(device))).await?;
    if !revoked {
        return Err(ApiError::Missing("no such device"));
    }
    tracing::info!(account = account.0, device, "device token revoked");
    Ok(StatusCode::NO_CONTENT)
}
