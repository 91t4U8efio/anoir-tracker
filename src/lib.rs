//! ANOIR — демо-фронтенд на Leptos в клиентском режиме.

pub mod app;
pub mod auth;
pub mod catalogue;
pub mod catalogue_page;
pub mod demo;
pub mod demo_data;
pub mod film;
pub mod film_page;
pub mod routes;
pub mod store;
pub mod theme;

pub use auth::{login_href, parse_login, LoginParams, LoginState};
pub use catalogue::{films_href, Catalogue, CatalogueQuery, CatalogueType};
pub use demo::{PersistedState, SessionRole, DEMO_NOW};
pub use demo_data::initial_data;
pub use store::{initial_state, is_valid_next, validate_next, DemoStore, STORAGE_KEY};
