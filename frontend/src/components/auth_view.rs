use leptos::*;

use crate::api;
use crate::app::{AppContext, PendingIpChallenge, UserRole};
use crate::i18n::{texts, Lang};
use crate::types::{AuthResponse, LoginRequest, RegisterRequest};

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

        let active_role = ctx
            .role_selected
            .get_untracked()
            .unwrap_or(UserRole::Buyer)
            .as_str()
            .to_string();

        loading.set(true);
        error_msg.set(None);

        spawn_local(async move {
            if reg_mode {
                let res = api::register(&RegisterRequest {
                    email: email_val,
                    password: password_val,
                    full_name: name_val,
                    preferred_role: active_role,
                })
                .await;
                loading.set(false);
                match res {
                    Ok(auth) => ctx.set_session(Some(auth)),
                    Err(err) => error_msg.set(Some(err)),
                }
            } else {
                let res = api::login(&LoginRequest {
                    email: email_val.clone(),
                    password: password_val,
                    preferred_role: Some(active_role),
                })
                .await;
                loading.set(false);
                match res {
                    Ok(login_resp) => {
                        if login_resp.status == "IP_CONFIRMATION_REQUIRED" {
                            let challenge = PendingIpChallenge {
                                challenge_id: login_resp.challenge_id.unwrap_or_default(),
                                masked_email: login_resp
                                    .masked_email
                                    .unwrap_or_else(|| email_val.clone()),
                                detected_ip: login_resp
                                    .detected_ip
                                    .unwrap_or_else(|| "unknown".to_string()),
                                detected_country: login_resp
                                    .detected_country
                                    .unwrap_or_else(|| "UN".to_string()),
                                demo_hint_code: login_resp.demo_hint_code,
                                email: email_val,
                            };
                            ctx.set_pending_challenge(Some(challenge));
                        } else if let (Some(id_token), Some(user)) =
                            (login_resp.id_token, login_resp.user)
                        {
                            let auth = AuthResponse {
                                id_token,
                                refresh_token: login_resp.refresh_token.unwrap_or_default(),
                                expires_in: login_resp
                                    .expires_in
                                    .unwrap_or_else(|| "3600".to_string()),
                                user,
                            };
                            ctx.set_session(Some(auth));
                        } else {
                            error_msg.set(Some(
                                "Unexpected authentication response from server.".to_string(),
                            ));
                        }
                    }
                    Err(err) => error_msg.set(Some(err)),
                }
            }
        });
    };

    view! {
        <div class="min-h-[100dvh] bg-[#FAF8F7] flex flex-col">
            <header class="w-full px-4 sm:px-6 pt-[calc(0.75rem+env(safe-area-inset-top))] pb-3 flex flex-wrap items-center justify-between gap-2 border-b border-[#EAE3E1] bg-white">
                <div class="flex items-center gap-2.5 min-w-0">
                    <div class="w-8 h-8 shrink-0 rounded-xl bg-[#6B242B] text-white flex items-center justify-center font-mono text-xs font-semibold">
                        "VF"
                    </div>
                    <div class="min-w-0">
                        <div class="text-sm font-semibold text-[#1D191A] leading-tight truncate">
                            {move || texts(ctx.lang.get()).brand_name}
                        </div>
                        <div class="hidden sm:block text-[11px] text-[#6E6567] leading-tight truncate">
                            {move || texts(ctx.lang.get()).brand_subtitle}
                        </div>
                    </div>
                </div>

                <div class="flex items-center gap-2">
                    <div class="hidden sm:flex items-center gap-2 px-2.5 py-1 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7] text-xs text-[#6E6567]">
                        <span>{move || texts(ctx.lang.get()).auth_ip_label}</span>
                        <span class="font-mono tabular-nums text-[#1D191A] font-medium break-all">
                            {move || {
                                let info = ctx.current_ip.get();
                                format!("{} ({})", info.ip, info.country_code)
                            }}
                        </span>
                    </div>

                    <button
                        type="button"
                        class="min-h-[44px] px-3 py-1.5 rounded-xl border border-[#EAE3E1] bg-white hover:bg-[#FAF8F7] text-xs font-medium text-[#1D191A] touch-manipulation"
                        on:click=move |_| ctx.clear_role()
                    >
                        {move || texts(ctx.lang.get()).auth_switch_role}
                    </button>

                    <div class="inline-flex rounded-xl border border-[#EAE3E1] bg-[#FAF8F7] p-0.5 text-xs font-medium">
                        <button
                            type="button"
                            class=move || {
                                if ctx.lang.get() == Lang::Ru {
                                    "min-h-[44px] min-w-[44px] px-2.5 py-1 rounded-lg bg-[#6B242B] text-white touch-manipulation"
                                } else {
                                    "min-h-[44px] min-w-[44px] px-2.5 py-1 rounded-lg text-[#6E6567] hover:text-[#1D191A] touch-manipulation"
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
                                    "min-h-[44px] min-w-[44px] px-2.5 py-1 rounded-lg bg-[#6B242B] text-white touch-manipulation"
                                } else {
                                    "min-h-[44px] min-w-[44px] px-2.5 py-1 rounded-lg text-[#6E6567] hover:text-[#1D191A] touch-manipulation"
                                }
                            }
                            on:click=move |_| ctx.set_lang(Lang::En)
                        >
                            "EN"
                        </button>
                    </div>
                </div>
            </header>

            <main class="flex-1 flex items-center justify-center px-4 py-6 sm:py-10">
                <div class="w-full max-w-md mx-auto bg-white border border-[#EAE3E1] rounded-2xl p-5 sm:p-8">
                    <div class="mb-5">
                        <div class="flex flex-wrap items-center justify-between gap-2">
                            <span class="inline-flex items-center px-2.5 py-0.5 rounded-full bg-[#F7EFF0] border border-[#E5CFD1] text-[11px] font-semibold text-[#6B242B]">
                                {move || {
                                    let t = texts(ctx.lang.get());
                                    match ctx.role_selected.get() {
                                        Some(UserRole::Seller) => t.auth_role_pill_seller,
                                        _ => t.auth_role_pill_buyer,
                                    }
                                }}
                            </span>
                            <span class="sm:hidden inline-flex items-center px-2 py-0.5 rounded-lg border border-[#EAE3E1] bg-[#FAF8F7] text-[11px] font-mono tabular-nums text-[#6E6567] break-all">
                                {move || {
                                    let info = ctx.current_ip.get();
                                    format!("{} ({})", info.ip, info.country_code)
                                }}
                            </span>
                        </div>
                        <h1 class="mt-2.5 text-lg font-bold text-[#1D191A]">
                            {move || texts(ctx.lang.get()).auth_title}
                        </h1>
                        <p class="mt-1 text-xs text-[#6E6567]">
                            {move || texts(ctx.lang.get()).auth_subtitle}
                        </p>
                    </div>

                    <div class="grid grid-cols-2 gap-1 p-1 bg-[#FAF8F7] border border-[#EAE3E1] rounded-xl mb-5">
                        <button
                            type="button"
                            class=move || {
                                if !is_register.get() {
                                    "min-h-[44px] py-2 text-xs font-semibold rounded-lg bg-white text-[#1D191A] border border-[#EAE3E1] touch-manipulation"
                                } else {
                                    "min-h-[44px] py-2 text-xs font-medium rounded-lg text-[#6E6567] hover:text-[#1D191A] touch-manipulation"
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
                                    "min-h-[44px] py-2 text-xs font-semibold rounded-lg bg-white text-[#1D191A] border border-[#EAE3E1] touch-manipulation"
                                } else {
                                    "min-h-[44px] py-2 text-xs font-medium rounded-lg text-[#6E6567] hover:text-[#1D191A] touch-manipulation"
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
                                <label class="block text-xs font-medium text-[#1D191A] mb-1">
                                    {move || texts(ctx.lang.get()).auth_name_label}
                                </label>
                                <input
                                    type="text"
                                    autocomplete="name"
                                    class="w-full h-12 px-3 py-2 text-base md:text-sm bg-white border border-[#EAE3E1] rounded-xl focus:outline-none focus:border-[#6B242B]"
                                    placeholder=move || texts(ctx.lang.get()).auth_name_placeholder
                                    prop:value=move || full_name.get()
                                    on:input=move |ev| full_name.set(event_target_value(&ev))
                                />
                            </div>
                        </Show>

                        <div>
                            <label class="block text-xs font-medium text-[#1D191A] mb-1">
                                {move || texts(ctx.lang.get()).auth_email_label}
                            </label>
                            <input
                                type="email"
                                inputmode="email"
                                autocomplete="email"
                                autocapitalize="none"
                                autocorrect="off"
                                required
                                class="w-full h-12 px-3 py-2 text-base md:text-sm bg-white border border-[#EAE3E1] rounded-xl focus:outline-none focus:border-[#6B242B]"
                                placeholder=move || texts(ctx.lang.get()).auth_email_placeholder
                                prop:value=move || email.get()
                                on:input=move |ev| email.set(event_target_value(&ev))
                            />
                        </div>

                        <div>
                            <label class="block text-xs font-medium text-[#1D191A] mb-1">
                                {move || texts(ctx.lang.get()).auth_password_label}
                            </label>
                            <input
                                type="password"
                                required
                                class="w-full h-12 px-3 py-2 text-base md:text-sm bg-white border border-[#EAE3E1] rounded-xl focus:outline-none focus:border-[#6B242B]"
                                placeholder=move || texts(ctx.lang.get()).auth_password_placeholder
                                prop:value=move || password.get()
                                on:input=move |ev| password.set(event_target_value(&ev))
                            />
                        </div>

                        {move || {
                            error_msg.get().map(|err| view! {
                                <div class="px-3 py-2 rounded-xl bg-[#FBECEB] border border-[#F2C4C2] text-xs text-[#B92D2D]">
                                    {err}
                                </div>
                            })
                        }}

                        <button
                            type="submit"
                            disabled=move || loading.get()
                            class="w-full min-h-[44px] py-3 px-4 rounded-xl text-sm font-semibold bg-[#6B242B] text-white hover:bg-[#561C22] disabled:opacity-60 transition-colors touch-manipulation"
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
                </div>
            </main>
        </div>
    }
}
