use std::{future::Future, pin::Pin};

use actix_web::{FromRequest, HttpRequest, dev::Payload, web::Data};
use actix_web_httpauth::extractors::bearer::BearerAuth;

use crate::{domain::ids::UserId, error::ApiError, resources::Resources};

#[derive(Debug, Clone)]
pub struct AuthenticatedUser {
    id: UserId,
}

impl AuthenticatedUser {
    pub fn id(&self) -> UserId {
        self.id
    }
}

impl FromRequest for AuthenticatedUser {
    type Error = ApiError;
    type Future = Pin<Box<dyn Future<Output = Result<Self, Self::Error>>>>;

    fn from_request(req: &HttpRequest, _: &mut Payload) -> Self::Future {
        let req = req.clone();

        Box::pin(async move {
            let bearer = BearerAuth::extract(&req)
                .await
                .map_err(|_| ApiError::Unauthorized)?;

            let resources = req
                .app_data::<Data<Resources>>()
                .ok_or(ApiError::InternalServerError)?;

            let id = resources.auth.verify(bearer.token()).await?;

            Ok(Self { id })
        })
    }
}
