//! Экран S-09 «Показ» `/club/<slug>/screenings/<id>`.

use leptos::prelude::*;
use leptos_router::hooks::use_location;

use crate::demo::{ClubMaterial, ClubScreening, DemoData, Post, Question};
use crate::host_page::{AvatarPhoto, NavLink};
use crate::params::query_param;
use crate::routes::Page;
use crate::screening::{
    discuss_href, feed_material_link_label, feed_materials, find_screening, is_archive,
    is_screening_watched, main_material, main_material_link_label, material_has_url,
    screening_deadline_text, ScreeningError, ScreeningTab,
};
use crate::screening_discussion::{
    direct_replies, has_post_vote, has_question_vote, ordinary_root_posts, posts_count_label,
    questions_count_label, reply_collapse, reply_target_exists, reply_target_name, root_post_id,
    screening_datetime_label, select_root_material, sorted_visible_questions, user_display_name,
    user_initial, visible_posts_count,
};
use crate::store::DemoStore;

fn not_found_view(club_slug: &str, error: ScreeningError) -> AnyView {
    let (text, label, href) = match error {
        ScreeningError::ClubNotFound => (
            "Клуб не найден в картотеке.",
            "В картотеку",
            "/films".to_string(),
        ),
        ScreeningError::ScreeningNotFound => (
            "Возможно, ссылка устарела или показ перенесли в другой клуб.",
            "К клубу",
            format!("/club/{club_slug}"),
        ),
    };
    view! {
        <div class="empty-state">
            <p class="empty-state__title">"Показ не найден"</p>
            <p class="empty-state__text">{text}</p>
            <NavLink href=href class="btn btn--line">{label}</NavLink>
        </div>
    }
    .into_any()
}

fn check_icon() -> impl IntoView {
    view! {
        <svg viewBox="0 0 16 16" aria-hidden="true">
            <path
                d="M6.2 11.4 3.4 8.6l-1.2 1.2 4 4 7.6-7.6-1.2-1.2-6.4 6.4Z"
                fill="currentColor"
            />
        </svg>
    }
}

fn pin_icon() -> impl IntoView {
    view! {
        <span class="host-post__pin" role="img" aria-label="Закреплено" title="Закреплено">
            <svg viewBox="0 0 24 24" aria-hidden="true">
                <path
                    d="M16 9V4h1c.55 0 1-.45 1-1s-.45-1-1-1H7c-.55 0-1 .45-1 1s.45 1 1 1h1v5c0 1.66-1.34 3-3 3v2h5.97v7l1 1 1-1v-7H19v-2c-1.66 0-3-1.34-3-3Z"
                    fill="currentColor"
                />
            </svg>
        </span>
    }
}

#[component]
fn ScreeningPoster(#[prop(into)] url: String, #[prop(into)] title: String) -> impl IntoView {
    let failed = RwSignal::new(false);
    let alt = format!("Постер фильма «{title}»");
    move || {
        if failed.get() || url.trim().is_empty() {
            view! {
                <figure class="hero-card__poster poster-fallback" aria-hidden="true"></figure>
            }
            .into_any()
        } else {
            let src = url.clone();
            let alt = alt.clone();
            view! {
                <figure class="hero-card__poster">
                    <img src=src alt=alt on:error=move |_| failed.set(true)/>
                </figure>
            }
            .into_any()
        }
    }
}

fn main_material_view(material: &ClubMaterial) -> AnyView {
    let url = material
        .url
        .as_deref()
        .filter(|value| !value.trim().is_empty())
        .map(str::to_string);
    let label = main_material_link_label(material.kind, url.as_deref());
    let link = url.map(|href| {
        view! {
            <a class="btn btn--primary btn--block main-material__btn" href=href>{label}</a>
        }
    });
    view! {
        <article class="auth-card main-material" aria-labelledby="main-material-title">
            <h2 class="main-material__title" id="main-material-title">
                {material.title.clone()}
            </h2>
            <p class="main-material__text">{material.body.clone()}</p>
            {link}
        </article>
    }
    .into_any()
}

fn host_post_view(material: &ClubMaterial, slug: &str, screening_id: &str) -> AnyView {
    let pinned = material.is_pinned;
    let title = material.title.clone();
    let body = material.body.clone();
    let more = material
        .url
        .as_deref()
        .filter(|value| !value.trim().is_empty() && material_has_url(material))
        .map(|href| {
            let label = feed_material_link_label(material.kind);
            view! {
                <a class="host-post__more" href=href.to_string()>{label}</a>
            }
        });
    let discuss = discuss_href(slug, screening_id, &material.id);
    view! {
        <article class="host-post" class:host-post--pinned=pinned>
            {pinned.then(pin_icon)}
            <h3 class="host-post__title">{title}</h3>
            <p class="host-post__text">{body}</p>
            <div class="host-post__actions">
                {more}
                <NavLink href=discuss class="btn btn--line btn--sm">"Обсудить"</NavLink>
            </div>
        </article>
    }
    .into_any()
}

fn host_content(data: &DemoData, slug: &str, screening_id: &str) -> AnyView {
    let main = main_material(data, screening_id);
    let feed = feed_materials(data, screening_id);
    if main.is_none() && feed.is_empty() {
        return view! {
            <div class="empty-state">
                <p class="empty-state__title">"Ведущий пока ничего не публиковал"</p>
                <p class="empty-state__text">
                    "Здесь появятся его посты и ссылки на материалы и мероприятия, которые помогут понять контекст показа."
                </p>
            </div>
        }
        .into_any();
    }
    let main_view = main.map(main_material_view);
    let feed_view = (!feed.is_empty()).then(|| {
        view! {
            <div class="host-feed">
                {feed
                    .into_iter()
                    .map(|material| host_post_view(material, slug, screening_id))
                    .collect_view()}
            </div>
        }
    });
    view! {
        <>
            {main_view}
            {feed_view}
        </>
    }
    .into_any()
}

fn archive_notice() -> impl IntoView {
    view! {
        <div class="notice">
            <span class="notice__label">"Показ в архиве"</span>
            <p class="notice__text">
                "Новые посты, ответы и голоса закрыты. Обсуждение и вопросы остаются для чтения."
            </p>
        </div>
    }
}

#[derive(Clone)]
struct ScreeningCtx {
    store: DemoStore,
    slug: String,
    screening_id: String,
    host_id: String,
    requested_post: Option<String>,
    archived: bool,
    writable: bool,
    post_open: RwSignal<bool>,
    post_error: RwSignal<Option<&'static str>>,
    question_open: RwSignal<bool>,
    question_error: RwSignal<Option<&'static str>>,
    reply_target: RwSignal<Option<String>>,
    reply_error: RwSignal<Option<&'static str>>,
    expanded: RwSignal<Vec<String>>,
}

fn voice_icon() -> impl IntoView {
    view! {
        <svg viewBox="0 0 12 12" aria-hidden="true">
            <path d="M6 2 11 10H1L6 2Z" fill="currentColor"/>
        </svg>
    }
}

fn voice_count_span(votes: u32) -> AnyView {
    let label = format!("Голосов: {votes}");
    view! {
        <span class="voice-count" aria-label=label>
            {voice_icon()}
            {" "}
            {votes}
        </span>
    }
    .into_any()
}

fn voice_button(
    votes: u32,
    voted: bool,
    onclick: impl Fn(web_sys::MouseEvent) + 'static,
) -> AnyView {
    let class = if voted {
        "voice-btn is-voted"
    } else {
        "voice-btn"
    };
    let pressed = if voted { "true" } else { "false" };
    let label = if voted {
        format!("Вы проголосовали, голосов: {votes}")
    } else {
        format!("Голосовать, голосов: {votes}")
    };
    view! {
        <button
            class=class
            type="button"
            aria-pressed=pressed
            aria-label=label
            on:click=onclick
        >
            {voice_icon()}
            <b>{votes}</b>
        </button>
    }
    .into_any()
}

fn post_voice_action(ctx: &ScreeningCtx, data: &DemoData, post: &Post) -> AnyView {
    if ctx.archived {
        return voice_count_span(post.votes_count);
    }
    let voted = has_post_vote(data, ctx.store.current_user_id(), &post.id);
    let store = ctx.store.clone();
    let screening_id = ctx.screening_id.clone();
    let post_id = post.id.clone();
    voice_button(post.votes_count, voted, move |_| {
        let _ = store.toggle_post_vote(&screening_id, &post_id);
    })
}

fn question_voice_action(ctx: &ScreeningCtx, data: &DemoData, question: &Question) -> AnyView {
    if ctx.archived {
        return voice_count_span(question.votes_count);
    }
    let voted = has_question_vote(data, ctx.store.current_user_id(), &question.id);
    let store = ctx.store.clone();
    let screening_id = ctx.screening_id.clone();
    let question_id = question.id.clone();
    voice_button(question.votes_count, voted, move |_| {
        let _ = store.toggle_question_vote(&screening_id, &question_id);
    })
}

fn reply_button(ctx: &ScreeningCtx, target_id: &str) -> AnyView {
    let target = ctx.reply_target;
    let error = ctx.reply_error;
    let store = ctx.store.clone();
    let id = target_id.to_string();
    view! {
        <button
            class="text-action"
            type="button"
            on:click=move |_| {
                if target.get_untracked().as_deref() != Some(id.as_str()) {
                    store.clear_reply_draft();
                }
                target.set(Some(id.clone()));
                error.set(None);
            }
        >
            "Ответить"
        </button>
    }
    .into_any()
}

fn reply_form_view(ctx: &ScreeningCtx, data: &DemoData, target_id: &str) -> AnyView {
    let name = reply_target_name(data, target_id);
    let placeholder = format!("Ответить {name}…");
    let store_value = ctx.store.clone();
    let target_value = target_id.to_string();
    let value = move || {
        store_value
            .screening_drafts()
            .reply
            .filter(|draft| draft.target_id == target_value)
            .map(|draft| draft.text)
            .unwrap_or_default()
    };
    let store_input = ctx.store.clone();
    let target_input = target_id.to_string();
    let error_input = ctx.reply_error;
    let store_submit = ctx.store.clone();
    let screening_submit = ctx.screening_id.clone();
    let target_submit = target_id.to_string();
    let target_signal = ctx.reply_target;
    let error_submit = ctx.reply_error;
    let expanded_submit = ctx.expanded;
    let submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let text = store_submit
            .screening_drafts()
            .reply
            .filter(|draft| draft.target_id == target_submit)
            .map(|draft| draft.text)
            .unwrap_or_default();
        match store_submit.create_reply(&screening_submit, &target_submit, &text) {
            Ok(id) => {
                let created_parent = store_submit
                    .data()
                    .posts
                    .iter()
                    .find(|post| post.id == id)
                    .and_then(|post| post.parent_id.clone());
                if let Some(parent) = created_parent {
                    let mut branches = expanded_submit.get_untracked();
                    if !branches.contains(&parent) {
                        branches.push(parent);
                        expanded_submit.set(branches);
                    }
                }
                store_submit.clear_reply_draft();
                target_signal.set(None);
                error_submit.set(None);
            }
            Err(message) => error_submit.set(Some(message)),
        }
    };
    let store_cancel = ctx.store.clone();
    let target_cancel = ctx.reply_target;
    let error_cancel = ctx.reply_error;
    let cancel = move |_| {
        store_cancel.clear_reply_draft();
        target_cancel.set(None);
        error_cancel.set(None);
    };
    let error_id = "reply-error";
    let error_flag = ctx.reply_error;
    view! {
        <form class="reply-form" on:submit=submit>
            <textarea
                class=move || {
                    if error_flag.get().is_some() {
                        "input textarea is-error"
                    } else {
                        "input textarea"
                    }
                }
                id="reply-text"
                name="reply"
                rows="2"
                aria-label=placeholder.clone()
                placeholder=placeholder.clone()
                aria-invalid=move || if error_flag.get().is_some() { "true" } else { "false" }
                aria-describedby=move || if error_flag.get().is_some() { error_id } else { "" }
                prop:value=value
                on:input=move |ev| {
                    store_input.set_reply_draft(&target_input, &event_target_value(&ev));
                    if error_input.get_untracked().is_some() {
                        error_input.set(None);
                    }
                }
            ></textarea>
            {move || {
                error_flag
                    .get()
                    .map(|message| {
                        view! {
                            <p class="field-error" id="reply-error">{message}</p>
                        }
                    })
            }}
            <div class="reply-form__actions">
                <button class="btn btn--primary btn--sm" type="submit">"Отправить"</button>
                <button class="btn btn--line btn--sm" type="button" on:click=cancel>
                    "Отмена"
                </button>
            </div>
        </form>
    }
    .into_any()
}

fn render_children_block(ctx: &ScreeningCtx, data: &DemoData, parent_id: &str) -> AnyView {
    let children = direct_replies(data, &ctx.screening_id, parent_id);
    if children.is_empty() {
        return ().into_any();
    }
    let expanded_now = ctx.expanded.get().iter().any(|id| id == parent_id);
    let total = children.len();
    let (visible_count, hidden) = reply_collapse(total, expanded_now);
    let visible: Vec<Post> = children[..visible_count].to_vec();
    let items = visible
        .iter()
        .map(|post| render_post_node(ctx, data, post, true))
        .collect_view();
    let more = (hidden > 0).then(|| {
        let expanded = ctx.expanded;
        let id = parent_id.to_string();
        let label = format!("Показать ответы ({hidden})");
        view! {
            <button
                class="text-action replies-more"
                type="button"
                on:click=move |_| {
                    let mut branches = expanded.get_untracked();
                    if !branches.contains(&id) {
                        branches.push(id.clone());
                        expanded.set(branches);
                    }
                }
            >
                {label}
            </button>
        }
    });
    view! {
        <div class="replies">
            {items}
            {more}
        </div>
    }
    .into_any()
}

fn render_post_node(ctx: &ScreeningCtx, data: &DemoData, post: &Post, is_reply: bool) -> AnyView {
    if post.deleted_at.is_some() {
        let children = if post.depth < 2 {
            direct_replies(data, &ctx.screening_id, &post.id)
        } else {
            Vec::new()
        };
        let children_view =
            (!children.is_empty()).then(|| render_children_block(ctx, data, &post.id));
        return view! {
            <>
                <div class="removed-stub">"Удалено"</div>
                {children_view}
            </>
        }
        .into_any();
    }

    let is_own = post.user_id == ctx.store.current_user_id();
    let display_name = user_display_name(data, &post.user_id);
    let name_text = if is_own {
        format!("{display_name} ")
    } else {
        display_name
    };
    let initial = user_initial(&name_text);
    let date = screening_datetime_label(&post.created_at);
    let text = post.body.clone();
    let base_class = if is_reply { "post post--reply" } else { "post" };
    let voice = post_voice_action(ctx, data, post);
    let reply_action = ctx.writable.then(|| reply_button(ctx, &post.id));
    let reply_form = (ctx.writable && ctx.reply_target.get().as_deref() == Some(post.id.as_str()))
        .then(|| reply_form_view(ctx, data, &post.id));
    let children = if post.depth < 2 {
        direct_replies(data, &ctx.screening_id, &post.id)
    } else {
        Vec::new()
    };
    let children_view = (!children.is_empty()).then(|| render_children_block(ctx, data, &post.id));

    view! {
        <article class=base_class class:post--own=is_own>
            <div class="post__head">
                <span class="review__avatar" aria-hidden="true">{initial}</span>
                <span class="post__who">
                    <span class="review__name">
                        {name_text}
                        {is_own.then(|| view! { <i>"· вы"</i> })}
                    </span>
                    <span class="review__meta">{date}</span>
                </span>
            </div>
            <p class="post__text">{text}</p>
            <div class="post__actions">
                {voice}
                {reply_action}
            </div>
            {reply_form}
            {children_view}
        </article>
    }
    .into_any()
}

fn post_composer_view(ctx: &ScreeningCtx) -> AnyView {
    let store_value = ctx.store.clone();
    let value = move || store_value.screening_drafts().post;
    let error = ctx.post_error;
    let store_input = ctx.store.clone();
    let store_submit = ctx.store.clone();
    let screening_submit = ctx.screening_id.clone();
    let open_submit = ctx.post_open;
    let error_submit = ctx.post_error;
    let submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let text = store_submit.screening_drafts().post;
        match store_submit.create_post(&screening_submit, &text) {
            Ok(_) => {
                store_submit.clear_post_draft();
                error_submit.set(None);
                open_submit.set(false);
            }
            Err(message) => error_submit.set(Some(message)),
        }
    };
    let store_cancel = ctx.store.clone();
    let open_cancel = ctx.post_open;
    let error_cancel = ctx.post_error;
    let cancel = move |_| {
        store_cancel.clear_post_draft();
        open_cancel.set(false);
        error_cancel.set(None);
    };
    view! {
        <form class="composer" on:submit=submit>
            <label class="field-label" for="post-text">"Написать пост"</label>
            <textarea
                class=move || {
                    if error.get().is_some() {
                        "input textarea is-error"
                    } else {
                        "input textarea"
                    }
                }
                id="post-text"
                name="text"
                rows="4"
                placeholder="Что вы думаете о фильме?"
                aria-invalid=move || if error.get().is_some() { "true" } else { "false" }
                aria-describedby=move || if error.get().is_some() { "post-error" } else { "" }
                prop:value=value
                on:input=move |ev| {
                    store_input.set_post_draft(&event_target_value(&ev));
                    if error.get_untracked().is_some() {
                        error.set(None);
                    }
                }
            ></textarea>
            {move || {
                error
                    .get()
                    .map(|message| {
                        view! {
                            <p class="field-error" id="post-error">{message}</p>
                        }
                    })
            }}
            <div class="composer__actions">
                <button class="btn btn--primary" type="submit">"Отправить"</button>
                <button class="btn btn--line" type="button" on:click=cancel>"Отмена"</button>
            </div>
        </form>
    }
    .into_any()
}

fn question_composer_view(ctx: &ScreeningCtx) -> AnyView {
    let store_value = ctx.store.clone();
    let value = move || store_value.screening_drafts().question;
    let error = ctx.question_error;
    let store_input = ctx.store.clone();
    let store_submit = ctx.store.clone();
    let screening_submit = ctx.screening_id.clone();
    let open_submit = ctx.question_open;
    let error_submit = ctx.question_error;
    let submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let text = store_submit.screening_drafts().question;
        match store_submit.create_question(&screening_submit, &text) {
            Ok(_) => {
                store_submit.clear_question_draft();
                error_submit.set(None);
                open_submit.set(false);
            }
            Err(message) => error_submit.set(Some(message)),
        }
    };
    let store_cancel = ctx.store.clone();
    let open_cancel = ctx.question_open;
    let error_cancel = ctx.question_error;
    let cancel = move |_| {
        store_cancel.clear_question_draft();
        open_cancel.set(false);
        error_cancel.set(None);
    };
    view! {
        <form class="composer" on:submit=submit>
            <label class="field-label" for="question-text">"Задать вопрос"</label>
            <textarea
                class=move || {
                    if error.get().is_some() {
                        "input textarea is-error"
                    } else {
                        "input textarea"
                    }
                }
                id="question-text"
                name="question"
                rows="4"
                placeholder="Что хотите спросить у ведущего?"
                aria-invalid=move || if error.get().is_some() { "true" } else { "false" }
                aria-describedby=move || if error.get().is_some() { "question-error" } else { "" }
                prop:value=value
                on:input=move |ev| {
                    store_input.set_question_draft(&event_target_value(&ev));
                    if error.get_untracked().is_some() {
                        error.set(None);
                    }
                }
            ></textarea>
            <p class="composer__hint">
                "Ведущий ответит сразу на все вопросы в одном материале показа."
            </p>
            {move || {
                error
                    .get()
                    .map(|message| {
                        view! {
                            <p class="field-error" id="question-error">{message}</p>
                        }
                    })
            }}
            <div class="composer__actions">
                <button class="btn btn--primary" type="submit">"Отправить"</button>
                <button class="btn btn--line" type="button" on:click=cancel>"Отмена"</button>
            </div>
        </form>
    }
    .into_any()
}

fn root_material_view(ctx: &ScreeningCtx, data: &DemoData, material: &ClubMaterial) -> AnyView {
    let root_id = root_post_id(data, &ctx.screening_id, &ctx.host_id, material);
    let host_name = user_display_name(data, &ctx.host_id);
    let host_avatar = data
        .users
        .iter()
        .find(|user| user.id == ctx.host_id)
        .and_then(|user| user.avatar_url.clone());
    let title = material.title.clone();
    let back_href = format!(
        "/club/{}/screenings/{}?tab=feed",
        ctx.slug, ctx.screening_id
    );
    let reply_action = ctx.writable.then(|| reply_button(ctx, &root_id));
    let reply_form = (ctx.writable && ctx.reply_target.get().as_deref() == Some(root_id.as_str()))
        .then(|| reply_form_view(ctx, data, &root_id));
    let children = direct_replies(data, &ctx.screening_id, &root_id);
    let children_view = (!children.is_empty()).then(|| render_children_block(ctx, data, &root_id));
    view! {
        <article class="post thread-root" id="host-post" aria-labelledby="host-post-title">
            <div class="post__head">
                <AvatarPhoto class="post__photo" url=host_avatar name=host_name.clone()/>
                <span class="post__who">
                    <span class="review__name">
                        {host_name}
                        {" "}
                        <i>"· ведущий"</i>
                    </span>
                    <span class="review__meta">"Пост ведущего"</span>
                </span>
            </div>
            <h2 class="thread-root__title" id="host-post-title">{title}</h2>
            <div class="post__actions">
                <NavLink href=back_href class="text-action post__back">
                    "← К посту в ленте"
                </NavLink>
                {reply_action}
            </div>
            {reply_form}
            {children_view}
        </article>
    }
    .into_any()
}

fn discussion_content(ctx: &ScreeningCtx, data: &DemoData) -> AnyView {
    let count = visible_posts_count(data, &ctx.screening_id);
    let root_material =
        select_root_material(data, &ctx.screening_id, ctx.requested_post.as_deref()).cloned();
    let ordinary = ordinary_root_posts(data, &ctx.screening_id, &ctx.host_id);
    let ordinary_views: Vec<AnyView> = ordinary
        .iter()
        .map(|post| render_post_node(ctx, data, post, false))
        .collect();
    let root_view = root_material
        .as_ref()
        .map(|material| root_material_view(ctx, data, material));
    let empty = root_material.is_none() && ordinary.is_empty();
    let empty_view = empty.then(|| {
        view! {
            <div class="empty-state">
                <p class="empty-state__title">"Постов пока нет"</p>
                <p class="empty-state__text">
                    "Здесь появятся сообщения участников показа."
                </p>
            </div>
        }
    });
    let compose_button = (ctx.writable && !ctx.post_open.get()).then(|| {
        let open = ctx.post_open;
        let error = ctx.post_error;
        view! {
            <button
                class="btn btn--line btn--block screening-compose"
                type="button"
                on:click=move |_| {
                    error.set(None);
                    open.set(true);
                }
            >
                "＋ Написать пост"
            </button>
        }
    });
    let composer = (ctx.writable && ctx.post_open.get()).then(|| post_composer_view(ctx));
    view! {
        <>
            {ctx.archived.then(archive_notice)}
            {compose_button}
            {composer}
            <div class="post-list">
                <div class="post-list__head">
                    <span class="meta">"Сначала новые"</span>
                    <span class="meta">{posts_count_label(count)}</span>
                </div>
                {root_view}
                {ordinary_views}
                {empty_view}
            </div>
        </>
    }
    .into_any()
}

fn question_card(ctx: &ScreeningCtx, data: &DemoData, question: &Question) -> AnyView {
    let is_own = question.user_id == ctx.store.current_user_id();
    let display_name = user_display_name(data, &question.user_id);
    let name_text = if is_own {
        format!("{display_name} ")
    } else {
        display_name
    };
    let initial = user_initial(&name_text);
    let date = screening_datetime_label(&question.created_at);
    let text = question.body.clone();
    let voice = question_voice_action(ctx, data, question);
    view! {
        <article class="post question" class:post--own=is_own>
            <div class="post__head">
                <span class="review__avatar" aria-hidden="true">{initial}</span>
                <span class="post__who">
                    <span class="review__name">
                        {name_text}
                        {is_own.then(|| view! { <i>"· вы"</i> })}
                    </span>
                    <span class="review__meta">{date}</span>
                </span>
            </div>
            <p class="post__text">{text}</p>
            <div class="post__actions">{voice}</div>
        </article>
    }
    .into_any()
}

fn questions_content(ctx: &ScreeningCtx, data: &DemoData) -> AnyView {
    let questions = sorted_visible_questions(data, &ctx.screening_id);
    let count = questions.len();
    let cards: Vec<AnyView> = questions
        .iter()
        .map(|question| question_card(ctx, data, question))
        .collect();
    let empty_view = (count == 0).then(|| {
        view! {
            <div class="empty-state">
                <p class="empty-state__title">"Вопросов пока нет"</p>
                <p class="empty-state__text">
                    "Здесь появятся вопросы участников показа."
                </p>
            </div>
        }
    });
    let compose_button = (ctx.writable && !ctx.question_open.get()).then(|| {
        let open = ctx.question_open;
        let error = ctx.question_error;
        view! {
            <button
                class="btn btn--line btn--block screening-compose"
                type="button"
                on:click=move |_| {
                    error.set(None);
                    open.set(true);
                }
            >
                "＋ Задать вопрос"
            </button>
        }
    });
    let composer = (ctx.writable && ctx.question_open.get()).then(|| question_composer_view(ctx));
    view! {
        <>
            {ctx.archived.then(archive_notice)}
            {compose_button}
            {composer}
            <div class="post-list">
                <div class="post-list__head">
                    <span class="meta">"По числу голосов"</span>
                    <span class="meta">{questions_count_label(count)}</span>
                </div>
                {cards}
                {empty_view}
            </div>
        </>
    }
    .into_any()
}

fn closed_block_view() -> AnyView {
    view! {
        <div class="closed-block">
            <p class="closed-block__text">
                "Обсуждение откроется после входа и добавления показа к себе"
            </p>
        </div>
    }
    .into_any()
}

fn screening_view(
    ctx: ScreeningCtx,
    screening: ClubScreening,
    film_title: String,
    poster_url: String,
    tab: RwSignal<ScreeningTab>,
) -> AnyView {
    let archived = ctx.archived;
    let data = ctx.store.data();
    let watched =
        archived || is_screening_watched(&data, ctx.store.current_user_id(), &screening.id);
    let deadline = screening_deadline_text(&screening);
    let count = screening.watchers_count;

    let foot = if archived || watched {
        view! {
            <button class="btn btn--secondary btn--sm is-on" type="button" aria-pressed="true">
                {check_icon()}
                {format!(" Добавлено · {count}")}
            </button>
        }
        .into_any()
    } else {
        let store_click = ctx.store.clone();
        let screening_id = screening.id.clone();
        let onclick = move |_| {
            store_click.add_screening_watch(&screening_id);
        };
        view! {
            <button
                class="btn btn--line btn--sm"
                type="button"
                aria-pressed="false"
                on:click=onclick
            >
                {format!("Добавить к себе · {count}")}
            </button>
        }
        .into_any()
    };

    let locked = !archived && !watched;
    let content = if locked {
        closed_block_view()
    } else {
        match tab.get() {
            ScreeningTab::Host => host_content(&data, &ctx.slug, &screening.id),
            ScreeningTab::Discussion => discussion_content(&ctx, &data),
            ScreeningTab::Questions => questions_content(&ctx, &data),
        }
    };

    let tabs = [
        ScreeningTab::Host,
        ScreeningTab::Discussion,
        ScreeningTab::Questions,
    ];
    let tabs_view = tabs
        .into_iter()
        .map(|item| {
            let active = tab.get() == item;
            view! {
                <button
                    class="tabs__btn"
                    class:is-active=active
                    type="button"
                    role="tab"
                    aria-selected=if active { "true" } else { "false" }
                    aria-current=if active { Some("page") } else { None }
                    on:click=move |_| tab.set(item)
                >
                    {item.label()}
                </button>
            }
        })
        .collect_view();

    view! {
        <section class="hero-card screening-hero" aria-labelledby="screening-title">
            <span class="hero-card__band" aria-hidden="true"></span>
            {archived.then(|| {
                view! {
                    <div class="hero-card__top">
                        <span class="hero-card__eyebrow">"Архив показа"</span>
                        <span class="status-chip">"Архив"</span>
                    </div>
                }
            })}
            <div class="hero-card__layout">
                <div>
                    <h2 class="hero-card__title" id="screening-title">{film_title.clone()}</h2>
                    <p class="hero-card__lead">{screening.host_note.clone()}</p>
                </div>
                <div class="screening-hero__poster-col">
                    <span class="deadline">{deadline}</span>
                    <ScreeningPoster url=poster_url title=film_title/>
                </div>
            </div>
            <div class="hero-card__foot screening-hero__foot">{foot}</div>
        </section>
        <nav class="tabs" role="tablist" aria-label="Разделы показа">
            {tabs_view}
        </nav>
        {content}
    }
    .into_any()
}

/// Показ S-09 `/club/<slug>/screenings/<id>`.
#[component]
pub fn ScreeningPage() -> impl IntoView {
    let store = expect_context::<DemoStore>();
    let location = use_location();
    let pathname = location.pathname;
    let search = location.search;
    let tab = RwSignal::new(ScreeningTab::Host);
    let post_open = RwSignal::new(false);
    let post_error = RwSignal::new(None::<&'static str>);
    let question_open = RwSignal::new(false);
    let question_error = RwSignal::new(None::<&'static str>);
    let reply_target = RwSignal::new(None::<String>);
    let reply_error = RwSignal::new(None::<&'static str>);
    let expanded = RwSignal::new(Vec::<String>::new());

    Effect::new(move |_| {
        let _ = pathname.get();
        tab.set(ScreeningTab::from_query(&search.get()));
    });

    let store_restore = store.clone();
    Effect::new(move |_| {
        let current = pathname.get();
        let _ = search.get();
        let data = store_restore.data();
        let (slug, id) = match Page::from_path(&current) {
            Page::Screening { slug, id } => (slug, id),
            _ => return,
        };
        let Ok((_club, screening)) = find_screening(&data, &slug, &id) else {
            return;
        };
        let archived = is_archive(screening);
        let watched =
            archived || is_screening_watched(&data, store_restore.current_user_id(), &screening.id);
        let writable = !archived && watched;
        let drafts = store_restore.screening_drafts();
        let current_tab = tab.get();
        if current_tab == ScreeningTab::Discussion && !drafts.post.is_empty() {
            post_open.set(true);
        }
        if current_tab == ScreeningTab::Questions && !drafts.question.is_empty() {
            question_open.set(true);
        }
        if current_tab == ScreeningTab::Discussion
            && writable
            && reply_target.get_untracked().is_none()
        {
            if let Some(draft) = &drafts.reply {
                if !draft.text.is_empty()
                    && reply_target_exists(&data, &screening.id, &draft.target_id)
                {
                    reply_target.set(Some(draft.target_id.clone()));
                }
            }
        }
    });

    view! {
        <main class="wrap main">
            {move || {
                let current = pathname.get();
                let query = search.get();
                let (slug, id) = match Page::from_path(&current) {
                    Page::Screening { slug, id } => (slug, id),
                    _ => (String::new(), String::new()),
                };
                let data = store.data();
                match find_screening(&data, &slug, &id) {
                    Err(error) => not_found_view(&slug, error),
                    Ok((club, screening)) => {
                        let film = data
                            .films
                            .iter()
                            .find(|film| film.id == screening.film_id);
                        let title = film
                            .map(|film| film.title_ru.clone())
                            .unwrap_or_default();
                        let poster_url = film
                            .map(|film| film.poster_url.clone())
                            .unwrap_or_default();
                        let archived = is_archive(screening);
                        let watched = archived
                            || is_screening_watched(
                                &data,
                                store.current_user_id(),
                                &screening.id,
                            );
                        let writable = !archived && watched;
                        let ctx = ScreeningCtx {
                            store: store.clone(),
                            slug: club.slug.clone(),
                            screening_id: screening.id.clone(),
                            host_id: club.host_id.clone(),
                            requested_post: query_param(&query, "post"),
                            archived,
                            writable,
                            post_open,
                            post_error,
                            question_open,
                            question_error,
                            reply_target,
                            reply_error,
                            expanded,
                        };
                        screening_view(
                            ctx,
                            screening.clone(),
                            title,
                            poster_url,
                            tab,
                        )
                    }
                }
            }}
        </main>
    }
}
