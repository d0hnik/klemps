use actix_web::{HttpRequest, HttpResponse, Responder, body::BoxBody};

use crate::dto::health::HealthResponse;

macro_rules! impl_json_responder {
    ($($ty:ty),+ $(,)?) => {
        $(
            impl Responder for $ty {
                type Body = BoxBody;

                fn respond_to(self, _: &HttpRequest) -> HttpResponse {
                    HttpResponse::Ok().json(self)
                }
            }
        )+
    };
}

impl_json_responder!(HealthResponse,);
