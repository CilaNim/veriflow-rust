use leptos::*;

use crate::api;
use crate::app::AppContext;
use crate::i18n::{texts, Lang};
use crate::types::UserSettings;

#[component]
pub fn SellerRulesView() -> impl IntoView {
    let ctx = use_context::<AppContext>().expect("AppContext must be provided");

    let settings = create_rw_signal(Option::<UserSettings>::None);
    let loading = create_rw_signal(true);
    let saving = create_rw_signal(false);
    let saved_ok = create_rw_signal(false);
    let error_msg = create_rw_signal(Option::<String>::None);

    create_effect(move |_| {
        let Some(auth) = ctx.session.get() else {
            return;
        };
        loading.set(true);
        let token = auth.id_token;
        spawn_local(async move {
            let res = api::get_settings(&token).await;
            loading.set(false);
            match res {
                Ok(cfg) => settings.set(Some(cfg)),
                Err(err) => error_msg.set(Some(err)),
            }
        });
    });

    let on_save = move |ev: ev::SubmitEvent| {
        ev.prevent_default();
        if saving.get_untracked() {
            return;
        }
        let Some(current) = settings.get_untracked() else {
            return;
        };
        let Some(auth) = ctx.session.get_untracked() else {
            return;
        };

        saving.set(true);
        saved_ok.set(false);
        error_msg.set(None);

        let token = auth.id_token;
        spawn_local(async move {
            let res = api::update_settings(&token, &current).await;
            saving.set(false);
            match res {
                Ok(updated) => {
                    settings.set(Some(updated));
                    saved_ok.set(true);
                    ctx.log_event("seller_rules", "update_settings", "Updated protection rules");
                }
                Err(err) => error_msg.set(Some(err)),
            }
        });
    };

    view! {
        <div class="max-w-5xl mx-auto space-y-6 pb-24 md:pb-10">
            <div>
                <h1 class="text-xl font-bold text-[#1D191A]">
                    {move || texts(ctx.lang.get()).srules_title}
                </h1>
                <p class="mt-0.5 text-sm text-[#6E6567]">
                    {move || texts(ctx.lang.get()).set_subtitle}
                </p>
            </div>

            {move || {
                error_msg.get().map(|err| view! {
                    <div class="px-4 py-2.5 rounded-xl bg-[#FBECEB] border border-[#F2C4C2] text-xs text-[#B92D2D]">
                        {err}
                    </div>
                })
            }}

            <Show when=move || loading.get() && settings.get().is_none()>
                <div class="bg-white border border-[#EAE3E1] rounded-2xl p-8 text-center text-sm text-[#6E6567]">
                    {move || texts(ctx.lang.get()).loading}
                </div>
            </Show>

            <Show when=move || settings.get().is_some()>
                <form class="space-y-6" on:submit=on_save>
                    <section class="bg-white border border-[#EAE3E1] rounded-2xl p-5 space-y-4">
                        <div class="flex items-center justify-between gap-4 pb-3 border-b border-[#EAE3E1]">
                            <div>
                                <div class="text-sm font-semibold text-[#1D191A]">
                                    {move || texts(ctx.lang.get()).srules_toggle_all}
                                </div>
                                <div class="text-xs text-[#6E6567]">
                                    {move || texts(ctx.lang.get()).srules_toggle_all_desc}
                                </div>
                            </div>
                            <label class="min-h-[44px] min-w-[44px] inline-flex items-center justify-center cursor-pointer touch-manipulation shrink-0">
                                <input
                                    type="checkbox"
                                    class="w-5 h-5 accent-[#6B242B]"
                                    prop:checked=move || settings.with(|o| o.as_ref().map(|s| s.check_all_orders).unwrap_or(true))
                                    on:change=move |ev| {
                                        let val = event_target_checked(&ev);
                                        settings.update(|o| if let Some(s) = o { s.check_all_orders = val; });
                                        saved_ok.set(false);
                                    }
                                />
                            </label>
                        </div>

                        <div class="flex items-center justify-between gap-4 pb-3 border-b border-[#EAE3E1]">
                            <div>
                                <div class="text-sm font-semibold text-[#1D191A]">
                                    {move || texts(ctx.lang.get()).srules_toggle_autoblock}
                                </div>
                                <div class="text-xs text-[#6E6567]">
                                    {move || texts(ctx.lang.get()).srules_toggle_autoblock_desc}
                                </div>
                            </div>
                            <label class="min-h-[44px] min-w-[44px] inline-flex items-center justify-center cursor-pointer touch-manipulation shrink-0">
                                <input
                                    type="checkbox"
                                    class="w-5 h-5 accent-[#6B242B]"
                                    prop:checked=move || settings.with(|o| o.as_ref().map(|s| s.auto_block_high_risk).unwrap_or(true))
                                    on:change=move |ev| {
                                        let val = event_target_checked(&ev);
                                        settings.update(|o| if let Some(s) = o { s.auto_block_high_risk = val; });
                                        saved_ok.set(false);
                                    }
                                />
                            </label>
                        </div>

                        <div class="flex items-center justify-between gap-4 pb-3 border-b border-[#EAE3E1]">
                            <div>
                                <div class="text-sm font-semibold text-[#1D191A]">
                                    {move || texts(ctx.lang.get()).srules_toggle_review}
                                </div>
                                <div class="text-xs text-[#6E6567]">
                                    {move || texts(ctx.lang.get()).srules_toggle_review_desc}
                                </div>
                            </div>
                            <label class="min-h-[44px] min-w-[44px] inline-flex items-center justify-center cursor-pointer touch-manipulation shrink-0">
                                <input
                                    type="checkbox"
                                    class="w-5 h-5 accent-[#6B242B]"
                                    prop:checked=move || settings.with(|o| o.as_ref().map(|s| s.send_medium_to_review).unwrap_or(true))
                                    on:change=move |ev| {
                                        let val = event_target_checked(&ev);
                                        settings.update(|o| if let Some(s) = o { s.send_medium_to_review = val; });
                                        saved_ok.set(false);
                                    }
                                />
                            </label>
                        </div>

                        <div class="flex flex-wrap items-center gap-3">
                            <span class="text-sm font-semibold text-[#1D191A]">
                                {move || texts(ctx.lang.get()).srules_block_threshold_label}
                            </span>
                            <select
                                class="h-11 px-3 py-1.5 text-base md:text-sm font-mono bg-white border border-[#EAE3E1] rounded-xl"
                                prop:value=move || settings.with(|o| o.as_ref().map(|s| s.block_threshold.to_string()).unwrap_or_else(|| "70".to_string()))
                                on:change=move |ev| {
                                    if let Ok(v) = event_target_value(&ev).parse::<u8>() {
                                        settings.update(|o| if let Some(s) = o { s.block_threshold = v; });
                                        saved_ok.set(false);
                                    }
                                }
                            >
                                <option value="70">"≥ 70%"</option>
                                <option value="80">"≥ 80%"</option>
                                <option value="90">"≥ 90%"</option>
                            </select>
                        </div>
                    </section>

                    <section class="bg-white border border-[#EAE3E1] rounded-2xl overflow-hidden">
                        <div class="px-5 py-3.5 border-b border-[#EAE3E1]">
                            <h2 class="text-sm font-bold text-[#1D191A]">
                                {move || texts(ctx.lang.get()).set_rules_section}
                            </h2>
                        </div>
                        <div class="divide-y divide-[#EAE3E1]">
                            <For
                                each=move || {
                                    settings
                                        .with(|opt| {
                                            opt.as_ref()
                                                .map(|s| s.rules_config.iter().map(|r| r.code.clone()).collect::<Vec<_>>())
                                                .unwrap_or_default()
                                        })
                                }
                                key=|code| code.clone()
                                children=move |code| {
                                    let c1 = code.clone();
                                    let c2 = code.clone();
                                    let c3 = code.clone();
                                    let c4 = code.clone();
                                    let c5 = code.clone();
                                    let c6 = code.clone();
                                    let badge = code.clone();

                                    view! {
                                        <div class="p-4 flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
                                            <div class="flex items-start gap-3">
                                                <label class="min-h-[44px] min-w-[44px] -ml-2 inline-flex items-center justify-center cursor-pointer touch-manipulation shrink-0">
                                                    <input
                                                        type="checkbox"
                                                        class="w-5 h-5 accent-[#6B242B]"
                                                        prop:checked=move || {
                                                            settings.with(|opt| {
                                                                opt.as_ref()
                                                                    .and_then(|s| s.rules_config.iter().find(|r| r.code == c1))
                                                                    .map(|r| r.enabled)
                                                                    .unwrap_or(false)
                                                            })
                                                        }
                                                        on:change=move |ev| {
                                                            let checked = event_target_checked(&ev);
                                                            let target = c2.clone();
                                                            settings.update(|opt| {
                                                                if let Some(s) = opt {
                                                                    if let Some(r) = s.rules_config.iter_mut().find(|r| r.code == target) {
                                                                        r.enabled = checked;
                                                                    }
                                                                }
                                                            });
                                                            saved_ok.set(false);
                                                        }
                                                    />
                                                </label>
                                                <div class="min-w-0">
                                                    <div class="flex flex-wrap items-center gap-2">
                                                        <span class="text-sm font-medium text-[#1D191A]">
                                                            {move || {
                                                                let lang = ctx.lang.get();
                                                                settings.with(|opt| {
                                                                    opt.as_ref()
                                                                        .and_then(|s| s.rules_config.iter().find(|r| r.code == c3))
                                                                        .map(|r| if lang == Lang::Ru { r.name_ru.clone() } else { r.name_en.clone() })
                                                                        .unwrap_or_default()
                                                                })
                                                            }}
                                                        </span>
                                                        <span class="px-1.5 py-0.5 rounded border border-[#EAE3E1] bg-[#FAF8F7] font-mono text-[10px] text-[#6E6567]">
                                                            {badge}
                                                        </span>
                                                    </div>
                                                    <p class="mt-0.5 text-xs text-[#6E6567]">
                                                        {move || {
                                                            let lang = ctx.lang.get();
                                                            settings.with(|opt| {
                                                                opt.as_ref()
                                                                    .and_then(|s| s.rules_config.iter().find(|r| r.code == c4))
                                                                    .map(|r| if lang == Lang::Ru { r.desc_ru.clone() } else { r.desc_en.clone() })
                                                                    .unwrap_or_default()
                                                            })
                                                        }}
                                                    </p>
                                                </div>
                                            </div>

                                            <div class="flex items-center gap-2 shrink-0">
                                                <label class="text-xs text-[#6E6567]">
                                                    {move || texts(ctx.lang.get()).set_rule_weight_label}
                                                </label>
                                                <input
                                                    type="number"
                                                    inputmode="decimal"
                                                    min="0"
                                                    max="100"
                                                    step="1"
                                                    class="w-24 h-11 px-2.5 py-1 text-base md:text-sm font-mono tabular-nums bg-white border border-[#EAE3E1] rounded-xl"
                                                    prop:value=move || {
                                                        settings.with(|opt| {
                                                            opt.as_ref()
                                                                .and_then(|s| s.rules_config.iter().find(|r| r.code == c5))
                                                                .map(|r| format!("{:.0}", r.weight))
                                                                .unwrap_or_default()
                                                        })
                                                    }
                                                    on:input=move |ev| {
                                                        if let Ok(w) = event_target_value(&ev).parse::<f64>() {
                                                            let target = c6.clone();
                                                            settings.update(|opt| {
                                                                if let Some(s) = opt {
                                                                    if let Some(r) = s.rules_config.iter_mut().find(|r| r.code == target) {
                                                                        r.weight = w.clamp(0.0, 100.0);
                                                                    }
                                                                }
                                                            });
                                                            saved_ok.set(false);
                                                        }
                                                    }
                                                />
                                            </div>
                                        </div>
                                    }
                                }
                            />
                        </div>
                    </section>

                    <div class="flex items-center justify-between gap-3">
                        <div>
                            {move || {
                                saved_ok.get().then(|| view! {
                                    <span class="inline-block px-3 py-1.5 rounded-xl bg-[#EDF7F0] border border-[#C6E6CF] text-xs text-[#216E39]">
                                        {texts(ctx.lang.get()).set_saved}
                                    </span>
                                })
                            }}
                        </div>

                        <button
                            type="submit"
                            disabled=move || saving.get()
                            class="min-h-[44px] px-5 py-2.5 rounded-xl bg-[#6B242B] hover:bg-[#561C22] text-sm font-semibold text-white disabled:opacity-60 touch-manipulation"
                        >
                            {move || {
                                let cur_t = texts(ctx.lang.get());
                                if saving.get() { cur_t.set_saving } else { cur_t.set_save }
                            }}
                        </button>
                    </div>
                </form>
            </Show>
        </div>
    }
}

#[component]
pub fn SellerIntegrationsView() -> impl IntoView {
    let ctx = use_context::<AppContext>().expect("AppContext must be provided");

    let settings = create_rw_signal(Option::<UserSettings>::None);
    let saving = create_rw_signal(false);
    let saved_ok = create_rw_signal(false);
    let error_msg = create_rw_signal(Option::<String>::None);

    create_effect(move |_| {
        let Some(auth) = ctx.session.get() else {
            return;
        };
        let token = auth.id_token;
        spawn_local(async move {
            match api::get_settings(&token).await {
                Ok(cfg) => settings.set(Some(cfg)),
                Err(err) => error_msg.set(Some(err)),
            }
        });
    });

    let save_current = move || {
        if saving.get_untracked() {
            return;
        }
        let Some(current) = settings.get_untracked() else {
            return;
        };
        let Some(auth) = ctx.session.get_untracked() else {
            return;
        };
        saving.set(true);
        saved_ok.set(false);
        error_msg.set(None);
        let token = auth.id_token;
        spawn_local(async move {
            let res = api::update_settings(&token, &current).await;
            saving.set(false);
            match res {
                Ok(updated) => {
                    settings.set(Some(updated));
                    saved_ok.set(true);
                    ctx.log_event("seller_integrations", "update_integrations", "Updated integrations");
                }
                Err(err) => error_msg.set(Some(err)),
            }
        });
    };

    view! {
        <div class="max-w-5xl mx-auto space-y-6 pb-24 md:pb-10">
            <div>
                <h1 class="text-xl font-bold text-[#1D191A]">
                    {move || texts(ctx.lang.get()).sint_title}
                </h1>
                <p class="mt-0.5 text-sm text-[#6E6567]">
                    {move || texts(ctx.lang.get()).sint_subtitle}
                </p>
            </div>

            {move || {
                error_msg.get().map(|err| view! {
                    <div class="px-4 py-2.5 rounded-xl bg-[#FBECEB] border border-[#F2C4C2] text-xs text-[#B92D2D]">
                        {err}
                    </div>
                })
            }}

            <div class="grid grid-cols-1 md:grid-cols-2 gap-5">
                <div class="bg-white border border-[#EAE3E1] rounded-2xl p-6 space-y-4">
                    <div class="flex items-center justify-between gap-3">
                        <h2 class="text-base font-bold text-[#1D191A]">
                            {move || texts(ctx.lang.get()).sint_provider_title}
                        </h2>
                        {move || {
                            let t = texts(ctx.lang.get());
                            let connected = settings.with(|o| o.as_ref().map(|s| s.payment_provider_connected).unwrap_or(false));
                            if connected {
                                view! {
                                    <span class="px-2.5 py-0.5 rounded-full bg-[#EDF7F0] border border-[#C6E6CF] text-xs font-semibold text-[#216E39]">
                                        {t.sint_connected}
                                    </span>
                                }
                            } else {
                                view! {
                                    <span class="px-2.5 py-0.5 rounded-full bg-[#FDF5E7] border border-[#F3D9AD] text-xs font-semibold text-[#B56A10]">
                                        {t.sint_disconnected}
                                    </span>
                                }
                            }
                        }}
                    </div>

                    <p class="text-xs text-[#6E6567] leading-relaxed">
                        {move || texts(ctx.lang.get()).sint_provider_desc}
                    </p>

                    <button
                        type="button"
                        disabled=move || saving.get() || settings.get().is_none()
                        class="min-h-[44px] w-full sm:w-auto px-4 py-2.5 rounded-xl bg-[#6B242B] hover:bg-[#561C22] text-xs font-semibold text-white disabled:opacity-60 touch-manipulation"
                        on:click=move |_| {
                            settings.update(|o| {
                                if let Some(s) = o {
                                    s.payment_provider_connected = !s.payment_provider_connected;
                                }
                            });
                            save_current();
                        }
                    >
                        {move || {
                            let t = texts(ctx.lang.get());
                            let connected = settings.with(|o| o.as_ref().map(|s| s.payment_provider_connected).unwrap_or(false));
                            if connected { t.sint_disconnect_btn } else { t.sint_connect_btn }
                        }}
                    </button>
                </div>

                <div class="bg-white border border-[#EAE3E1] rounded-2xl p-6 space-y-4">
                    <div class="flex items-center justify-between gap-3">
                        <h2 class="text-base font-bold text-[#1D191A]">
                            {move || texts(ctx.lang.get()).sint_webhook_title}
                        </h2>
                        {move || {
                            let t = texts(ctx.lang.get());
                            let connected = settings.with(|o| o.as_ref().map(|s| s.webhook_connected).unwrap_or(true));
                            if connected {
                                view! {
                                    <span class="px-2.5 py-0.5 rounded-full bg-[#EDF7F0] border border-[#C6E6CF] text-xs font-semibold text-[#216E39]">
                                        {t.sint_connected}
                                    </span>
                                }
                            } else {
                                view! {
                                    <span class="px-2.5 py-0.5 rounded-full bg-[#FDF5E7] border border-[#F3D9AD] text-xs font-semibold text-[#B56A10]">
                                        {t.sint_disconnected}
                                    </span>
                                }
                            }
                        }}
                    </div>

                    <p class="text-xs text-[#6E6567] leading-relaxed">
                        {move || texts(ctx.lang.get()).sint_webhook_desc}
                    </p>

                    <div>
                        <label class="block text-xs font-medium text-[#1D191A] mb-1">
                            {move || texts(ctx.lang.get()).sint_webhook_url_label}
                        </label>
                        <input
                            type="url"
                            inputmode="url"
                            autocapitalize="none"
                            autocorrect="off"
                            class="w-full h-11 px-3 py-2 text-base md:text-sm font-mono bg-white border border-[#EAE3E1] rounded-xl"
                            prop:value=move || settings.with(|o| o.as_ref().map(|s| s.webhook_url.clone()).unwrap_or_default())
                            on:input=move |ev| {
                                let val = event_target_value(&ev);
                                settings.update(|o| if let Some(s) = o { s.webhook_url = val; });
                                saved_ok.set(false);
                            }
                        />
                    </div>

                    <button
                        type="button"
                        disabled=move || saving.get() || settings.get().is_none()
                        class="min-h-[44px] w-full sm:w-auto px-4 py-2.5 rounded-xl border border-[#EAE3E1] bg-white hover:bg-[#FAF8F7] text-xs font-semibold text-[#1D191A] touch-manipulation"
                        on:click=move |_| save_current()
                    >
                        {move || texts(ctx.lang.get()).save}
                    </button>
                </div>
            </div>

            {move || {
                saved_ok.get().then(|| view! {
                    <div class="px-4 py-2.5 rounded-xl bg-[#EDF7F0] border border-[#C6E6CF] text-xs text-[#216E39]">
                        {texts(ctx.lang.get()).set_saved}
                    </div>
                })
            }}
        </div>
    }
}
