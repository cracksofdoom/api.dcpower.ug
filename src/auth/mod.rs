mod controller;
mod model;
mod repository;
mod routes;
mod service;

pub use model::AdminUser;
pub use routes::routes;
pub use service::{authenticate, create_admin, normalize_admin_email};
