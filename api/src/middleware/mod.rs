pub mod cors;
pub mod rate_limit;

use actix_web::middleware::Logger;

pub fn logger() -> Logger {
    Logger::default()
}
