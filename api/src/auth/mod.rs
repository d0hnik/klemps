mod claims;
mod error;
mod session;
mod verifier;

pub use error::AuthError;
pub use session::AuthenticatedUser;
pub use verifier::JwtVerifier;

#[derive(Clone, PartialEq, Eq)]
pub struct AuthConfig {
    pub issuer: String,
    pub jwks_url: String,
    pub audience: String,
}

impl AuthConfig {
    pub fn new(supabase_url: &str) -> Self {
        let url = supabase_url.trim_end_matches('/');

        Self {
            issuer: format!("{url}/auth/v1"),
            jwks_url: format!("{url}/auth/v1/.well-known/jwks.json"),
            audience: "authenticated".to_owned(),
        }
    }
}
