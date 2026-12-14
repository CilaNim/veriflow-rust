use leptos::*;

use crate::api;
use crate::app::AppContext;
use crate::i18n::{texts, Lang};
use crate::types::{LoginRequest, RegisterRequest};

#[component]
pub fn AuthView() -> impl IntoView {
    let ctx = use_context::<AppContext>().expect("AppContext must be provided");

    let is_register = create_rw_signal(false);
    let email = create_rw_signal(String::new());
    let password = create_rw_signal(String::new());
    let full_name = create_rw_signal(String::new());
    let loading = create_rw_signal(false);
    let error_msg = create_rw_signal(Option::<String>::None);

    let on_submit = move |ev: ev::SubmitEvent| {
        ev.prevent_default();
        if loading.get_untracked() {
            return;
        }
        let reg_mode = is_register.get_untracked();
        let email_val = email.get_untracked().trim().to_string();
        let password_val = password.get_untracked();
        let name_val = full_name.get_untracked().trim().to_string();

        if email_val.is_empty() || password_val.is_empty() || (reg_mode && name_val.is_empty()) {
            let lang = ctx.lang.get_untracked();
            error_msg.set(Some(match lang {
                Lang::Ru => "Заполните все обязательные поля.".to_string(),
                Lang::En => "Please fill in all required fields.".to_string(),
            }));
            return;
        }

        loading.set(true);
        error_msg.set(None);

        spawn_local(async move {
            let result = if reg_mode {
                api::register(&RegisterRequest {
                    email: email_val,
                    password: password_val,
                    full_name: name_val,
                })
                .await
            } else {
                api::login(&LoginRequest {
                    email: email_val,
                    password: password_val,
                })
                .await
            };

            loading.set(false);
            match result {
                Ok(auth) => {
                    ctx.set_session(Some(auth));
                }
                Err(err) => {
                    error_msg.set(Some(err));
                }
            }
        });
    };

    view! {
        <div class="min-h-screen bg-[#F9FAFB] flex flex-col">
            <header class="w-full px-6 py-4 flex items-center justify-between border-b border-[#E5E7EB] bg-white">
                <div class="flex items-center gap-2.5">
                    <div class="w-7 h-7 rounded bg-gray-900 text-white flex items-center justify-center font-mono text-xs font-semibold">
                        "VF"
                    </div>
                    <div>
                        <div class="text-sm font-semibold text-gray-900 leading-tight">
                            {move || texts(ctx.lang.get()).brand_name}
                        </div>
                        <div class="text-[11px] text-gray-500 leading-tight">
                            {move || texts(ctx.lang.get()).brand_subtitle}
                        </div>
                    </div>
                </div>

                <div class="flex items-center gap-3">
                    <div class="hidden sm:flex items-center gap-2 px-2.5 py-1 rounded border border-[#E5E7EB] bg-[#F9FAFB] text-xs text-gray-600">
                        <span class="text-gray-500">{move || texts(ctx.lang.get()).auth_ip_label}</span>
                        <span class="font-mono tabular-nums text-gray-900 font-medium">
                            {move || {
                                let info = ctx.current_ip.get();
                                format!("{} ({})", info.ip, info.country_code)
                            }}
                        </span>
                    </div>

                    <div class="inline-flex rounded border border-[#E5E7EB] bg-[#F9FAFB] p-0.5 text-xs font-medium">
                        <button
                            type="button"
                            class=move || {
                                if ctx.lang.get() == Lang::Ru {
                                    "px-2.5 py-1 rounded bg-white text-gray-900 border border-[#E5E7EB]"
                                } else {
                                    "px-2.5 py-1 rounded text-gray-500 hover:text-gray-900"
                                }
                            }
                            on:click=move |_| ctx.set_lang(Lang::Ru)
                        >
                            "RU"
                        </button>
                        <button
                            type="button"
                            class=move || {
                                if ctx.lang.get() == Lang::En {
                                    "px-2.5 py-1 rounded bg-white text-gray-900 border border-[#E5E7EB]"
                                } else {
                                    "px-2.5 py-1 rounded text-gray-500 hover:text-gray-900"
                                }
                            }
                            on:click=move |_| ctx.set_lang(Lang::En)
                        >
                            "EN"
                        </button>
                    </div>
                </div>
            </header>

            <main class="flex-1 flex items-center justify-center px-4 py-10">
                <div class="w-full max-w-[420px] bg-white border border-[#E5E7EB] rounded-lg p-6">
                    <div class="mb-5">
                        <h1 class="text-lg font-semibold text-gray-900">
                            {move || texts(ctx.lang.get()).auth_title}
                        </h1>
                        <p class="mt-1 text-xs text-gray-500">
                            {move || texts(ctx.lang.get()).auth_subtitle}
                        </p>
                    </div>

                    <div class="grid grid-cols-2 gap-1 p-1 bg-[#F9FAFB] border border-[#E5E7EB] rounded-md mb-5">
                        <button
                            type="button"
                            class=move || {
                                if !is_register.get() {
                                    "py-1.5 text-xs font-medium rounded bg-white text-gray-900 border border-[#E5E7EB]"
                                } else {
                                    "py-1.5 text-xs font-medium rounded text-gray-500 hover:text-gray-900"
                                }
                            }
                            on:click=move |_| {
                                is_register.set(false);
                                error_msg.set(None);
                            }
                        >
                            {move || texts(ctx.lang.get()).auth_tab_login}
                        </button>
                        <button
                            type="button"
                            class=move || {
                                if is_register.get() {
                                    "py-1.5 text-xs font-medium rounded bg-white text-gray-900 border border-[#E5E7EB]"
                                } else {
                                    "py-1.5 text-xs font-medium rounded text-gray-500 hover:text-gray-900"
                                }
                            }
                            on:click=move |_| {
                                is_register.set(true);
                                error_msg.set(None);
                            }
                        >
                            {move || texts(ctx.lang.get()).auth_tab_register}
                        </button>
                    </div>

                    <form class="space-y-4" on:submit=on_submit>
                        <Show when=move || is_register.get()>
                            <div>
                                <label class="block text-xs font-medium text-gray-700 mb-1">
                                    {move || texts(ctx.lang.get()).auth_name_label}
                                </label>
                                <input
                                    type="text"
                                    class="w-full px-3 py-2 text-sm bg-white border border-[#E5E7EB] rounded-md focus:outline-none focus:border-gray-900"
                                    placeholder=move || texts(ctx.lang.get()).auth_name_placeholder
                                    prop:value=move || full_name.get()
                                    on:input=move |ev| full_name.set(event_target_value(&ev))
                                />
                            </div>
                        </Show>

                        <div>
                            <label class="block text-xs font-medium text-gray-700 mb-1">
                                {move || texts(ctx.lang.get()).auth_email_label}
                            </label>
                            <input
                                type="email"
                                required
                                class="w-full px-3 py-2 text-sm bg-white border border-[#E5E7EB] rounded-md focus:outline-none focus:border-gray-900"
                                placeholder=move || texts(ctx.lang.get()).auth_email_placeholder
                                prop:value=move || email.get()
                                on:input=move |ev| email.set(event_target_value(&ev))
                            />
                        </div>

                        <div>
                            <label class="block text-xs font-medium text-gray-700 mb-1">
                                {move || texts(ctx.lang.get()).auth_password_label}
                            </label>
                            <input
                                type="password"
                                required
                                class="w-full px-3 py-2 text-sm bg-white border border-[#E5E7EB] rounded-md focus:outline-none focus:border-gray-900"
                                placeholder=move || texts(ctx.lang.get()).auth_password_placeholder
                                prop:value=move || password.get()
                                on:input=move |ev| password.set(event_target_value(&ev))
                            />
                        </div>

                        {move || {
                            error_msg.get().map(|err| view! {
                                <div class="px-3 py-2 rounded-md bg-[#FEF2F2] border border-[#FECACA] text-xs text-[#B91C1C]">
                                    {err}
                                </div>
                            })
                        }}

                        <button
                            type="submit"
                            disabled=move || loading.get()
                            class="w-full py-2 px-4 rounded-md text-sm font-medium bg-gray-900 text-white hover:bg-gray-800 disabled:opacity-60 transition-colors"
                        >
                            {move || {
                                let t = texts(ctx.lang.get());
                                if loading.get() {
                                    t.auth_submitting
                                } else if is_register.get() {
                                    t.auth_submit_register
                                } else {
                                    t.auth_submit_login
                                }
                            }}
                        </button>
                    </form>

                    <div class="mt-4 pt-3 border-t border-[#E5E7EB] flex items-center justify-between text-xs text-gray-500 sm:hidden">
                        <span>{move || texts(ctx.lang.get()).auth_ip_label}</span>
                        <span class="font-mono tabular-nums text-gray-900">
                            {move || {
                                let info = ctx.current_ip.get();
                                format!("{} ({})", info.ip, info.country_code)
                            }}
                        </span>
                    </div>
                </div>
            </main>
        </div>
    }
}
