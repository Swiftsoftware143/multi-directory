use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ── JWT Claims ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String, // user id
    pub tid: String, // tenant id
    pub role: String,
    pub exp: usize,
    pub iat: usize,
    pub aud: Option<String>,
    pub iss: Option<String>,
    /// Set ONLY on an operator-minted impersonation session: the platform operator's own user id.
    /// Absent on a normal login/refresh token. `#[serde(default)]` keeps every existing token valid
    /// and lets a handler tell a support session apart from a real sign-in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub impersonating: Option<String>,
}

// ── Login / Register ─────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub name: String,
    pub email: String,
    pub password: String,
    pub tenant_name: Option<String>,
    pub tenant_slug: Option<String>,
}

/// The business claim-onboarding request: no password is collected up front — the owner gets a
/// one-time "set your password" link by email. `business_name` + `website` are the ownership key:
/// the website is matched against a listing, and the email must be on the company's own domain.
#[derive(Debug, Deserialize)]
pub struct BusinessRegisterRequest {
    pub name: String,
    pub business_name: String,
    pub email: String,
    pub website: String,
    #[serde(default)]
    pub directory_slug: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct BusinessRegisterResponse {
    pub message: String,
    /// `true` when no listing matched the website and the sign-up waits for a human to approve it.
    pub pending: bool,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: String,
    pub expires_in: i64,
    pub user: UserResponse,
    pub tenant: Option<TenantResponse>,
}

#[derive(Debug, Serialize)]
pub struct RegisterResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: String,
    pub expires_in: i64,
    pub user: UserResponse,
    pub tenant: TenantResponse,
    /// The API key minted INSIDE the signup transaction (kanban t_7863696b): `{id, name, prefix,
    /// key}`. Every account is provisioned with one; it stays viewable in Settings, so this is a
    /// convenience for the welcome screen, not the only chance to see it.
    pub api_key: serde_json::Value,
}

// ── User ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub email: String,
    pub password_hash: String,
    pub name: String,
    pub role: String,
    pub is_active: bool,
    pub last_login_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserResponse {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub email: String,
    pub name: String,
    pub role: String,
    pub is_active: bool,
    pub last_login_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

impl From<User> for UserResponse {
    fn from(u: User) -> Self {
        Self {
            id: u.id,
            tenant_id: u.tenant_id,
            email: u.email,
            name: u.name,
            role: u.role,
            is_active: u.is_active,
            last_login_at: u.last_login_at,
            created_at: u.created_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantResponse {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub is_active: bool,
}

// ── Password Management ──────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct ChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
}

#[derive(Debug, Deserialize)]
pub struct ForgotPasswordRequest {
    pub email: String,
}

#[derive(Debug, Deserialize)]
pub struct ResetPasswordRequest {
    pub token: String,
    pub new_password: String,
}

/// `POST /api/v1/auth/set-password` — the single-use link a signup/join emails. The caller
/// presents the token from the mail and their chosen password; the account gains a real
/// credential and the token is burned.
#[derive(Debug, Deserialize)]
pub struct SetPasswordRequest {
    pub token: String,
    pub password: String,
}
