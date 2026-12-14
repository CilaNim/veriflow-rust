use leptos::*;

use crate::api;
use crate::app::AppContext;
use crate::i18n::{texts, Lang};
use crate::types::UserSettings;

#[component]
pub fn SettingsView() -> impl IntoView {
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
        error_msg.set(None);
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
                    settings.set(Some(updated.clone()));
                    saved_ok.set(true);
                    ctx.log_event(
                        "settings",
                        "update_settings",
                        format!(
                            "review={}, block={}, ml={:.2}, rule={:.2}",
                            updated.review_threshold,
                            updated.block_threshold,
                            updated.ml_weight,
                            updated.rule_weight
                        ),
                    );
                }
                Err(err) => error_msg.set(Some(err)),
            }
        });
    };

    view! {
        <div class="max-w-5xl mx-auto space-y-6">
            <div>
                <h1 class="text-xl font-semibold text-gray-900">
                    {move || texts(ctx.lang.get()).set_title}
                </h1>
                <p class="mt-0.5 text-sm text-gray-500">
                    {move || texts(ctx.lang.get()).set_subtitle}
                </p>
            </div>

            {move || {
                error_msg.get().map(|err| view! {
                    <div class="px-4 py-2.5 rounded-md bg-[#FEF2F2] border border-[#FECACA] text-xs text-[#B91C1C]">
                        {err}
                    </div>
                })
            }}

            <Show when=move || loading.get() && settings.get().is_none()>
                <div class="bg-white border border-[#E5E7EB] rounded-lg p-8 text-center text-sm text-gray-500">
                    {move || texts(ctx.lang.get()).loading}
                </div>
            </Show>

            <Show when=move || settings.get().is_some()>
                <form class="space-y-6" on:submit=on_save>
                    <section class="bg-white border border-[#E5E7EB] rounded-lg p-5 space-y-4">
                        <h2 class="text-sm font-semibold text-gray-900">
                            {move || texts(ctx.lang.get()).set_thresholds_section}
                        </h2>

                        <div class="grid grid-cols-1 md:grid-cols-2 gap-5">
                            <div class="p-3.5 rounded-md border border-[#E5E7EB] bg-[#F9FAFB] space-y-2">
                                <div class="flex items-center justify-between text-xs">
                                    <span class="font-medium text-gray-700">
                                        {move || texts(ctx.lang.get()).set_review_threshold}
                                    </span>
                                    <span class="font-mono tabular-nums font-semibold text-[#B45309]">
                                        {move || settings.with(|opt| opt.as_ref().map(|s| s.review_threshold).unwrap_or(0))}
                                    </span>
                                </div>
                                <input
                                    type="range"
                                    min="10"
                                    max="90"
                                    class="w-full accent-gray-900"
                                    prop:value=move || settings.with(|opt| opt.as_ref().map(|s| s.review_threshold.to_string()).unwrap_or_default())
                                    on:input=move |ev| {
                                        if let Ok(v) = event_target_value(&ev).parse::<u8>() {
                                            settings.update(|opt| {
                                                if let Some(s) = opt {
                                                    s.review_threshold = v.min(s.block_threshold.saturating_sub(1).max(1));
                                                }
                                            });
                                            saved_ok.set(false);
                                        }
                                    }
                                />
                            </div>

                            <div class="p-3.5 rounded-md border border-[#E5E7EB] bg-[#F9FAFB] space-y-2">
                                <div class="flex items-center justify-between text-xs">
                                    <span class="font-medium text-gray-700">
                                        {move || texts(ctx.lang.get()).set_block_threshold}
                                    </span>
                                    <span class="font-mono tabular-nums font-semibold text-[#B91C1C]">
                                        {move || settings.with(|opt| opt.as_ref().map(|s| s.block_threshold).unwrap_or(0))}
                                    </span>
                                </div>
                                <input
                                    type="range"
                                    min="20"
                                    max="99"
                                    class="w-full accent-gray-900"
                                    prop:value=move || settings.with(|opt| opt.as_ref().map(|s| s.block_threshold.to_string()).unwrap_or_default())
                                    on:input=move |ev| {
                                        if let Ok(v) = event_target_value(&ev).parse::<u8>() {
                                            settings.update(|opt| {
                                                if let Some(s) = opt {
                                                    s.block_threshold = v.max(s.review_threshold.saturating_add(1));
                                                }
                                            });
                                            saved_ok.set(false);
                                        }
                                    }
                                />
                            </div>

                            <div class="p-3.5 rounded-md border border-[#E5E7EB] bg-[#F9FAFB] space-y-2">
                                <div class="flex items-center justify-between text-xs">
                                    <span class="font-medium text-gray-700">
                                        {move || texts(ctx.lang.get()).set_ml_weight}
                                    </span>
                                    <span class="font-mono tabular-nums font-semibold text-gray-900">
                                        {move || settings.with(|opt| opt.as_ref().map(|s| format!("{:.2}", s.ml_weight)).unwrap_or_default())}
                                    </span>
                                </div>
                                <input
                                    type="range"
                                    min="0"
                                    max="1"
                                    step="0.05"
                                    class="w-full accent-gray-900"
                                    prop:value=move || settings.with(|opt| opt.as_ref().map(|s| format!("{:.2}", s.ml_weight)).unwrap_or_default())
                                    on:input=move |ev| {
                                        if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                                            let clamped = v.clamp(0.0, 1.0);
                                            settings.update(|opt| {
                                                if let Some(s) = opt {
                                                    s.ml_weight = clamped;
                                                    s.rule_weight = (1.0 - clamped).max(0.0);
                                                }
                                            });
                                            saved_ok.set(false);
                                        }
                                    }
                                />
                            </div>

                            <div class="p-3.5 rounded-md border border-[#E5E7EB] bg-[#F9FAFB] space-y-2">
                                <div class="flex items-center justify-between text-xs">
                                    <span class="font-medium text-gray-700">
                                        {move || texts(ctx.lang.get()).set_rule_weight}
                                    </span>
                                    <span class="font-mono tabular-nums font-semibold text-gray-900">
                                        {move || settings.with(|opt| opt.as_ref().map(|s| format!("{:.2}", s.rule_weight)).unwrap_or_default())}
                                    </span>
                                </div>
                                <input
                                    type="range"
                                    min="0"
                                    max="1"
                                    step="0.05"
                                    class="w-full accent-gray-900"
                                    prop:value=move || settings.with(|opt| opt.as_ref().map(|s| format!("{:.2}", s.rule_weight)).unwrap_or_default())
                                    on:input=move |ev| {
                                        if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                                            let clamped = v.clamp(0.0, 1.0);
                                            settings.update(|opt| {
                                                if let Some(s) = opt {
                                                    s.rule_weight = clamped;
                                                    s.ml_weight = (1.0 - clamped).max(0.0);
                                                }
                                            });
                                            saved_ok.set(false);
                                        }
                                    }
                                />
                            </div>
                        </div>
                    </section>

                    <section class="bg-white border border-[#E5E7EB] rounded-lg overflow-hidden">
                        <div class="px-5 py-3.5 border-b border-[#E5E7EB]">
                            <h2 class="text-sm font-semibold text-gray-900">
                                {move || texts(ctx.lang.get()).set_rules_section}
                            </h2>
                        </div>
                        <div class="divide-y divide-[#E5E7EB]">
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
                                    let code_for_name = code.clone();
                                    let code_for_desc = code.clone();
                                    let code_for_checked = code.clone();
                                    let code_for_toggle = code.clone();
                                    let code_for_weight_val = code.clone();
                                    let code_for_weight_input = code.clone();
                                    let code_badge = code.clone();

                                    view! {
                                        <div class="p-4 flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
                                            <div class="flex items-start gap-3">
                                                <input
                                                    type="checkbox"
                                                    class="mt-1 rounded border-gray-300 text-gray-900 focus:ring-0"
                                                    prop:checked=move || {
                                                        settings.with(|opt| {
                                                            opt.as_ref()
                                                                .and_then(|s| s.rules_config.iter().find(|r| r.code == code_for_checked))
                                                                .map(|r| r.enabled)
                                                                .unwrap_or(false)
                                                        })
                                                    }
                                                    on:change=move |ev| {
                                                        let checked = event_target_checked(&ev);
                                                        let target = code_for_toggle.clone();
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
                                                <div>
                                                    <div class="flex items-center gap-2">
                                                        <span class="text-sm font-medium text-gray-900">
                                                            {move || {
                                                                let lang = ctx.lang.get();
                                                                settings.with(|opt| {
                                                                    opt.as_ref()
                                                                        .and_then(|s| s.rules_config.iter().find(|r| r.code == code_for_name))
                                                                        .map(|r| if lang == Lang::Ru { r.name_ru.clone() } else { r.name_en.clone() })
                                                                        .unwrap_or_default()
                                                                })
                                                            }}
                                                        </span>
                                                        <span class="px-1.5 py-0.5 rounded border border-[#E5E7EB] bg-[#F9FAFB] font-mono text-[10px] text-gray-600">
                                                            {code_badge}
                                                        </span>
                                                    </div>
                                                    <p class="mt-0.5 text-xs text-gray-500">
                                                        {move || {
                                                            let lang = ctx.lang.get();
                                                            settings.with(|opt| {
                                                                opt.as_ref()
                                                                    .and_then(|s| s.rules_config.iter().find(|r| r.code == code_for_desc))
                                                                    .map(|r| if lang == Lang::Ru { r.desc_ru.clone() } else { r.desc_en.clone() })
                                                                    .unwrap_or_default()
                                                            })
                                                        }}
                                                    </p>
                                                </div>
                                            </div>

                                            <div class="flex items-center gap-2 shrink-0">
                                                <label class="text-xs text-gray-500">
                                                    {move || texts(ctx.lang.get()).set_rule_weight_label}
                                                </label>
                                                <input
                                                    type="number"
                                                    min="0"
                                                    max="100"
                                                    step="1"
                                                    class="w-20 px-2.5 py-1 text-xs font-mono tabular-nums bg-white border border-[#E5E7EB] rounded-md focus:outline-none focus:border-gray-900"
                                                    prop:value=move || {
                                                        settings.with(|opt| {
                                                            opt.as_ref()
                                                                .and_then(|s| s.rules_config.iter().find(|r| r.code == code_for_weight_val))
                                                                .map(|r| format!("{:.0}", r.weight))
                                                                .unwrap_or_default()
                                                        })
                                                    }
                                                    on:input=move |ev| {
                                                        if let Ok(w) = event_target_value(&ev).parse::<f64>() {
                                                            let target = code_for_weight_input.clone();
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

                    <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                        <div>
                            {move || {
                                saved_ok.get().then(|| view! {
                                    <span class="inline-block px-3 py-1.5 rounded bg-[#F0FDF4] border border-[#BBF7D0] text-xs text-[#15803D]">
                                        {texts(ctx.lang.get()).set_saved}
                                    </span>
                                })
                            }}
                        </div>

                        <button
                            type="submit"
                            disabled=move || saving.get()
                            class="px-5 py-2 rounded-md bg-gray-900 hover:bg-gray-800 text-sm font-medium text-white disabled:opacity-60 transition-colors"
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
