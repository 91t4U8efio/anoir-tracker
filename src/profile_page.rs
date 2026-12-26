//! Экраны S-31 «Профиль» `/profile` и S-21 «Настройки» `/settings`.

use leptos::ev;
use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

use crate::host_page::NavLink;
use crate::profile::{
    avatar_letter, is_photo_avatar, profile_bio, profile_meta, subscription_label, support_context,
    validate_avatar_file, validate_bio, validate_email, validate_name, ProfileUpdate,
    AVATAR_TYPE_ERROR, SUPPORT_TOPIC,
};
use crate::store::{DemoStore, CURRENT_USER_ID};

const AVATAR_TYPE_ACCEPT: &str = "image/jpeg,image/png";

/// Общая заглушка поддержки для `/profile` и `/settings`.
#[component]
fn SupportSheet(open: RwSignal<bool>) -> impl IntoView {
    let escape_handle = window_event_listener(ev::keydown, move |ev| {
        if ev.key() == "Escape" {
            open.set(false);
        }
    });
    on_cleanup(move || escape_handle.remove());

    let context = support_context(CURRENT_USER_ID);
    let lines: Vec<String> = context.lines().map(str::to_string).collect();

    view! {
        {move || {
            if !open.get() {
                return None;
            }
            let text = lines
                .iter()
                .enumerate()
                .map(|(index, line)| {
                    let line = line.clone();
                    if index == 0 {
                        view! { {line} }.into_any()
                    } else {
                        view! { <br/> {line} }.into_any()
                    }
                })
                .collect_view();
            Some(view! {
                <div class="sheet-scrim" on:click=move |_| open.set(false)>
                    <section
                        class="sheet"
                        role="dialog"
                        aria-modal="true"
                        aria-labelledby="support-title"
                        on:click=|ev: web_sys::MouseEvent| ev.stop_propagation()
                    >
                        <div class="sheet__grip" aria-hidden="true"></div>
                        <div class="sheet__head">
                            <h2 class="sheet__title" id="support-title">
                                {SUPPORT_TOPIC}
                            </h2>
                            <button
                                class="sheet__close"
                                type="button"
                                aria-label="Закрыть"
                                on:click=move |_| open.set(false)
                            >
                                "×"
                            </button>
                        </div>
                        <p class="page-lead">
                            "В демо Telegram-бот не подключён. Готовый текст обращения:"
                        </p>
                        <div class="notice">
                            <span class="notice__label">"Текст обращения"</span>
                            <p class="notice__text">{text}</p>
                        </div>
                        <div class="sheet__actions">
                            <button
                                class="btn btn--line btn--block"
                                type="button"
                                on:click=move |_| open.set(false)
                            >
                                "Закрыть"
                            </button>
                        </div>
                    </section>
                </div>
            })
        }}
    }
}

/// Страница профиля S-31 `/profile`.
#[component]
pub fn ProfilePage() -> impl IntoView {
    let store = expect_context::<DemoStore>();
    let support_open = RwSignal::new(false);

    view! {
        <main class="wrap main">
            <div class="page-head">
                <h1>"Профиль"</h1>
            </div>

            {move || {
                let user = store.current_user();
                let username = user
                    .as_ref()
                    .map(|user| user.username.clone())
                    .unwrap_or_default();
                let display_name = user
                    .as_ref()
                    .map(|user| user.display_name.clone())
                    .unwrap_or_default();
                let bio = user
                    .as_ref()
                    .map(|user| user.bio.clone())
                    .unwrap_or_default();
                let avatar_url = user.as_ref().and_then(|user| user.avatar_url.clone());
                let subscription = user.as_ref().and_then(|user| user.subscription.clone());
                let meta = profile_meta(&username, store.watched().len());
                let bio_label = profile_bio(&bio);
                let subscription_text = subscription_label(subscription.as_ref());
                let avatar = if is_photo_avatar(avatar_url.as_deref()) {
                    view! {
                        <img
                            class="profile-hero__avatar"
                            src=avatar_url.unwrap_or_default()
                            alt="Фото профиля"
                        />
                    }
                    .into_any()
                } else {
                    view! {
                        <span class="profile-hero__avatar" aria-hidden="true">
                            {avatar_letter(&display_name)}
                        </span>
                    }
                    .into_any()
                };

                view! {
                    <section class="auth-card profile-hero" aria-labelledby="profile-name">
                        <div class="profile-hero__top">
                            <span class="auth-card__eyebrow">"Мой профиль"</span>
                        </div>
                        <div class="profile-hero__person">
                            {avatar}
                            <div class="profile-hero__who">
                                <h2 class="profile-hero__name" id="profile-name">
                                    {display_name}
                                </h2>
                                <span class="profile-hero__meta">{meta}</span>
                            </div>
                        </div>
                        <p class="profile-hero__bio">{bio_label}</p>
                    </section>

                    <div class="list-card">
                        <NavLink href="/demo" class="list-row">
                            <span class="list-row__body">
                                <span class="list-row__title">"Моя подписка"</span>
                                <span class="list-row__meta">{subscription_text}</span>
                            </span>
                            <span class="list-row__go" aria-hidden="true">"→"</span>
                        </NavLink>
                        <NavLink href="/settings" class="list-row">
                            <span class="list-row__body">
                                <span class="list-row__title">"Настройки"</span>
                                <span class="list-row__meta">
                                    "Профиль, уведомления, поддержка"
                                </span>
                            </span>
                            <span class="list-row__go" aria-hidden="true">"→"</span>
                        </NavLink>
                        <button
                            class="list-row"
                            type="button"
                            on:click=move |_| support_open.set(true)
                        >
                            <span class="list-row__body">
                                <span class="list-row__title">"Поддержка"</span>
                                <span class="list-row__meta">"Написать в Telegram-бот"</span>
                            </span>
                            <span class="list-row__go" aria-hidden="true">"→"</span>
                        </button>
                    </div>
                }
            }}
        </main>
        <SupportSheet open=support_open/>
    }
}

/// Страница настроек S-21 `/settings`.
#[component]
pub fn SettingsPage() -> impl IntoView {
    let store = expect_context::<DemoStore>();
    let initial_user = store.current_user();
    let saved_name = initial_user
        .as_ref()
        .map(|user| user.display_name.clone())
        .unwrap_or_default();
    let initial_avatar_url = initial_user
        .as_ref()
        .and_then(|user| user.avatar_url.clone());
    let initial_photo = initial_avatar_url
        .clone()
        .filter(|url| is_photo_avatar(Some(url)));

    let name = RwSignal::new(saved_name.clone());
    let bio = RwSignal::new(
        initial_user
            .as_ref()
            .map(|user| user.bio.clone())
            .unwrap_or_default(),
    );
    let email = RwSignal::new(
        initial_user
            .as_ref()
            .and_then(|user| user.email.clone())
            .unwrap_or_default(),
    );
    let notifications = RwSignal::new(
        initial_user
            .as_ref()
            .map(|user| user.notification_settings)
            .unwrap_or_default(),
    );

    let name_error = RwSignal::new(None::<&'static str>);
    let bio_error = RwSignal::new(None::<&'static str>);
    let email_error = RwSignal::new(None::<&'static str>);
    let avatar_error = RwSignal::new(None::<&'static str>);
    let selected_avatar = RwSignal::new(None::<String>);
    let preview_url = RwSignal::new(initial_photo);
    let saved = RwSignal::new(false);
    let support_open = RwSignal::new(false);

    let pick_file = move |_| {
        if let Some(input) = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.get_element_by_id("settings-avatar-input"))
            .and_then(|element| element.dyn_into::<web_sys::HtmlInputElement>().ok())
        {
            input.click();
        }
    };

    let on_file_change = move |ev: web_sys::Event| {
        let Some(input) = ev
            .target()
            .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
        else {
            return;
        };
        let Some(file) = input.files().and_then(|files| files.get(0)) else {
            input.set_value("");
            return;
        };
        let mime = file.type_();
        let size = file.size() as usize;
        if let Err(error) = validate_avatar_file(&mime, size) {
            avatar_error.set(Some(error));
            input.set_value("");
            return;
        }
        avatar_error.set(None);
        match web_sys::FileReader::new() {
            Ok(reader) => {
                let reader_result = reader.clone();
                let onload = Closure::<dyn FnMut()>::new(move || {
                    if let Ok(result) = reader_result.result() {
                        if let Some(data) = result.as_string() {
                            selected_avatar.set(Some(data.clone()));
                            preview_url.set(Some(data));
                        }
                    }
                });
                reader.set_onload(Some(onload.as_ref().unchecked_ref()));
                let blob: &web_sys::Blob = file.as_ref();
                let _ = reader.read_as_data_url(blob);
                onload.forget();
            }
            Err(_) => {
                avatar_error.set(Some(AVATAR_TYPE_ERROR));
            }
        }
        input.set_value("");
    };

    let submit_name_error = name_error;
    let submit_bio_error = bio_error;
    let submit_email_error = email_error;
    let submit_avatar_error = avatar_error;
    let submit_saved = saved;
    let submit_store = store.clone();
    let submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let name_result = validate_name(&name.get_untracked());
        let bio_result = validate_bio(&bio.get_untracked());
        let email_result = validate_email(&email.get_untracked());

        submit_name_error.set(name_result.as_ref().err().copied());
        submit_bio_error.set(bio_result.as_ref().err().copied());
        submit_email_error.set(email_result.as_ref().err().copied());

        if name_result.is_err()
            || bio_result.is_err()
            || email_result.is_err()
            || submit_avatar_error.get_untracked().is_some()
        {
            submit_saved.set(false);
            return;
        }

        let update = ProfileUpdate {
            display_name: name_result.unwrap_or_default(),
            bio: bio_result.unwrap_or_default(),
            email: email_result.unwrap_or_default(),
            notification_settings: notifications.get_untracked(),
            avatar_url: selected_avatar
                .get_untracked()
                .or_else(|| initial_avatar_url.clone()),
        };
        let ok = submit_store.update_profile(&update);
        submit_saved.set(ok);
    };

    let name_value = name;
    let bio_value = bio;
    let email_value = email;
    let notify_value = notifications;
    let saved_name_for_avatar = saved_name.clone();

    view! {
        <main class="wrap main">
            <form class="settings-form" novalidate on:submit=submit>
                {move || {
                    if saved.get() {
                        Some(view! {
                            <div class="notice" role="status">
                                <span class="notice__label">"Сохранено"</span>
                                <p class="notice__text">"Изменения профиля сохранены."</p>
                            </div>
                        })
                    } else {
                        None
                    }
                }}

                <div>
                    <div class="avatar-card">
                        {move || {
                            if let Some(src) = preview_url.get() {
                                view! {
                                    <img
                                        class="avatar-card__img"
                                        src=src
                                        alt="Предпросмотр аватара"
                                    />
                                }
                                .into_any()
                            } else {
                                let current = name_value.get();
                                let letter_source = if current.trim().is_empty() {
                                    saved_name_for_avatar.clone()
                                } else {
                                    current
                                };
                                view! {
                                    <span class="avatar-card__img" aria-hidden="true">
                                        {avatar_letter(&letter_source)}
                                    </span>
                                }
                                .into_any()
                            }
                        }}
                        <div class="avatar-card__body">
                            <span class="field-label avatar-card__label">"Аватар"</span>
                            <span class="avatar-card__hint">"Своё фото: JPG или PNG."</span>
                            <button
                                class="btn btn--line btn--sm"
                                type="button"
                                on:click=pick_file
                            >
                                "Загрузить фото"
                            </button>
                            <input
                                id="settings-avatar-input"
                                type="file"
                                accept=AVATAR_TYPE_ACCEPT
                                style="display:none"
                                aria-invalid=move || {
                                    avatar_error.get().is_some().then_some("true")
                                }
                                aria-describedby=move || {
                                    avatar_error
                                        .get()
                                        .is_some()
                                        .then_some("avatar-error")
                                }
                                on:change=on_file_change
                            />
                        </div>
                    </div>
                    {move || {
                        avatar_error
                            .get()
                            .map(|message| {
                                view! {
                                    <p class="field-error" id="avatar-error">
                                        {message}
                                    </p>
                                }
                            })
                    }}
                </div>

                <label class="field">
                    <span class="field-label">"Имя"</span>
                    <input
                        class="input"
                        class:is-error=move || name_error.get().is_some()
                        id="settings-name"
                        name="name"
                        type="text"
                        autocomplete="name"
                        prop:value=move || name_value.get()
                        aria-invalid=move || name_error.get().is_some().then_some("true")
                        aria-describedby=move || {
                            name_error.get().is_some().then_some("name-error")
                        }
                        on:input=move |ev| {
                            name_value.set(event_target_value(&ev));
                            name_error.set(None);
                        }
                    />
                    {move || {
                        name_error
                            .get()
                            .map(|message| {
                                view! {
                                    <p class="field-error" id="name-error">
                                        {message}
                                    </p>
                                }
                            })
                    }}
                </label>

                <label class="field">
                    <span class="field-label">"Описание"</span>
                    <textarea
                        class="input textarea textarea--sm"
                        class:is-error=move || bio_error.get().is_some()
                        id="settings-bio"
                        name="bio"
                        rows="3"
                        prop:value=move || bio_value.get()
                        aria-invalid=move || bio_error.get().is_some().then_some("true")
                        aria-describedby=move || {
                            bio_error.get().is_some().then_some("bio-error")
                        }
                        on:input=move |ev| {
                            bio_value.set(event_target_value(&ev));
                            bio_error.set(None);
                        }
                    ></textarea>
                    {move || {
                        bio_error
                            .get()
                            .map(|message| {
                                view! {
                                    <p class="field-error" id="bio-error">
                                        {message}
                                    </p>
                                }
                            })
                    }}
                </label>

                <label class="field">
                    <span class="field-label">"Email"</span>
                    <input
                        class="input"
                        class:is-error=move || email_error.get().is_some()
                        id="settings-email"
                        name="email"
                        type="email"
                        autocomplete="email"
                        prop:value=move || email_value.get()
                        aria-invalid=move || email_error.get().is_some().then_some("true")
                        aria-describedby=move || {
                            email_error.get().is_some().then_some("email-error")
                        }
                        on:input=move |ev| {
                            email_value.set(event_target_value(&ev));
                            email_error.set(None);
                        }
                    />
                    {move || {
                        email_error
                            .get()
                            .map(|message| {
                                view! {
                                    <p class="field-error" id="email-error">
                                        {message}
                                    </p>
                                }
                            })
                    }}
                </label>

                <div class="settings-notify">
                    <span class="field-label">"Уведомления"</span>
                    <div class="switch-pair">
                        <div class="switch-row">
                            <span class="switch-row__label" id="notify-new-label">
                                "Новый фильм"
                            </span>
                            <button
                                class="switch"
                                class:is-on=move || notify_value.get().new_film
                                type="button"
                                role="switch"
                                aria-checked=move || {
                                    if notify_value.get().new_film { "true" } else { "false" }
                                }
                                aria-labelledby="notify-new-label"
                                on:click=move |_| {
                                    notify_value.update(|settings| {
                                        settings.new_film = !settings.new_film
                                    })
                                }
                            ></button>
                        </div>
                        <div class="switch-row">
                            <span class="switch-row__label" id="notify-deadline-label">
                                "Конец обсуждения"
                            </span>
                            <button
                                class="switch"
                                class:is-on=move || notify_value.get().deadline
                                type="button"
                                role="switch"
                                aria-checked=move || {
                                    if notify_value.get().deadline { "true" } else { "false" }
                                }
                                aria-labelledby="notify-deadline-label"
                                on:click=move |_| {
                                    notify_value.update(|settings| {
                                        settings.deadline = !settings.deadline
                                    })
                                }
                            ></button>
                        </div>
                        <div class="switch-row">
                            <span class="switch-row__label" id="notify-material-label">
                                "Выход материала"
                            </span>
                            <button
                                class="switch"
                                class:is-on=move || notify_value.get().material
                                type="button"
                                role="switch"
                                aria-checked=move || {
                                    if notify_value.get().material { "true" } else { "false" }
                                }
                                aria-labelledby="notify-material-label"
                                on:click=move |_| {
                                    notify_value.update(|settings| {
                                        settings.material = !settings.material
                                    })
                                }
                            ></button>
                        </div>
                        <div class="switch-row">
                            <span class="switch-row__label" id="notify-ending-label">
                                "Окончание подписки"
                            </span>
                            <button
                                class="switch"
                                class:is-on=move || notify_value.get().subscription_ending
                                type="button"
                                role="switch"
                                aria-checked=move || {
                                    if notify_value.get().subscription_ending {
                                        "true"
                                    } else {
                                        "false"
                                    }
                                }
                                aria-labelledby="notify-ending-label"
                                on:click=move |_| {
                                    notify_value.update(|settings| {
                                        settings.subscription_ending =
                                            !settings.subscription_ending
                                    })
                                }
                            ></button>
                        </div>
                    </div>
                </div>

                <button class="btn btn--primary btn--block" type="submit">
                    "Сохранить"
                </button>
            </form>

            <section class="block settings-account" aria-labelledby="account-title">
                <div class="section-head">
                    <h2 class="section-title" id="account-title">"Аккаунт"</h2>
                </div>
                <div class="stack-actions">
                    <button
                        class="btn btn--line btn--block"
                        type="button"
                        on:click=move |_| support_open.set(true)
                    >
                        "Поддержка"
                    </button>
                </div>
            </section>
        </main>
        <SupportSheet open=support_open/>
    }
}
