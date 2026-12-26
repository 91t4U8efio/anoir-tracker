//! Профиль S-31 и настройки S-21: чистые правила валидации, подписей и сохранения.

use crate::demo::{DemoData, NotificationSettings, UserSubscription};
use crate::note::note_day_label;
use crate::shelf_page::films_count_label;

/// Максимальная длина имени после `trim()`.
pub const MAX_NAME_LEN: usize = 80;
/// Максимальная длина описания после `trim()`.
pub const MAX_BIO_LEN: usize = 500;
/// Максимальный размер файла аватара: 2 МБ включительно.
pub const MAX_AVATAR_SIZE: usize = 2 * 1024 * 1024;

pub const NAME_REQUIRED_ERROR: &str = "Введите имя.";
pub const NAME_TOO_LONG_ERROR: &str = "Имя слишком длинное.";
pub const BIO_TOO_LONG_ERROR: &str = "Описание слишком длинное.";
pub const EMAIL_FORMAT_ERROR: &str = "Проверьте адрес: нужен формат имя@домен.ру.";
pub const AVATAR_TYPE_ERROR: &str = "Нужен файл JPG или PNG.";
pub const AVATAR_SIZE_ERROR: &str = "Файл больше 2 МБ.";
pub const BIO_EMPTY_FALLBACK: &str = "Описание пока не заполнено.";
pub const SUPPORT_TOPIC: &str = "Поддержка";

/// Изменения профиля, которые сохраняются в демо-хранилище.
#[derive(Debug, Clone, PartialEq)]
pub struct ProfileUpdate {
    pub display_name: String,
    pub bio: String,
    pub email: Option<String>,
    pub notification_settings: NotificationSettings,
    pub avatar_url: Option<String>,
}

/// Проверяет имя: после `trim()` обязательное и не длиннее 80 символов.
pub fn validate_name(raw: &str) -> Result<String, &'static str> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(NAME_REQUIRED_ERROR);
    }
    if trimmed.chars().count() > MAX_NAME_LEN {
        return Err(NAME_TOO_LONG_ERROR);
    }
    Ok(trimmed.to_string())
}

/// Проверяет описание: необязательное, после `trim()` не длиннее 500 символов.
pub fn validate_bio(raw: &str) -> Result<String, &'static str> {
    let trimmed = raw.trim();
    if trimmed.chars().count() > MAX_BIO_LEN {
        return Err(BIO_TOO_LONG_ERROR);
    }
    Ok(trimmed.to_string())
}

/// Проверяет email: пустой допустим (`None`), иначе `имя@домен.ру`.
pub fn validate_email(raw: &str) -> Result<Option<String>, &'static str> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if trimmed.chars().any(char::is_whitespace) {
        return Err(EMAIL_FORMAT_ERROR);
    }
    let mut parts = trimmed.split('@');
    let local = parts.next().unwrap_or("");
    let domain = match (parts.next(), parts.next()) {
        (Some(domain), None) => domain,
        _ => return Err(EMAIL_FORMAT_ERROR),
    };
    if local.is_empty() || domain.is_empty() {
        return Err(EMAIL_FORMAT_ERROR);
    }
    let labels: Vec<&str> = domain.split('.').collect();
    if labels.len() < 2 || labels.iter().any(|label| label.is_empty()) {
        return Err(EMAIL_FORMAT_ERROR);
    }
    let zone = labels.last().copied().unwrap_or("");
    if zone.chars().count() < 2 || !zone.chars().all(|ch| ch.is_alphabetic()) {
        return Err(EMAIL_FORMAT_ERROR);
    }
    Ok(Some(trimmed.to_string()))
}

/// Проверяет файл аватара: только JPG/PNG и не больше 2 МБ включительно.
pub fn validate_avatar_file(mime: &str, size: usize) -> Result<(), &'static str> {
    if mime != "image/jpeg" && mime != "image/png" {
        return Err(AVATAR_TYPE_ERROR);
    }
    if size > MAX_AVATAR_SIZE {
        return Err(AVATAR_SIZE_ERROR);
    }
    Ok(())
}

/// Является ли `avatar_url` загруженным фото, а не буквенной заглушкой.
pub fn is_photo_avatar(url: Option<&str>) -> bool {
    url.is_some_and(|value| {
        let value = value.trim();
        if value.starts_with("data:image/") || value.starts_with('/') || value.contains('/') {
            return true;
        }
        value.rsplit_once('.').is_some_and(|(_, ext)| {
            matches!(
                ext.to_ascii_lowercase().as_str(),
                "jpg" | "jpeg" | "png" | "webp" | "gif" | "svg"
            )
        })
    })
}

/// Первая буква имени заглавной для заглушки аватара.
pub fn avatar_letter(name: &str) -> String {
    name.chars()
        .find(|ch| !ch.is_whitespace())
        .map(|ch| ch.to_uppercase().collect())
        .unwrap_or_else(|| "?".to_string())
}

/// Подпись подписки в строке «Моя подписка».
pub fn subscription_label(subscription: Option<&UserSubscription>) -> String {
    match subscription {
        None => "Нет подписки".to_string(),
        Some(subscription) if !subscription.active => "Не активна".to_string(),
        Some(subscription) if subscription.until.trim().is_empty() => "Активна".to_string(),
        Some(subscription) => format!("Активна · до {}", note_day_label(&subscription.until)),
    }
}

/// Мета профиля: `@username · N фильмов`.
pub fn profile_meta(username: &str, watched_count: usize) -> String {
    format!("@{username} · {}", films_count_label(watched_count))
}

/// Описание профиля или подстановка для пустого описания.
pub fn profile_bio(bio: &str) -> String {
    if bio.trim().is_empty() {
        BIO_EMPTY_FALLBACK.to_string()
    } else {
        bio.to_string()
    }
}

/// Готовый текст обращения в поддержку: тема и `user_id`.
pub fn support_context(user_id: &str) -> String {
    format!("Тема: {SUPPORT_TOPIC}\nuser_id: {user_id}")
}

/// Применяет изменения профиля к пользователю `user_id`.
pub fn apply_profile_update(data: &mut DemoData, user_id: &str, update: &ProfileUpdate) -> bool {
    let Some(user) = data.users.iter_mut().find(|user| user.id == user_id) else {
        return false;
    };
    user.display_name = update.display_name.clone();
    user.bio = update.bio.clone();
    user.email = update.email.clone();
    user.notification_settings = update.notification_settings;
    user.avatar_url = update.avatar_url.clone();
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::demo_data::initial_data;

    #[test]
    fn validates_name_with_trim_and_boundaries() {
        assert_eq!(validate_name("  Мария К.  "), Ok("Мария К.".to_string()));
        assert_eq!(validate_name("   "), Err(NAME_REQUIRED_ERROR));
        assert_eq!(validate_name(""), Err(NAME_REQUIRED_ERROR));
        let eighty = "я".repeat(80);
        assert_eq!(validate_name(&eighty), Ok(eighty.clone()));
        assert_eq!(validate_name(&"я".repeat(81)), Err(NAME_TOO_LONG_ERROR));
        assert_eq!(validate_name(&format!("  {eighty}  ")), Ok(eighty));
    }

    #[test]
    fn validates_bio_with_trim_and_boundaries() {
        assert_eq!(validate_bio("  текст  "), Ok("текст".to_string()));
        assert_eq!(validate_bio("   "), Ok(String::new()));
        let five_hundred = "я".repeat(500);
        assert_eq!(validate_bio(&five_hundred), Ok(five_hundred.clone()));
        assert_eq!(validate_bio(&"я".repeat(501)), Err(BIO_TOO_LONG_ERROR));
        assert_eq!(
            validate_bio(&format!("  {five_hundred}  ")),
            Ok(five_hundred)
        );
    }

    #[test]
    fn validates_email_formats() {
        assert_eq!(validate_email(""), Ok(None));
        assert_eq!(validate_email("   "), Ok(None));
        assert_eq!(
            validate_email("  maria.new@example.ru  "),
            Ok(Some("maria.new@example.ru".to_string()))
        );
        assert_eq!(validate_email("a@b.ru"), Ok(Some("a@b.ru".to_string())));
        assert_eq!(
            validate_email("user@sub.example.co"),
            Ok(Some("user@sub.example.co".to_string()))
        );
        for bad in [
            "maria@",
            "@example.ru",
            "maria",
            "maria@example",
            "maria@example.",
            "maria@.ru",
            "maria@example.c",
            "maria@example.r1",
            "maria@@example.ru",
            "maria @example.ru",
            "maria@exam ple.ru",
            "maria@example..ru",
        ] {
            assert_eq!(validate_email(bad), Err(EMAIL_FORMAT_ERROR), "bad: {bad}");
        }
    }

    #[test]
    fn validates_avatar_type_and_size() {
        assert_eq!(validate_avatar_file("image/jpeg", 1024), Ok(()));
        assert_eq!(validate_avatar_file("image/png", MAX_AVATAR_SIZE), Ok(()));
        assert_eq!(
            validate_avatar_file("image/png", MAX_AVATAR_SIZE + 1),
            Err(AVATAR_SIZE_ERROR)
        );
        assert_eq!(
            validate_avatar_file("text/plain", 10),
            Err(AVATAR_TYPE_ERROR)
        );
        assert_eq!(
            validate_avatar_file("image/gif", 10),
            Err(AVATAR_TYPE_ERROR)
        );
    }

    #[test]
    fn detects_photo_avatar_and_letter() {
        assert!(is_photo_avatar(Some("data:image/png;base64,AAA")));
        assert!(is_photo_avatar(Some("/demo-photos/curator.jpg")));
        assert!(is_photo_avatar(Some("demo-photos/curator.jpg")));
        assert!(is_photo_avatar(Some("photo.png")));
        assert!(!is_photo_avatar(Some("М")));
        assert!(!is_photo_avatar(None));
        assert_eq!(avatar_letter("Мария К."), "М");
        assert_eq!(avatar_letter("  иван"), "И");
        assert_eq!(avatar_letter(""), "?");
    }

    #[test]
    fn builds_subscription_labels() {
        let active = UserSubscription {
            active: true,
            until: "2027-01-14".to_string(),
        };
        assert_eq!(subscription_label(Some(&active)), "Активна · до 14 января");
        let undated = UserSubscription {
            active: true,
            until: String::new(),
        };
        assert_eq!(subscription_label(Some(&undated)), "Активна");
        let inactive = UserSubscription {
            active: false,
            until: "2027-01-14".to_string(),
        };
        assert_eq!(subscription_label(Some(&inactive)), "Не активна");
        assert_eq!(subscription_label(None), "Нет подписки");
    }

    #[test]
    fn builds_profile_meta_bio_and_support_context() {
        assert_eq!(profile_meta("maria_k", 5), "@maria_k · 5 фильмов");
        assert_eq!(profile_meta("maria_k", 1), "@maria_k · 1 фильм");
        assert_eq!(profile_bio("Текст"), "Текст");
        assert_eq!(profile_bio("   "), BIO_EMPTY_FALLBACK);
        let context = support_context("maria");
        assert!(context.contains("Тема: Поддержка"));
        assert!(context.contains("user_id: maria"));
    }

    #[test]
    fn applies_profile_update_to_data() {
        let mut data = initial_data();
        let update = ProfileUpdate {
            display_name: "Мария Иванова".to_string(),
            bio: "Новое описание.".to_string(),
            email: Some("maria.new@example.ru".to_string()),
            notification_settings: NotificationSettings {
                new_film: false,
                deadline: true,
                material: true,
                subscription_ending: false,
            },
            avatar_url: Some("data:image/png;base64,AAA".to_string()),
        };
        assert!(apply_profile_update(&mut data, "maria", &update));
        let user = data.users.iter().find(|u| u.id == "maria").unwrap();
        assert_eq!(user.display_name, "Мария Иванова");
        assert_eq!(user.bio, "Новое описание.");
        assert_eq!(user.email.as_deref(), Some("maria.new@example.ru"));
        assert_eq!(user.notification_settings, update.notification_settings);
        assert_eq!(
            user.avatar_url.as_deref(),
            Some("data:image/png;base64,AAA")
        );
        assert!(!apply_profile_update(&mut data, "nobody", &update));
    }
}
