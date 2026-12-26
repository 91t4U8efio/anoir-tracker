//! ANOIR — демо-фронтенд на Leptos в клиентском режиме.

pub mod app;
pub mod base;
pub mod catalogue;
pub mod catalogue_page;
pub mod club_page;
pub mod demo;
pub mod demo_data;
pub mod feed;
pub mod feed_page;
pub mod film;
pub mod film_page;
pub mod host_page;
pub mod list_page;
pub mod note;
pub mod notes_page;
pub mod params;
pub mod playlist_editor;
pub mod playlist_editor_page;
pub mod playlists_page;
pub mod profile;
pub mod profile_page;
pub mod pwa;
pub mod routes;
pub mod screening;
pub mod screening_discussion;
pub mod screening_page;
pub mod shelf_page;
pub mod store;
pub mod theme;

pub use catalogue::{films_href, Catalogue, CatalogueQuery, CatalogueType};
pub use demo::{PersistedState, DEMO_NOW};
pub use demo_data::initial_data;
pub use feed::{feed_cards, filter_cards, FeedCard, FeedFilter, FeedMode};
pub use playlists_page::{playlists_count_label, plural_playlists};
pub use profile::{
    apply_profile_update, avatar_letter, is_photo_avatar, profile_bio, profile_meta,
    subscription_label, support_context, validate_avatar_file, validate_bio, validate_email,
    validate_name, ProfileUpdate,
};
pub use screening_discussion::{
    create_post, create_question, create_reply, is_screening_writable, plural_posts,
    plural_questions, posts_count_label, questions_count_label, reply_collapse,
    reply_parent_and_depth, reply_target_exists, screening_datetime_label, select_root_material,
    sorted_visible_questions, toggle_post_vote, toggle_question_vote, validate_screening_text,
    ScreeningDrafts,
};
pub use shelf_page::{
    films_count_label, foreign_playlist_meta, new_films_label, plural_films, plural_new_films,
    shelf_model, ShelfModel,
};
pub use store::{initial_state, DemoStore, SCREENING_DRAFTS_KEY, STORAGE_KEY};
