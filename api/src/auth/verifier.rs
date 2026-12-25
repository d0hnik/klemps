use std::time::{Duration, Instant};

use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode, decode_header, jwk::JwkSet};
use reqwest::Client;
use tokio::sync::Mutex;

use super::{claims::Claims, error::AuthError};
use crate::{auth::AuthConfig, domain::ids::UserId};

const JWKS_CACHE_TTL: Duration = Duration::from_secs(300);

struct CachedKeys {
    keys: JwkSet,
    fetched_at: Instant,
}

pub struct JwtVerifier {
    client: Client,
    jwks_url: String,
    validation: Validation,
    cache: Mutex<Option<CachedKeys>>,
}

impl JwtVerifier {
    pub fn new(config: &AuthConfig) -> Result<Self, AuthError> {
        let mut validation = Validation::new(Algorithm::ES256);

        validation.set_issuer(&[config.issuer.as_str()]);
        validation.set_audience(&[config.audience.as_str()]);

        validation.set_required_spec_claims(&["sub", "exp", "iss", "aud"]);

        validation.validate_exp = true;
        validation.leeway = 5;

        let client = Client::builder().timeout(Duration::from_secs(5)).build()?;

        Ok(Self {
            client,
            jwks_url: config.jwks_url.clone(),
            validation,
            cache: Mutex::new(None),
        })
    }

    async fn fetch_keys(&self) -> Result<JwkSet, AuthError> {
        let keys = self
            .client
            .get(&self.jwks_url)
            .send()
            .await?
            .error_for_status()?
            .json::<JwkSet>()
            .await?;

        Ok(keys)
    }

    async fn get_decoding_key(&self, kid: &str) -> Result<DecodingKey, AuthError> {
        let mut cache = self.cache.lock().await;

        let expired = match cache.as_ref() {
            Some(cached) => cached.fetched_at.elapsed() >= JWKS_CACHE_TTL,
            None => true,
        };

        if expired {
            let keys = self.fetch_keys().await?;

            *cache = Some(CachedKeys {
                keys,
                fetched_at: Instant::now(),
            });
        }

        let jwk = cache
            .as_ref()
            .and_then(|cached| cached.keys.find(kid))
            .ok_or(AuthError::UnknownSigningKey)?;

        DecodingKey::from_jwk(jwk).map_err(|_| AuthError::InvalidSigningKey)
    }

    pub async fn verify(&self, token: &str) -> Result<UserId, AuthError> {
        let header = decode_header(token).map_err(|_| AuthError::InvalidToken)?;

        if header.alg != Algorithm::ES256 {
            return Err(AuthError::InvalidToken);
        }

        let kid = header.kid.ok_or(AuthError::InvalidToken)?;

        let key = self.get_decoding_key(&kid).await?;

        let token_data =
            decode::<Claims>(token, &key, &self.validation).map_err(|_| AuthError::InvalidToken)?;

        if token_data.claims.role != "authenticated" {
            return Err(AuthError::InvalidToken);
        }

        Ok(token_data.claims.sub)
    }
}
