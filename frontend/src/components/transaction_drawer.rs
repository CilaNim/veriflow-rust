use leptos::*;

use crate::api;
use crate::app::AppContext;
use crate::components::ui::StatusBadge;
use crate::i18n::{category_label, texts, verdict_label, Lang};
use crate::types::OverrideDecisionRequest;

#[component]
pub fn TransactionDrawer() -> impl IntoView {
    let ctx = use_context::<AppContext>().expect("AppContext must be provided");

    let override_verdict = create_rw_signal("APPROVE".to_string());
    let override_note = create_rw_signal(String::new());
    let saving = create_rw_signal(false);
    let saved_ok = create_rw_signal(false);
    let error_msg = create_rw_signal(Option::<String>::None);

    create_effect(move |_| {
        if let Some(tx) = ctx.selected_tx.get() {
            override_verdict.set(tx.final_status.clone());
            override_note.set(tx.override_note.clone().unwrap_or_default());
            saved_ok.set(false);
            error_msg.set(None);
        }
    });

    let on_override = move |ev: ev::SubmitEvent| {
        ev.prevent_default();
        if saving.get_untracked() {
            return;
        }
        let Some(tx) = ctx.selected_tx.get_untracked() else {
            return;
        };
        let Some(auth) = ctx.session.get_untracked() else {
            return;
        };

        let decision = override_verdict.get_untracked();
        let note = override_note.get_untracked().trim().to_string();
        saving.set(true);
        saved_ok.set(false);
        error_msg.set(None);

        let tx_id = tx.id.clone();
        let token = auth.id_token;
        spawn_local(async move {
            let req = OverrideDecisionRequest {
                decision: decision.clone(),
                note,
            };
            let res = api::override_decision(&token, &tx_id, &req).await;
            saving.set(false);
            match res {
                Ok(updated) => {
                    ctx.selected_tx.set(Some(updated));
                    ctx.trigger_refresh();
                    ctx.log_event(
                        "dashboard",
                        "override_decision",
                        format!("Overrode {tx_id} to {decision}"),
                    );
                    saved_ok.set(true);
                }
                Err(err) => {
                    error_msg.set(Some(err));
                }
            }
        });
    };

    view! {
        <Show when=move || ctx.selected_tx.get().is_some()>
            <div
                class="fixed inset-0 z-40 bg-gray-900/30"
                on:click=move |_| ctx.selected_tx.set(None)
            ></div>

            <aside class="fixed top-0 right-0 z-50 h-full w-full max-w-lg bg-white border-l border-[#E5E7EB] flex flex-col overflow-hidden">
                {move || {
                    let Some(tx) = ctx.selected_tx.get() else {
                        return view! { <div></div> }.into_view();
                    };
                    let lang = ctx.lang.get();
                    let t = texts(lang);

                    let mut sorted_reasons = tx.reasons.clone();
                    sorted_reasons.sort_by(|a, b| {
                        b.impact
                            .partial_cmp(&a.impact)
                            .unwrap_or(std::cmp::Ordering::Equal)
                    });

                    view! {
                        <div class="px-6 py-4 border-b border-[#E5E7EB] flex items-start justify-between gap-3 bg-white">
                            <div>
                                <div class="flex items-center gap-2">
                                    <h2 class="text-base font-semibold text-gray-900">
                                        {t.drawer_title}
                                    </h2>
                                    <StatusBadge status=tx.final_status.clone() />
                                    {tx.is_overridden.then(|| view! {
                                        <span class="px-1.5 py-0.5 rounded bg-[#F9FAFB] border border-[#E5E7EB] text-[11px] font-medium text-gray-600">
                                            {t.drawer_overridden_badge}
                                        </span>
                                    })}
                                </div>
                                <div class="mt-1 font-mono tabular-nums text-xs text-gray-500">
                                    {format!("{} · {:.2} {} (${:.2} USD)", tx.id, tx.amount, tx.currency, tx.amount_usd)}
                                </div>
                            </div>

                            <button
                                type="button"
                                class="px-2.5 py-1 rounded border border-[#E5E7EB] bg-white hover:bg-gray-50 text-xs font-medium text-gray-700"
                                on:click=move |_| ctx.selected_tx.set(None)
                            >
                                {t.close}
                            </button>
                        </div>

                        <div class="flex-1 overflow-y-auto p-6 space-y-6">
                            <div class="grid grid-cols-2 sm:grid-cols-4 gap-3">
                                <div class="p-3 rounded-md border border-[#E5E7EB] bg-[#F9FAFB]">
                                    <div class="text-[11px] text-gray-500">{t.drawer_ml_score}</div>
                                    <div class="mt-1 font-mono tabular-nums text-base font-semibold text-gray-900">
                                        {format!("{:.1}", tx.ml_score)}
                                    </div>
                                </div>
                                <div class="p-3 rounded-md border border-[#E5E7EB] bg-[#F9FAFB]">
                                    <div class="text-[11px] text-gray-500">{t.drawer_rule_score}</div>
                                    <div class="mt-1 font-mono tabular-nums text-base font-semibold text-gray-900">
                                        {format!("{:.1}", tx.rule_score)}
                                    </div>
                                </div>
                                <div class="p-3 rounded-md border border-[#E5E7EB] bg-[#F9FAFB]">
                                    <div class="text-[11px] text-gray-500">{t.drawer_final_score}</div>
                                    <div class="mt-1 font-mono tabular-nums text-base font-semibold text-gray-900">
                                        {format!("{:.1}", tx.risk_score)}
                                    </div>
                                </div>
                                <div class="p-3 rounded-md border border-[#E5E7EB] bg-[#F9FAFB]">
                                    <div class="text-[11px] text-gray-500">{t.drawer_latency}</div>
                                    <div class="mt-1 font-mono tabular-nums text-base font-semibold text-gray-900">
                                        {format!("{:.2} ms", tx.latency_ms)}
                                    </div>
                                </div>
                            </div>

                            <section class="border border-[#E5E7EB] rounded-lg p-4">
                                <h3 class="text-xs font-semibold text-gray-900 uppercase tracking-wide mb-3">
                                    {t.drawer_meta_section}
                                </h3>
                                <dl class="grid grid-cols-2 gap-x-4 gap-y-2.5 text-xs">
                                    <div>
                                        <dt class="text-gray-500">{t.drawer_email}</dt>
                                        <dd class="mt-0.5 font-medium text-gray-900 break-all">{tx.user_email.clone()}</dd>
                                    </div>
                                    <div>
                                        <dt class="text-gray-500">{t.drawer_card}</dt>
                                        <dd class="mt-0.5 font-mono tabular-nums text-gray-900">
                                            {format!("{}****{} ({})", tx.card_bin, tx.card_last4, tx.card_country)}
                                        </dd>
                                    </div>
                                    <div>
                                        <dt class="text-gray-500">{t.drawer_category}</dt>
                                        <dd class="mt-0.5 text-gray-900">
                                            {category_label(lang, &tx.merchant_category)}
                                            {(!tx.merchant_name.is_empty()).then(|| format!(" · {}", tx.merchant_name))}
                                        </dd>
                                    </div>
                                    <div>
                                        <dt class="text-gray-500">{t.drawer_ip}</dt>
                                        <dd class="mt-0.5 font-mono tabular-nums text-gray-900">
                                            {format!("{} ({})", tx.ip_address, tx.ip_country)}
                                        </dd>
                                    </div>
                                    <div>
                                        <dt class="text-gray-500">{t.drawer_geo_mismatch}</dt>
                                        <dd class="mt-0.5 font-medium text-gray-900">
                                            {if tx.geo_mismatch { t.yes } else { t.no }}
                                        </dd>
                                    </div>
                                    <div>
                                        <dt class="text-gray-500">{t.drawer_new_device}</dt>
                                        <dd class="mt-0.5 font-medium text-gray-900">
                                            {if tx.is_new_device { t.yes } else { t.no }}
                                            {format!(" · {}", tx.device_id)}
                                        </dd>
                                    </div>
                                    <div>
                                        <dt class="text-gray-500">{t.drawer_account_age}</dt>
                                        <dd class="mt-0.5 font-mono tabular-nums text-gray-900">
                                            {format!("{} {}", tx.account_age_days, t.drawer_days_unit)}
                                        </dd>
                                    </div>
                                    <div>
                                        <dt class="text-gray-500">{t.drawer_velocity}</dt>
                                        <dd class="mt-0.5 font-mono tabular-nums text-gray-900">
                                            {tx.velocity_10m.to_string()}
                                        </dd>
                                    </div>
                                </dl>
                            </section>

                            <section>
                                <h3 class="text-xs font-semibold text-gray-900 uppercase tracking-wide mb-2.5">
                                    {t.drawer_reasons_title}
                                </h3>
                                {if sorted_reasons.is_empty() {
                                    view! {
                                        <div class="p-3 rounded-md border border-[#E5E7EB] bg-[#F9FAFB] text-xs text-gray-500">
                                            {t.drawer_no_reasons}
                                        </div>
                                    }.into_view()
                                } else {
                                    view! {
                                        <div class="space-y-2">
                                            {sorted_reasons
                                                .into_iter()
                                                .map(|r| {
                                                    let title = if lang == Lang::Ru { r.title_ru } else { r.title_en };
                                                    let desc = if lang == Lang::Ru { r.description_ru } else { r.description_en };
                                                    let source_badge = if r.source.to_uppercase() == "ML" {
                                                        "px-1.5 py-0.5 rounded bg-gray-900 text-white font-mono text-[10px] font-semibold"
                                                    } else {
                                                        "px-1.5 py-0.5 rounded bg-[#F9FAFB] text-gray-700 border border-[#E5E7EB] font-mono text-[10px] font-semibold"
                                                    };
                                                    view! {
                                                        <div class="p-3 rounded-md border border-[#E5E7EB] bg-white">
                                                            <div class="flex items-center justify-between gap-2">
                                                                <div class="flex items-center gap-2 min-w-0">
                                                                    <span class=source_badge>{r.source}</span>
                                                                    <span class="text-xs font-semibold text-gray-900 truncate">
                                                                        {title}
                                                                    </span>
                                                                </div>
                                                                <span class="font-mono tabular-nums text-xs font-semibold text-gray-900 shrink-0">
                                                                    {format!("+{:.1}", r.impact)}
                                                                </span>
                                                            </div>
                                                            <p class="mt-1 text-xs text-gray-600 leading-relaxed">
                                                                {desc}
                                                            </p>
                                                        </div>
                                                    }
                                                })
                                                .collect_view()}
                                        </div>
                                    }.into_view()
                                }}
                            </section>

                            <section class="border border-[#E5E7EB] rounded-lg p-4 bg-[#F9FAFB]">
                                <h3 class="text-xs font-semibold text-gray-900 uppercase tracking-wide mb-3">
                                    {t.drawer_override_title}
                                </h3>
                                <form class="space-y-3" on:submit=on_override>
                                    <div>
                                        <label class="block text-xs font-medium text-gray-700 mb-1.5">
                                            {t.drawer_override_verdict}
                                        </label>
                                        <div class="grid grid-cols-3 gap-2">
                                            {["APPROVE", "REVIEW", "BLOCK"]
                                                .into_iter()
                                                .map(|v| {
                                                    view! {
                                                        <button
                                                            type="button"
                                                            class=move || {
                                                                if override_verdict.get() == v {
                                                                    "py-1.5 px-2 rounded border border-gray-900 bg-gray-900 text-white text-xs font-medium"
                                                                } else {
                                                                    "py-1.5 px-2 rounded border border-[#E5E7EB] bg-white text-gray-700 hover:bg-gray-50 text-xs font-medium"
                                                                }
                                                            }
                                                            on:click=move |_| override_verdict.set(v.to_string())
                                                        >
                                                            {verdict_label(lang, v)}
                                                        </button>
                                                    }
                                                })
                                                .collect_view()}
                                        </div>
                                    </div>

                                    <div>
                                        <label class="block text-xs font-medium text-gray-700 mb-1">
                                            {t.drawer_override_note}
                                        </label>
                                        <textarea
                                            rows="2"
                                            class="w-full px-3 py-2 text-xs bg-white border border-[#E5E7EB] rounded-md focus:outline-none focus:border-gray-900"
                                            placeholder=t.drawer_override_note_placeholder
                                            prop:value=move || override_note.get()
                                            on:input=move |ev| override_note.set(event_target_value(&ev))
                                        ></textarea>
                                    </div>

                                    {move || {
                                        error_msg.get().map(|err| view! {
                                            <div class="px-3 py-2 rounded bg-[#FEF2F2] border border-[#FECACA] text-xs text-[#B91C1C]">
                                                {err}
                                            </div>
                                        })
                                    }}

                                    {move || {
                                        saved_ok.get().then(|| view! {
                                            <div class="px-3 py-2 rounded bg-[#F0FDF4] border border-[#BBF7D0] text-xs text-[#15803D]">
                                                {texts(ctx.lang.get()).drawer_override_saved}
                                            </div>
                                        })
                                    }}

                                    <button
                                        type="submit"
                                        disabled=move || saving.get()
                                        class="w-full py-2 px-4 rounded-md bg-gray-900 hover:bg-gray-800 text-xs font-medium text-white disabled:opacity-60 transition-colors"
                                    >
                                        {move || {
                                            let cur_t = texts(ctx.lang.get());
                                            if saving.get() { cur_t.loading } else { cur_t.drawer_override_submit }
                                        }}
                                    </button>
                                </form>
                            </section>
                        </div>
                    }.into_view()
                }}
            </aside>
        </Show>
    }
}
