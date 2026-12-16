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
                        "seller_dashboard",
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
                class="fixed inset-0 z-40 bg-[#1D191A]/30"
                on:click=move |_| ctx.selected_tx.set(None)
            ></div>

            <aside class="fixed top-0 right-0 z-50 h-full w-full max-w-lg bg-white border-l border-[#EAE3E1] flex flex-col overflow-hidden">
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
                        <div class="px-4 sm:px-6 pt-[calc(1rem+env(safe-area-inset-top))] pb-4 border-b border-[#EAE3E1] flex items-start justify-between gap-3 bg-white">
                            <div class="min-w-0">
                                <div class="flex flex-wrap items-center gap-2">
                                    <h2 class="text-base font-bold text-[#1D191A]">
                                        {t.drawer_title}
                                    </h2>
                                    <StatusBadge status=tx.final_status.clone() />
                                    {tx.is_overridden.then(|| view! {
                                        <span class="px-2 py-0.5 rounded bg-[#FAF8F7] border border-[#EAE3E1] text-[11px] font-medium text-[#6E6567]">
                                            {t.drawer_overridden_badge}
                                        </span>
                                    })}
                                </div>
                                <div class="mt-1 font-mono tabular-nums text-xs text-[#6E6567] break-all">
                                    {format!("{} · {:.2} {} (${:.2} USD)", tx.id, tx.amount, tx.currency, tx.amount_usd)}
                                </div>
                            </div>

                            <button
                                type="button"
                                class="min-h-[44px] min-w-[44px] px-3 py-1.5 rounded-xl border border-[#EAE3E1] bg-white hover:bg-[#FAF8F7] text-xs font-medium text-[#1D191A] touch-manipulation shrink-0"
                                on:click=move |_| ctx.selected_tx.set(None)
                            >
                                {t.close}
                            </button>
                        </div>

                        <div class="flex-1 overflow-y-auto p-4 sm:p-6 pb-[calc(1.5rem+env(safe-area-inset-bottom))] space-y-6">
                            <div class="grid grid-cols-2 sm:grid-cols-4 gap-3">
                                <div class="p-3 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7]">
                                    <div class="text-[11px] text-[#6E6567]">{t.drawer_ml_score}</div>
                                    <div class="mt-1 font-mono tabular-nums text-base font-bold text-[#1D191A]">
                                        {format!("{:.1}", tx.ml_score)}
                                    </div>
                                </div>
                                <div class="p-3 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7]">
                                    <div class="text-[11px] text-[#6E6567]">{t.drawer_rule_score}</div>
                                    <div class="mt-1 font-mono tabular-nums text-base font-bold text-[#1D191A]">
                                        {format!("{:.1}", tx.rule_score)}
                                    </div>
                                </div>
                                <div class="p-3 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7]">
                                    <div class="text-[11px] text-[#6E6567]">{t.drawer_final_score}</div>
                                    <div class="mt-1 font-mono tabular-nums text-base font-bold text-[#1D191A]">
                                        {format!("{:.1}", tx.risk_score)}
                                    </div>
                                </div>
                                <div class="p-3 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7]">
                                    <div class="text-[11px] text-[#6E6567]">{t.drawer_latency}</div>
                                    <div class="mt-1 font-mono tabular-nums text-base font-bold text-[#1D191A]">
                                        {format!("{:.2} ms", tx.latency_ms)}
                                    </div>
                                </div>
                            </div>

                            <section class="border border-[#EAE3E1] rounded-2xl p-4">
                                <h3 class="text-xs font-bold text-[#1D191A] uppercase tracking-wide mb-3">
                                    {t.drawer_meta_section}
                                </h3>
                                <dl class="grid grid-cols-2 gap-x-4 gap-y-2.5 text-xs">
                                    <div>
                                        <dt class="text-[#6E6567]">{t.drawer_email}</dt>
                                        <dd class="mt-0.5 font-medium text-[#1D191A] break-all">{tx.user_email.clone()}</dd>
                                    </div>
                                    <div>
                                        <dt class="text-[#6E6567]">{t.drawer_card}</dt>
                                        <dd class="mt-0.5 font-mono tabular-nums text-[#1D191A]">
                                            {format!("{}****{} ({})", tx.card_bin, tx.card_last4, tx.card_country)}
                                        </dd>
                                    </div>
                                    <div>
                                        <dt class="text-[#6E6567]">{t.drawer_category}</dt>
                                        <dd class="mt-0.5 text-[#1D191A]">
                                            {category_label(lang, &tx.merchant_category)}
                                            {(!tx.merchant_name.is_empty()).then(|| format!(" · {}", tx.merchant_name))}
                                        </dd>
                                    </div>
                                    <div>
                                        <dt class="text-[#6E6567]">{t.drawer_ip}</dt>
                                        <dd class="mt-0.5 font-mono tabular-nums text-[#1D191A] break-all">
                                            {format!("{} ({})", tx.ip_address, tx.ip_country)}
                                        </dd>
                                    </div>
                                    <div>
                                        <dt class="text-[#6E6567]">{t.drawer_geo_mismatch}</dt>
                                        <dd class="mt-0.5 font-medium text-[#1D191A]">
                                            {if tx.geo_mismatch { t.yes } else { t.no }}
                                        </dd>
                                    </div>
                                    <div>
                                        <dt class="text-[#6E6567]">{t.drawer_new_device}</dt>
                                        <dd class="mt-0.5 font-medium text-[#1D191A]">
                                            {if tx.is_new_device { t.yes } else { t.no }}
                                            {format!(" · {}", tx.device_id)}
                                        </dd>
                                    </div>
                                    <div>
                                        <dt class="text-[#6E6567]">{t.drawer_account_age}</dt>
                                        <dd class="mt-0.5 font-mono tabular-nums text-[#1D191A]">
                                            {format!("{} {}", tx.account_age_days, t.drawer_days_unit)}
                                        </dd>
                                    </div>
                                    <div>
                                        <dt class="text-[#6E6567]">{t.drawer_velocity}</dt>
                                        <dd class="mt-0.5 font-mono tabular-nums text-[#1D191A]">
                                            {tx.velocity_10m.to_string()}
                                        </dd>
                                    </div>
                                </dl>
                            </section>

                            <section>
                                <h3 class="text-xs font-bold text-[#1D191A] uppercase tracking-wide mb-2.5">
                                    {t.drawer_reasons_title}
                                </h3>
                                {if sorted_reasons.is_empty() {
                                    view! {
                                        <div class="p-3 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7] text-xs text-[#6E6567]">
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
                                                        "px-1.5 py-0.5 rounded bg-[#6B242B] text-white font-mono text-[10px] font-semibold"
                                                    } else {
                                                        "px-1.5 py-0.5 rounded bg-[#FAF8F7] text-[#6E6567] border border-[#EAE3E1] font-mono text-[10px] font-semibold"
                                                    };
                                                    view! {
                                                        <div class="p-3 rounded-xl border border-[#EAE3E1] bg-white">
                                                            <div class="flex items-center justify-between gap-2">
                                                                <div class="flex items-center gap-2 min-w-0">
                                                                    <span class=source_badge>{r.source}</span>
                                                                    <span class="text-xs font-semibold text-[#1D191A] truncate">
                                                                        {title}
                                                                    </span>
                                                                </div>
                                                                <span class="font-mono tabular-nums text-xs font-semibold text-[#1D191A] shrink-0">
                                                                    {format!("+{:.1}", r.impact)}
                                                                </span>
                                                            </div>
                                                            <p class="mt-1 text-xs text-[#6E6567] leading-relaxed">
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

                            <section class="border border-[#EAE3E1] rounded-2xl p-4 bg-[#FAF8F7]">
                                <h3 class="text-xs font-bold text-[#1D191A] uppercase tracking-wide mb-3">
                                    {t.drawer_override_title}
                                </h3>
                                <form class="space-y-3" on:submit=on_override>
                                    <div>
                                        <label class="block text-xs font-medium text-[#1D191A] mb-1.5">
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
                                                                    "min-h-[44px] py-2 px-2 rounded-xl border border-[#6B242B] bg-[#6B242B] text-white text-xs font-semibold touch-manipulation"
                                                                } else {
                                                                    "min-h-[44px] py-2 px-2 rounded-xl border border-[#EAE3E1] bg-white text-[#1D191A] hover:bg-[#FAF8F7] text-xs font-medium touch-manipulation"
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
                                        <label class="block text-xs font-medium text-[#1D191A] mb-1">
                                            {t.drawer_override_note}
                                        </label>
                                        <textarea
                                            rows="2"
                                            class="w-full px-3 py-2 text-base md:text-sm bg-white border border-[#EAE3E1] rounded-xl focus:outline-none focus:border-[#6B242B]"
                                            placeholder=t.drawer_override_note_placeholder
                                            prop:value=move || override_note.get()
                                            on:input=move |ev| override_note.set(event_target_value(&ev))
                                        ></textarea>
                                    </div>

                                    {move || {
                                        error_msg.get().map(|err| view! {
                                            <div class="px-3 py-2 rounded-xl bg-[#FBECEB] border border-[#F2C4C2] text-xs text-[#B92D2D]">
                                                {err}
                                            </div>
                                        })
                                    }}

                                    {move || {
                                        saved_ok.get().then(|| view! {
                                            <div class="px-3 py-2 rounded-xl bg-[#EDF7F0] border border-[#C6E6CF] text-xs text-[#216E39]">
                                                {texts(ctx.lang.get()).drawer_override_saved}
                                            </div>
                                        })
                                    }}

                                    <button
                                        type="submit"
                                        disabled=move || saving.get()
                                        class="w-full min-h-[44px] py-2.5 px-4 rounded-xl bg-[#6B242B] hover:bg-[#561C22] text-xs font-semibold text-white disabled:opacity-60 transition-colors touch-manipulation"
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
