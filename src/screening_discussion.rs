//! Правила T-15: обсуждение и вопросы показа, голоса, ответы, черновики.

use serde::{Deserialize, Serialize};

use crate::demo::{
    ClubMaterial, DemoData, Post, PostVote, Question, QuestionVote, ScreeningStatus, DEMO_NOW,
};
use crate::screening::{feed_materials, is_screening_watched};

/// Максимальная длина текста поста, ответа или вопроса.
pub const MAX_SCREENING_TEXT_LEN: usize = 2000;

/// Ошибка пустого текста.
pub const TEXT_EMPTY_ERROR: &str = "Введите текст.";
/// Ошибка слишком длинного текста.
pub const TEXT_TOO_LONG_ERROR: &str = "Текст слишком длинный.";
/// Ошибка действия в архиве, без отметки показа или для чужой записи.
pub const ACTION_FORBIDDEN_ERROR: &str = "Действие недоступно.";
/// Ошибка неизвестной или удалённой записи.
pub const RECORD_NOT_FOUND_ERROR: &str = "Запись не найдена.";

/// Черновик ответа: идентификатор цели и текст.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplyDraft {
    #[serde(default)]
    pub target_id: String,
    #[serde(default)]
    pub text: String,
}

/// Черновики форм показа, сохраняемые отдельно от `anoir.demo.v1`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreeningDrafts {
    #[serde(default)]
    pub post: String,
    #[serde(default)]
    pub question: String,
    #[serde(default)]
    pub reply: Option<ReplyDraft>,
}

impl ScreeningDrafts {
    /// Есть ли хоть один непустой черновик.
    pub fn is_empty(&self) -> bool {
        self.post.is_empty()
            && self.question.is_empty()
            && self
                .reply
                .as_ref()
                .is_none_or(|draft| draft.text.is_empty())
    }
}

/// Проверяет текст сообщения: пустое или из пробелов отклоняется, длиннее 2000 символов тоже.
/// Возвращает текст после `trim()`.
pub fn validate_screening_text(raw: &str) -> Result<String, &'static str> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(TEXT_EMPTY_ERROR);
    }
    if trimmed.chars().count() > MAX_SCREENING_TEXT_LEN {
        return Err(TEXT_TOO_LONG_ERROR);
    }
    Ok(trimmed.to_string())
}

/// Можно ли писать и голосовать в показе: только активный и добавленный к себе.
pub fn is_screening_writable(data: &DemoData, user_id: &str, screening_id: &str) -> bool {
    match data
        .club_screenings
        .iter()
        .find(|screening| screening.id == screening_id)
    {
        Some(screening) if screening.status == ScreeningStatus::Active => {
            is_screening_watched(data, user_id, screening_id)
        }
        _ => false,
    }
}

/// Склонение слова «пост»: `1 пост`, `2 поста`, `5 постов`.
pub fn plural_posts(count: usize) -> &'static str {
    let mod100 = count % 100;
    let mod10 = count % 10;
    if (11..=14).contains(&mod100) {
        "постов"
    } else if mod10 == 1 {
        "пост"
    } else if (2..=4).contains(&mod10) {
        "поста"
    } else {
        "постов"
    }
}

/// Склонение слова «вопрос»: `1 вопрос`, `2 вопроса`, `5 вопросов`.
pub fn plural_questions(count: usize) -> &'static str {
    let mod100 = count % 100;
    let mod10 = count % 10;
    if (11..=14).contains(&mod100) {
        "вопросов"
    } else if mod10 == 1 {
        "вопрос"
    } else if (2..=4).contains(&mod10) {
        "вопроса"
    } else {
        "вопросов"
    }
}

/// Подпись числа постов: `12 постов`.
pub fn posts_count_label(count: usize) -> String {
    format!("{count} {}", plural_posts(count))
}

/// Подпись числа вопросов: `4 вопроса`.
pub fn questions_count_label(count: usize) -> String {
    format!("{count} {}", plural_questions(count))
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 31,
    }
}

/// Форматирует `created_at` из UTC в московское время (UTC+3): `12 дек · 14:20`.
pub fn screening_datetime_label(created_at: &str) -> String {
    const MONTHS: [&str; 12] = [
        "янв", "фев", "мар", "апр", "май", "июн", "июл", "авг", "сен", "окт", "ноя", "дек",
    ];
    let Some((date, time)) = created_at.split_once('T') else {
        return created_at.to_string();
    };
    let mut date_parts = date.split('-');
    let (Some(year), Some(month), Some(day)) = (
        date_parts
            .next()
            .and_then(|value| value.parse::<i32>().ok()),
        date_parts
            .next()
            .and_then(|value| value.parse::<u32>().ok()),
        date_parts
            .next()
            .and_then(|value| value.parse::<u32>().ok()),
    ) else {
        return created_at.to_string();
    };
    if !(1..=12).contains(&month) || day == 0 || day > days_in_month(year, month) {
        return created_at.to_string();
    }
    let time = time.trim_end_matches('Z');
    let mut time_parts = time.split(':');
    let (Some(hours), Some(minutes)) = (
        time_parts
            .next()
            .and_then(|value| value.parse::<i32>().ok()),
        time_parts
            .next()
            .and_then(|value| value.parse::<u32>().ok()),
    ) else {
        return created_at.to_string();
    };
    if !(0..24).contains(&hours) || minutes >= 60 {
        return created_at.to_string();
    }

    let mut year = year;
    let mut month = month;
    let mut day = day;
    let total_hours = hours + 3;
    let extra_days = total_hours / 24;
    let local_hour = total_hours % 24;
    for _ in 0..extra_days {
        day += 1;
        if day > days_in_month(year, month) {
            day = 1;
            month += 1;
            if month > 12 {
                month = 1;
                year += 1;
            }
        }
    }
    let month_name = MONTHS[(month - 1) as usize];
    format!("{day} {month_name} · {local_hour:02}:{minutes:02}")
}

/// Имя пользователя из демо-данных.
pub fn user_display_name(data: &DemoData, user_id: &str) -> String {
    data.users
        .iter()
        .find(|user| user.id == user_id)
        .map(|user| user.display_name.clone())
        .unwrap_or_else(|| user_id.to_string())
}

/// Первая буква имени заглавной для аватара: «Мария К.» → «М».
pub fn user_initial(display_name: &str) -> String {
    display_name
        .chars()
        .find(|ch| !ch.is_whitespace())
        .map(|ch| ch.to_uppercase().collect::<String>())
        .unwrap_or_else(|| "?".to_string())
}

/// Имя в дательном падеже для подсказки формы ответа.
pub fn reply_target_name(data: &DemoData, target_id: &str) -> String {
    if target_id.starts_with("material-root-") {
        return "Ануару".to_string();
    }
    let Some(post) = data.posts.iter().find(|post| post.id == target_id) else {
        return "пользователю".to_string();
    };
    let name = user_display_name(data, &post.user_id);
    let first = name.split_whitespace().next().unwrap_or(&name);
    match first {
        "Мария" => "Марии".to_string(),
        "Павел" => "Павлу".to_string(),
        "Аня" => "Ане".to_string(),
        "Игорь" => "Игорю".to_string(),
        "Лена" => "Лене".to_string(),
        "Антон" => "Антону".to_string(),
        "Ануар" => "Ануару".to_string(),
        _ => name,
    }
}

/// Выбирает корневой материал обсуждения: `?post=` из ленты, иначе первая запись ленты.
pub fn select_root_material<'a>(
    data: &'a DemoData,
    screening_id: &str,
    requested_post: Option<&str>,
) -> Option<&'a ClubMaterial> {
    let feed = feed_materials(data, screening_id);
    if let Some(requested) = requested_post {
        if let Some(material) = feed.iter().find(|material| material.id == requested) {
            return Some(*material);
        }
    }
    feed.first().copied()
}

/// Существующий корневой пост ведущего для материала записи.
pub fn host_root_post<'a>(
    data: &'a DemoData,
    screening_id: &str,
    host_id: &str,
    material: &ClubMaterial,
) -> Option<&'a Post> {
    data.posts.iter().find(|post| {
        post.screening_id == screening_id
            && post.parent_id.is_none()
            && post.user_id == host_id
            && post.body == material.title
            && post.deleted_at.is_none()
    })
}

/// Идентификатор корня ветки: существующий пост ведущего или виртуальный `material-root-<id>`.
pub fn root_post_id(
    data: &DemoData,
    screening_id: &str,
    host_id: &str,
    material: &ClubMaterial,
) -> String {
    host_root_post(data, screening_id, host_id, material)
        .map(|post| post.id.clone())
        .unwrap_or_else(|| format!("material-root-{}", material.id))
}

/// Обычные корневые посты пользователей (кроме корней ведущего), сначала новые.
pub fn ordinary_root_posts(data: &DemoData, screening_id: &str, host_id: &str) -> Vec<Post> {
    let mut posts: Vec<Post> = data
        .posts
        .iter()
        .filter(|post| {
            post.screening_id == screening_id && post.parent_id.is_none() && post.user_id != host_id
        })
        .cloned()
        .collect();
    posts.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    posts
}

/// Прямые ответы на пост или корень, сначала старые.
pub fn direct_replies(data: &DemoData, screening_id: &str, parent_id: &str) -> Vec<Post> {
    let mut replies: Vec<Post> = data
        .posts
        .iter()
        .filter(|post| {
            post.screening_id == screening_id && post.parent_id.as_deref() == Some(parent_id)
        })
        .cloned()
        .collect();
    replies.sort_by(|a, b| a.created_at.cmp(&b.created_at));
    replies
}

/// Сколько прямых ответов показать и сколько скрыть при свёртке ветки.
pub fn reply_collapse(total: usize, expanded: bool) -> (usize, usize) {
    if !expanded && total > 2 {
        (2, total - 2)
    } else {
        (total, 0)
    }
}

/// Число не удалённых постов показа (корни, ответы и корень ведущего).
pub fn visible_posts_count(data: &DemoData, screening_id: &str) -> usize {
    data.posts
        .iter()
        .filter(|post| post.screening_id == screening_id && post.deleted_at.is_none())
        .count()
}

/// Не удалённые вопросы показа в порядке голосов и даты.
pub fn sorted_visible_questions(data: &DemoData, screening_id: &str) -> Vec<Question> {
    let mut questions: Vec<Question> = data
        .questions
        .iter()
        .filter(|question| question.screening_id == screening_id && question.deleted_at.is_none())
        .cloned()
        .collect();
    questions.sort_by(|a, b| {
        b.votes_count
            .cmp(&a.votes_count)
            .then_with(|| b.created_at.cmp(&a.created_at))
    });
    questions
}

/// Число не удалённых вопросов показа.
pub fn visible_questions_count(data: &DemoData, screening_id: &str) -> usize {
    data.questions
        .iter()
        .filter(|question| question.screening_id == screening_id && question.deleted_at.is_none())
        .count()
}

/// Существует ли цель ответа: неудалённый пост показа или допустимый виртуальный корень.
pub fn reply_target_exists(data: &DemoData, screening_id: &str, target_id: &str) -> bool {
    if let Some(post) = data
        .posts
        .iter()
        .find(|post| post.screening_id == screening_id && post.id == target_id)
    {
        return post.deleted_at.is_none();
    }
    if let Some(material_id) = target_id.strip_prefix("material-root-") {
        return data.club_materials.iter().any(|material| {
            material.screening_id == screening_id && material.id == material_id && !material.is_main
        });
    }
    false
}

/// Родитель и глубина нового ответа по правилам не больше трёх уровней.
pub fn reply_parent_and_depth(
    data: &DemoData,
    screening_id: &str,
    target_id: &str,
) -> Option<(String, u8)> {
    if let Some(post) = data
        .posts
        .iter()
        .find(|post| post.screening_id == screening_id && post.id == target_id)
    {
        if post.deleted_at.is_some() {
            return None;
        }
        return match post.depth {
            0 => Some((target_id.to_string(), 1)),
            1 => Some((target_id.to_string(), 2)),
            _ => Some((
                post.parent_id
                    .clone()
                    .unwrap_or_else(|| target_id.to_string()),
                2,
            )),
        };
    }
    if let Some(material_id) = target_id.strip_prefix("material-root-") {
        let exists = data.club_materials.iter().any(|material| {
            material.screening_id == screening_id && material.id == material_id && !material.is_main
        });
        if exists {
            return Some((target_id.to_string(), 1));
        }
    }
    None
}

fn unique_post_id(data: &DemoData, base: &str) -> String {
    if !data.posts.iter().any(|post| post.id == base) {
        return base.to_string();
    }
    let mut index = 2;
    loop {
        let candidate = format!("{base}-{index}");
        if !data.posts.iter().any(|post| post.id == candidate) {
            return candidate;
        }
        index += 1;
    }
}

fn unique_question_id(data: &DemoData, base: &str) -> String {
    if !data.questions.iter().any(|question| question.id == base) {
        return base.to_string();
    }
    let mut index = 2;
    loop {
        let candidate = format!("{base}-{index}");
        if !data
            .questions
            .iter()
            .any(|question| question.id == candidate)
        {
            return candidate;
        }
        index += 1;
    }
}

/// Ставит или снимает голос пользователя за пост. Возвращает новое состояние голоса.
pub fn toggle_post_vote(
    data: &mut DemoData,
    user_id: &str,
    screening_id: &str,
    post_id: &str,
) -> Result<bool, &'static str> {
    if !is_screening_writable(data, user_id, screening_id) {
        return Err(ACTION_FORBIDDEN_ERROR);
    }
    let Some(post) = data
        .posts
        .iter_mut()
        .find(|post| post.screening_id == screening_id && post.id == post_id)
    else {
        return Err(RECORD_NOT_FOUND_ERROR);
    };
    if post.deleted_at.is_some() {
        return Err(RECORD_NOT_FOUND_ERROR);
    }
    if let Some(index) = data
        .post_votes
        .iter()
        .position(|vote| vote.post_id == post_id && vote.user_id == user_id)
    {
        data.post_votes.remove(index);
        post.votes_count = post.votes_count.saturating_sub(1);
        Ok(false)
    } else {
        data.post_votes.push(PostVote {
            post_id: post_id.to_string(),
            user_id: user_id.to_string(),
            created_at: DEMO_NOW.to_string(),
        });
        post.votes_count = post.votes_count.saturating_add(1);
        Ok(true)
    }
}

/// Ставит или снимает голос пользователя за вопрос. Возвращает новое состояние голоса.
pub fn toggle_question_vote(
    data: &mut DemoData,
    user_id: &str,
    screening_id: &str,
    question_id: &str,
) -> Result<bool, &'static str> {
    if !is_screening_writable(data, user_id, screening_id) {
        return Err(ACTION_FORBIDDEN_ERROR);
    }
    let Some(question) = data
        .questions
        .iter_mut()
        .find(|question| question.screening_id == screening_id && question.id == question_id)
    else {
        return Err(RECORD_NOT_FOUND_ERROR);
    };
    if question.deleted_at.is_some() {
        return Err(RECORD_NOT_FOUND_ERROR);
    }
    if let Some(index) = data
        .question_votes
        .iter()
        .position(|vote| vote.question_id == question_id && vote.user_id == user_id)
    {
        data.question_votes.remove(index);
        question.votes_count = question.votes_count.saturating_sub(1);
        Ok(false)
    } else {
        data.question_votes.push(QuestionVote {
            question_id: question_id.to_string(),
            user_id: user_id.to_string(),
            created_at: DEMO_NOW.to_string(),
        });
        question.votes_count = question.votes_count.saturating_add(1);
        Ok(true)
    }
}

/// Создаёт новый корневой пост пользователя в активном показе с отметкой.
pub fn create_post(
    data: &mut DemoData,
    user_id: &str,
    screening_id: &str,
    raw_body: &str,
) -> Result<String, &'static str> {
    if !is_screening_writable(data, user_id, screening_id) {
        return Err(ACTION_FORBIDDEN_ERROR);
    }
    let body = validate_screening_text(raw_body)?;
    let id = unique_post_id(data, &format!("post-{user_id}-{screening_id}"));
    data.posts.push(Post {
        id: id.clone(),
        screening_id: screening_id.to_string(),
        user_id: user_id.to_string(),
        parent_id: None,
        depth: 0,
        body,
        created_at: DEMO_NOW.to_string(),
        deleted_at: None,
        deleted_by_id: None,
        votes_count: 0,
    });
    Ok(id)
}

/// Создаёт ответ на пост, ответ или виртуальный корень с ограничением глубины двумя ответами.
pub fn create_reply(
    data: &mut DemoData,
    user_id: &str,
    screening_id: &str,
    target_id: &str,
    raw_body: &str,
) -> Result<String, &'static str> {
    if !is_screening_writable(data, user_id, screening_id) {
        return Err(ACTION_FORBIDDEN_ERROR);
    }
    let body = validate_screening_text(raw_body)?;
    let (parent_id, depth) =
        reply_parent_and_depth(data, screening_id, target_id).ok_or(RECORD_NOT_FOUND_ERROR)?;
    let id = unique_post_id(data, &format!("reply-{user_id}-{screening_id}"));
    data.posts.push(Post {
        id: id.clone(),
        screening_id: screening_id.to_string(),
        user_id: user_id.to_string(),
        parent_id: Some(parent_id),
        depth,
        body,
        created_at: DEMO_NOW.to_string(),
        deleted_at: None,
        deleted_by_id: None,
        votes_count: 0,
    });
    Ok(id)
}

/// Создаёт вопрос к показу в активном показе с отметкой.
pub fn create_question(
    data: &mut DemoData,
    user_id: &str,
    screening_id: &str,
    raw_body: &str,
) -> Result<String, &'static str> {
    if !is_screening_writable(data, user_id, screening_id) {
        return Err(ACTION_FORBIDDEN_ERROR);
    }
    let body = validate_screening_text(raw_body)?;
    let id = unique_question_id(data, &format!("question-{user_id}-{screening_id}"));
    data.questions.push(Question {
        id: id.clone(),
        screening_id: screening_id.to_string(),
        user_id: user_id.to_string(),
        body,
        created_at: DEMO_NOW.to_string(),
        deleted_at: None,
        votes_count: 0,
    });
    Ok(id)
}

/// Пользователь уже голосовал за пост.
pub fn has_post_vote(data: &DemoData, user_id: &str, post_id: &str) -> bool {
    data.post_votes
        .iter()
        .any(|vote| vote.user_id == user_id && vote.post_id == post_id)
}

/// Пользователь уже голосовал за вопрос.
pub fn has_question_vote(data: &DemoData, user_id: &str, question_id: &str) -> bool {
    data.question_votes
        .iter()
        .any(|vote| vote.user_id == user_id && vote.question_id == question_id)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use leptos::prelude::untrack;

    use super::*;
    use crate::demo_data::initial_data;
    use crate::screening::find_screening;
    use crate::store::tests::MemoryStorage;
    use crate::store::{DemoStore, StorageBackend, STORAGE_KEY};

    #[test]
    fn formats_utc_to_moscow_time_with_rollover() {
        assert_eq!(
            screening_datetime_label("2026-12-12T11:20:00Z"),
            "12 дек · 14:20"
        );
        assert_eq!(
            screening_datetime_label("2026-12-11T06:40:00Z"),
            "11 дек · 09:40"
        );
        assert_eq!(screening_datetime_label(DEMO_NOW), "25 дек · 12:00");
        assert_eq!(
            screening_datetime_label("2026-12-31T22:30:00Z"),
            "1 янв · 01:30"
        );
        assert_eq!(
            screening_datetime_label("2026-12-31T20:59:00Z"),
            "31 дек · 23:59"
        );
        // Високосный февраль.
        assert_eq!(
            screening_datetime_label("2028-02-28T22:15:00Z"),
            "29 фев · 01:15"
        );
        assert_eq!(
            screening_datetime_label("2028-02-29T22:15:00Z"),
            "1 мар · 01:15"
        );
        assert_eq!(screening_datetime_label("bad"), "bad");
    }

    #[test]
    fn pluralizes_posts_and_questions() {
        let post_cases = [
            (0, "0 постов"),
            (1, "1 пост"),
            (2, "2 поста"),
            (4, "4 поста"),
            (5, "5 постов"),
            (11, "11 постов"),
            (12, "12 постов"),
            (14, "14 постов"),
            (21, "21 пост"),
            (22, "22 поста"),
            (24, "24 поста"),
            (25, "25 постов"),
            (101, "101 пост"),
            (111, "111 постов"),
        ];
        for (count, expected) in post_cases {
            assert_eq!(posts_count_label(count), expected);
        }
        assert_eq!(questions_count_label(1), "1 вопрос");
        assert_eq!(questions_count_label(2), "2 вопроса");
        assert_eq!(questions_count_label(4), "4 вопроса");
        assert_eq!(questions_count_label(5), "5 вопросов");
        assert_eq!(questions_count_label(11), "11 вопросов");
        assert_eq!(questions_count_label(21), "21 вопрос");
    }

    #[test]
    fn selects_root_material_and_existing_or_virtual_root() {
        let data = initial_data();
        let tips = select_root_material(&data, "active", None).unwrap();
        assert_eq!(tips.id, "material-tips");
        let city = select_root_material(&data, "active", Some("material-city")).unwrap();
        assert_eq!(city.id, "material-city");
        // Неизвестный id и главный материал откатываются к первой записи ленты.
        assert_eq!(
            select_root_material(&data, "active", Some("nope"))
                .unwrap()
                .id,
            "material-tips"
        );
        assert_eq!(
            select_root_material(&data, "active", Some("material-main"))
                .unwrap()
                .id,
            "material-tips"
        );
        assert!(select_root_material(&data, "seven", Some("material-city")).is_none());

        let (club, _) = find_screening(&data, "kino-club", "active").unwrap();
        let existing = host_root_post(&data, "active", &club.host_id, tips).unwrap();
        assert_eq!(existing.id, "post-host-root");
        assert_eq!(
            root_post_id(&data, "active", &club.host_id, tips),
            "post-host-root"
        );
        assert!(host_root_post(&data, "active", &club.host_id, city).is_none());
        assert_eq!(
            root_post_id(&data, "active", &club.host_id, city),
            "material-root-material-city"
        );
    }

    #[test]
    fn sorts_roots_newest_first_and_replies_oldest_first() {
        let data = initial_data();
        let roots = ordinary_root_posts(&data, "active", "curator");
        let ids: Vec<&str> = roots.iter().map(|post| post.id.as_str()).collect();
        assert_eq!(ids, ["post-maria-root", "post-igor-root", "post-anya-root"]);
        assert!(roots.iter().all(|post| post.parent_id.is_none()));

        let host_replies = direct_replies(&data, "active", "post-host-root");
        let ids: Vec<&str> = host_replies.iter().map(|post| post.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "post-maria-host-reply",
                "post-pavel-host-reply-1",
                "post-anya-host-reply"
            ]
        );
        let igor_replies = direct_replies(&data, "active", "post-igor-root");
        let ids: Vec<&str> = igor_replies.iter().map(|post| post.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "post-deleted",
                "post-lena-igor-reply",
                "post-anton-igor-reply"
            ]
        );
    }

    #[test]
    fn collapses_branches_with_more_than_two_replies() {
        let data = initial_data();
        // У корня ведущего три прямых ответа, первый скрыт.
        let replies = direct_replies(&data, "active", "post-host-root");
        let (visible, hidden) = reply_collapse(replies.len(), false);
        assert_eq!((visible, hidden), (2, 1));
        assert_eq!(replies[visible].id, "post-anya-host-reply");
        // Заглушка удалённого поста входит в первые два.
        let replies = direct_replies(&data, "active", "post-igor-root");
        let (visible, hidden) = reply_collapse(replies.len(), false);
        assert_eq!((visible, hidden), (2, 1));
        assert_eq!(replies[0].id, "post-deleted");
        assert!(replies[0].deleted_at.is_some());
        assert_eq!(replies[2].id, "post-anton-igor-reply");
        // После раскрытия все ответы видны, скрытых нет.
        assert_eq!(reply_collapse(3, true), (3, 0));
        assert_eq!(reply_collapse(2, false), (2, 0));
    }

    #[test]
    fn nesting_keeps_three_levels_and_siblings_on_depth_two() {
        let mut data = initial_data();
        // Ответ на корень depth 0 → depth 1.
        let id = create_reply(
            &mut data,
            "maria",
            "active",
            "post-maria-root",
            "  root reply  ",
        )
        .unwrap();
        let reply = data.posts.iter().find(|post| post.id == id).unwrap();
        assert_eq!(reply.parent_id.as_deref(), Some("post-maria-root"));
        assert_eq!(reply.depth, 1);
        assert_eq!(reply.body, "root reply");

        // Ответ на ответ depth 1 → depth 2.
        let id = create_reply(
            &mut data,
            "maria",
            "active",
            "post-pavel-maria-reply",
            "   ",
        )
        .unwrap_err();
        assert_eq!(id, TEXT_EMPTY_ERROR);
        let id = create_reply(
            &mut data,
            "maria",
            "active",
            "post-pavel-maria-reply",
            "depth two",
        )
        .unwrap();
        let reply = data.posts.iter().find(|post| post.id == id).unwrap();
        assert_eq!(reply.parent_id.as_deref(), Some("post-pavel-maria-reply"));
        assert_eq!(reply.depth, 2);

        // Ответ на depth 2 не создаёт четвёртый уровень: тот же parent_id, depth 2.
        let id = create_reply(
            &mut data,
            "maria",
            "active",
            "post-maria-nested-reply",
            "sibling on depth two",
        )
        .unwrap();
        let reply = data.posts.iter().find(|post| post.id == id).unwrap();
        assert_eq!(reply.parent_id.as_deref(), Some("post-pavel-maria-reply"));
        assert_eq!(reply.depth, 2);
        let siblings = direct_replies(&data, "active", "post-pavel-maria-reply");
        assert_eq!(
            siblings
                .iter()
                .map(|post| post.id.as_str())
                .collect::<Vec<_>>(),
            [
                "post-maria-nested-reply",
                "reply-maria-active-2",
                id.as_str()
            ]
        );
        assert!(siblings.iter().all(|post| post.depth == 2));
    }

    #[test]
    fn virtual_root_replies_are_stored_with_virtual_parent() {
        let mut data = initial_data();
        let material = select_root_material(&data, "active", Some("material-city"))
            .unwrap()
            .clone();
        let root_id = root_post_id(&data, "active", "curator", &material);
        assert_eq!(root_id, "material-root-material-city");
        assert!(reply_target_exists(&data, "active", &root_id));
        let reply_id =
            create_reply(&mut data, "maria", "active", &root_id, "  ответ к городу  ").unwrap();
        let reply = data.posts.iter().find(|post| post.id == reply_id).unwrap();
        assert_eq!(
            reply.parent_id.as_deref(),
            Some("material-root-material-city")
        );
        assert_eq!(reply.depth, 1);
        assert_eq!(reply.user_id, "maria");
        assert_eq!(reply.body, "ответ к городу");
        assert_eq!(reply.created_at, DEMO_NOW);
        assert_eq!(reply.votes_count, 0);
        let replies = direct_replies(&data, "active", &root_id);
        assert_eq!(replies.len(), 1);
        assert_eq!(replies[0].id, reply_id);
    }

    #[test]
    fn deleted_post_keeps_replies_and_deleted_question_is_hidden() {
        let mut data = initial_data();
        let deleted_post = data
            .posts
            .iter()
            .find(|post| post.id == "post-deleted")
            .unwrap();
        assert!(deleted_post.deleted_at.is_some());
        assert_eq!(visible_posts_count(&data, "active"), 12);
        // Удалённая запись не принимает голоса и ответы.
        assert_eq!(
            toggle_post_vote(&mut data, "maria", "active", "post-deleted").unwrap_err(),
            RECORD_NOT_FOUND_ERROR
        );
        assert_eq!(
            create_reply(&mut data, "maria", "active", "post-deleted", "text").unwrap_err(),
            RECORD_NOT_FOUND_ERROR
        );
        // Если удалить родителя с ответами, ответы остаются.
        data.posts
            .iter_mut()
            .find(|post| post.id == "post-maria-host-reply")
            .unwrap()
            .deleted_at = Some(DEMO_NOW.to_string());
        let children = direct_replies(&data, "active", "post-maria-host-reply");
        assert_eq!(children.len(), 1);
        assert_eq!(children[0].id, "post-pavel-host-reply-2");

        // Удалённый вопрос скрыт из списка и счётчика, голосовать за него нельзя.
        data.questions
            .iter_mut()
            .find(|question| question.id == "question-clock")
            .unwrap()
            .deleted_at = Some(DEMO_NOW.to_string());
        let questions = sorted_visible_questions(&data, "active");
        assert_eq!(questions.len(), 3);
        assert_eq!(visible_questions_count(&data, "active"), 3);
        assert!(questions
            .iter()
            .all(|question| question.id != "question-clock"));
        assert_eq!(
            toggle_question_vote(&mut data, "maria", "active", "question-clock").unwrap_err(),
            RECORD_NOT_FOUND_ERROR
        );
    }

    #[test]
    fn question_order_and_counts() {
        let data = initial_data();
        let questions = sorted_visible_questions(&data, "active");
        let ids: Vec<&str> = questions
            .iter()
            .map(|question| question.id.as_str())
            .collect();
        assert_eq!(
            ids,
            [
                "question-bridge",
                "question-clock",
                "question-pool",
                "question-title"
            ]
        );
        let votes: Vec<u32> = questions
            .iter()
            .map(|question| question.votes_count)
            .collect();
        assert_eq!(votes, [9, 7, 5, 3]);
        assert_eq!(questions_count_label(questions.len()), "4 вопроса");
    }

    #[test]
    fn post_and_question_votes_toggle_once_per_user() {
        let mut data = initial_data();
        // Снятие и возврат голоса Марии за пост: 6 → 5 → 6.
        assert!(has_post_vote(&data, "maria", "post-maria-root"));
        assert!(!toggle_post_vote(&mut data, "maria", "active", "post-maria-root").unwrap());
        let post = data
            .posts
            .iter()
            .find(|post| post.id == "post-maria-root")
            .unwrap();
        assert_eq!(post.votes_count, 5);
        assert!(!has_post_vote(&data, "maria", "post-maria-root"));
        assert!(toggle_post_vote(&mut data, "maria", "active", "post-maria-root").unwrap());
        let post = data
            .posts
            .iter()
            .find(|post| post.id == "post-maria-root")
            .unwrap();
        assert_eq!(post.votes_count, 6);
        let vote = data
            .post_votes
            .iter()
            .find(|vote| vote.post_id == "post-maria-root" && vote.user_id == "maria")
            .unwrap();
        assert_eq!(vote.created_at, DEMO_NOW);
        // Один голос на пользователя, чужой голос не дублируется.
        assert!(!toggle_post_vote(&mut data, "maria", "active", "post-maria-root").unwrap());
        assert_eq!(
            data.post_votes
                .iter()
                .filter(|vote| vote.post_id == "post-maria-root" && vote.user_id == "maria")
                .count(),
            0
        );
        // Голос за пост без голоса 2 → 3 → 2.
        let before = data
            .posts
            .iter()
            .find(|post| post.id == "post-pavel-host-reply-1")
            .unwrap()
            .votes_count;
        assert!(toggle_post_vote(&mut data, "maria", "active", "post-pavel-host-reply-1").unwrap());
        assert_eq!(
            data.posts
                .iter()
                .find(|post| post.id == "post-pavel-host-reply-1")
                .unwrap()
                .votes_count,
            before + 1
        );
        assert!(
            !toggle_post_vote(&mut data, "maria", "active", "post-pavel-host-reply-1").unwrap()
        );
        assert_eq!(
            data.posts
                .iter()
                .find(|post| post.id == "post-pavel-host-reply-1")
                .unwrap()
                .votes_count,
            before
        );
        // Счётчик не уходит ниже нуля.
        let zero = data
            .posts
            .iter_mut()
            .find(|post| post.id == "post-host-root")
            .unwrap();
        zero.votes_count = 0;
        data.post_votes.push(PostVote {
            post_id: "post-host-root".to_string(),
            user_id: "maria".to_string(),
            created_at: DEMO_NOW.to_string(),
        });
        assert!(!toggle_post_vote(&mut data, "maria", "active", "post-host-root").unwrap());
        assert_eq!(
            data.posts
                .iter()
                .find(|post| post.id == "post-host-root")
                .unwrap()
                .votes_count,
            0
        );

        // Вопрос: 9 → 8 → 9.
        assert!(!toggle_question_vote(&mut data, "maria", "active", "question-bridge").unwrap());
        assert_eq!(
            data.questions
                .iter()
                .find(|question| question.id == "question-bridge")
                .unwrap()
                .votes_count,
            8
        );
        assert!(!data
            .question_votes
            .iter()
            .any(|vote| vote.question_id == "question-bridge" && vote.user_id == "maria"));
        assert!(toggle_question_vote(&mut data, "maria", "active", "question-bridge").unwrap());
        assert_eq!(
            data.questions
                .iter()
                .find(|question| question.id == "question-bridge")
                .unwrap()
                .votes_count,
            9
        );
        let vote = data
            .question_votes
            .iter()
            .find(|vote| vote.question_id == "question-bridge" && vote.user_id == "maria")
            .unwrap();
        assert_eq!(vote.created_at, DEMO_NOW);
        // 7 → 8 и сортировка не меняет верх.
        assert!(toggle_question_vote(&mut data, "maria", "active", "question-clock").unwrap());
        assert_eq!(
            data.questions
                .iter()
                .find(|question| question.id == "question-clock")
                .unwrap()
                .votes_count,
            8
        );
        let ids: Vec<String> = sorted_visible_questions(&data, "active")
            .into_iter()
            .map(|question| question.id)
            .collect();
        assert_eq!(
            ids,
            [
                "question-bridge",
                "question-clock",
                "question-pool",
                "question-title"
            ]
        );

        // Неизвестные записи отклоняются.
        assert_eq!(
            toggle_post_vote(&mut data, "maria", "active", "nope").unwrap_err(),
            RECORD_NOT_FOUND_ERROR
        );
        assert_eq!(
            toggle_question_vote(&mut data, "maria", "active", "nope").unwrap_err(),
            RECORD_NOT_FOUND_ERROR
        );
        // Архив, неизвестный показ и показ без отметки отклоняют голоса и записи.
        assert_eq!(
            toggle_post_vote(&mut data, "maria", "seven", "post-maria-root").unwrap_err(),
            ACTION_FORBIDDEN_ERROR
        );
        assert_eq!(
            toggle_question_vote(&mut data, "maria", "seven", "question-bridge").unwrap_err(),
            ACTION_FORBIDDEN_ERROR
        );
        assert_eq!(
            create_post(&mut data, "maria", "seven", "text").unwrap_err(),
            ACTION_FORBIDDEN_ERROR
        );
        assert_eq!(
            create_question(&mut data, "maria", "seven", "text").unwrap_err(),
            ACTION_FORBIDDEN_ERROR
        );
        assert_eq!(
            create_post(&mut data, "maria", "nope", "text").unwrap_err(),
            ACTION_FORBIDDEN_ERROR
        );
        data.club_watches
            .retain(|watch| !(watch.screening_id == "active" && watch.user_id == "maria"));
        assert_eq!(
            toggle_post_vote(&mut data, "maria", "active", "post-maria-root").unwrap_err(),
            ACTION_FORBIDDEN_ERROR
        );
        assert_eq!(
            create_reply(&mut data, "maria", "active", "post-maria-root", "text").unwrap_err(),
            ACTION_FORBIDDEN_ERROR
        );
    }

    #[test]
    fn creates_post_reply_and_question_with_validation() {
        let mut data = initial_data();
        let before_posts = data.posts.len();
        assert_eq!(
            create_post(&mut data, "maria", "active", "   ").unwrap_err(),
            TEXT_EMPTY_ERROR
        );
        let too_long = "я".repeat(MAX_SCREENING_TEXT_LEN + 1);
        assert_eq!(
            create_post(&mut data, "maria", "active", &too_long).unwrap_err(),
            TEXT_TOO_LONG_ERROR
        );
        assert_eq!(data.posts.len(), before_posts);
        // Ровно 2000 символов допустимы, текст обрезается по краям.
        let max_text = format!("  {}  ", "я".repeat(MAX_SCREENING_TEXT_LEN));
        let post_id = create_post(&mut data, "maria", "active", &max_text).unwrap();
        let post = data.posts.iter().find(|post| post.id == post_id).unwrap();
        assert_eq!(post.body.chars().count(), MAX_SCREENING_TEXT_LEN);
        assert_eq!(post.created_at, DEMO_NOW);
        assert_eq!(post.votes_count, 0);
        assert_eq!(post.parent_id, None);
        assert_eq!(post.depth, 0);
        assert_eq!(post.user_id, "maria");
        assert_eq!(post.screening_id, "active");
        assert_eq!(post.deleted_at, None);
        assert_eq!(visible_posts_count(&data, "active"), 13);

        // Уникальные id при повторном создании.
        let second_id = create_post(&mut data, "maria", "active", "второй пост").unwrap();
        assert_ne!(post_id, second_id);
        assert_eq!(visible_posts_count(&data, "active"), 14);
        let roots = ordinary_root_posts(&data, "active", "curator");
        // Новый пост с DEMO_NOW идёт первым среди корней.
        assert_eq!(roots[0].id, post_id);
        assert_eq!(roots[1].id, second_id);

        // Вопрос: ошибки, trim, уникальный id, сортировка и счётчик.
        let before_questions = data.questions.len();
        assert_eq!(
            create_question(&mut data, "maria", "active", " \n\t ").unwrap_err(),
            TEXT_EMPTY_ERROR
        );
        let too_long_question = "в".repeat(MAX_SCREENING_TEXT_LEN + 1);
        assert_eq!(
            create_question(&mut data, "maria", "active", &too_long_question).unwrap_err(),
            TEXT_TOO_LONG_ERROR
        );
        assert_eq!(data.questions.len(), before_questions);
        let question_id =
            create_question(&mut data, "maria", "active", "  Новый вопрос?  ").unwrap();
        let question = data
            .questions
            .iter()
            .find(|question| question.id == question_id)
            .unwrap();
        assert_eq!(question.body, "Новый вопрос?");
        assert_eq!(question.created_at, DEMO_NOW);
        assert_eq!(question.votes_count, 0);
        assert_eq!(question.deleted_at, None);
        assert_eq!(question.user_id, "maria");
        assert_eq!(visible_questions_count(&data, "active"), 5);
        let sorted = sorted_visible_questions(&data, "active");
        assert_eq!(sorted.last().unwrap().id, question_id);
        // Голос за свой новый вопрос ставится сразу.
        assert!(toggle_question_vote(&mut data, "maria", "active", &question_id).unwrap());
        let voted = data
            .questions
            .iter()
            .find(|question| question.id == question_id)
            .unwrap();
        assert_eq!(voted.votes_count, 1);
        let sorted = sorted_visible_questions(&data, "active");
        let votes: Vec<u32> = sorted.iter().map(|question| question.votes_count).collect();
        assert!(votes.windows(2).all(|pair| pair[0] >= pair[1]));
    }

    #[test]
    fn store_persists_votes_posts_drafts_and_resets_them() {
        untrack(|| {
            let storage = Arc::new(MemoryStorage::default());
            let store = DemoStore::with_storage(storage.clone());
            // Голос за пост и вопрос сохраняются.
            assert_eq!(
                store.toggle_post_vote("active", "post-maria-root"),
                Ok(false)
            );
            assert_eq!(
                store.toggle_question_vote("active", "question-clock"),
                Ok(true)
            );
            let post_id = store.create_post("active", "  пост из магазина  ").unwrap();
            let reply_id = store
                .create_reply("active", &post_id, "  ответ из магазина  ")
                .unwrap();
            let question_id = store
                .create_question("active", "  вопрос из магазина  ")
                .unwrap();
            // Ошибки валидации и прав.
            assert_eq!(store.create_post("active", "  "), Err(TEXT_EMPTY_ERROR));
            assert_eq!(
                store.create_question("active", &"в".repeat(2001)),
                Err(TEXT_TOO_LONG_ERROR)
            );
            assert_eq!(
                store.create_post("seven", "нельзя"),
                Err(ACTION_FORBIDDEN_ERROR)
            );
            assert_eq!(
                store.toggle_post_vote("active", "post-deleted"),
                Err(RECORD_NOT_FOUND_ERROR)
            );

            // Черновики сохраняются при вводе.
            store.set_post_draft("черновик поста");
            store.set_question_draft("черновик вопроса");
            store.set_reply_draft(&post_id, "черновик ответа");
            assert!(storage.get(crate::store::SCREENING_DRAFTS_KEY).is_some());
            // Старый ключ состояния не содержит черновиков и остаётся валидным.
            let raw_state = storage.get(STORAGE_KEY).unwrap();
            let reparsed = crate::store::parse_state(&raw_state).unwrap();
            assert_eq!(reparsed.version, crate::store::STATE_VERSION);

            let reloaded = DemoStore::with_storage(storage.clone());
            let data = reloaded.data();
            assert!(!has_post_vote(&data, "maria", "post-maria-root"));
            assert!(has_question_vote(&data, "maria", "question-clock"));
            assert_eq!(
                data.posts
                    .iter()
                    .find(|post| post.id == post_id)
                    .unwrap()
                    .body,
                "пост из магазина"
            );
            assert_eq!(
                data.posts
                    .iter()
                    .find(|post| post.id == reply_id)
                    .unwrap()
                    .parent_id
                    .as_deref(),
                Some(post_id.as_str())
            );
            assert_eq!(
                data.questions
                    .iter()
                    .find(|question| question.id == question_id)
                    .unwrap()
                    .body,
                "вопрос из магазина"
            );
            let drafts = reloaded.screening_drafts();
            assert_eq!(drafts.post, "черновик поста");
            assert_eq!(drafts.question, "черновик вопроса");
            let reply = drafts.reply.unwrap();
            assert_eq!(reply.target_id, post_id);
            assert_eq!(reply.text, "черновик ответа");

            // Сброс очищает и данные, и черновики.
            reloaded.reset();
            let after_reset = DemoStore::with_storage(storage);
            assert_eq!(after_reset.screening_drafts(), ScreeningDrafts::default());
            assert_eq!(after_reset.data(), initial_data());
        });
    }
}
