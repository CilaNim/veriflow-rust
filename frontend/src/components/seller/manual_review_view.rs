use leptos::*;

use crate::api;
use crate::app::{AppContext, AppPage};
use crate::components::ui::{RiskBar, StatusBadge};
use crate::i18n::{texts, Lang};
use crate::types::OverrideDecisionRequest;

#[component]
pub fn SellerManualReviewView() -> impl IntoView {
    let ctx = use_context::<AppContext>().expect("AppContext must be provided");

    let saving = create_rw_signal(false);
    let saved_ok = create_rw_signal(false);
    let error_msg = create_rw_signal(Option::<String>::None);

    let apply_decision = move |decision: &'static str| {
        if saving.get_untracked() {
            return;
        }
        let Some(tx) = ctx.selected_manual_tx.get_untracked() else {
            return;
        };
        let Some(auth) = ctx.session.get_untracked() else {
            return;
        };

        saving.set(true);
        saved_ok.set(false);
        error_msg.set(None);

        let tx_id = tx.id.clone();
        let token = auth.id_token;
        spawn_local(async move {
            let req = OverrideDecisionRequest {
                decision: decision.to_string(),
                note: format!("Manual review decision: {decision}"),
            };
            let res = api::override_decision(&token, &tx_id, &req).await;
            saving.set(false);
            match res {
                Ok(updated) => {
                    ctx.selected_manual_tx.set(Some(updated));
                    ctx.trigger_refresh();
                    ctx.log_event(
                        "seller_manual_review",
                        "override_decision",
                        format!("Order {tx_id} -> {decision}"),
                    );
                    saved_ok.set(true);
                }
                Err(err) => error_msg.set(Some(err)),
            }
        });
    };

    view! {
        <div class="max-w-5xl mx-auto space-y-6 pb-24 md:pb-10">
            <div>
                <button
                    type="button"
                    class="min-h-[44px] px-4 py-2 rounded-xl border border-[#EAE3E1] bg-white hover:bg-[#FAF8F7] text-xs font-semibold text-[#1D191A] touch-manipulation"
                    on:click=move |_| ctx.navigate(AppPage::SellerTransactions)
                >
                    {move || texts(ctx.lang.get()).sman_back}
                </button>
            </div>

            {move || {
                let lang = ctx.lang.get();
                let t = texts(lang);
                let Some(tx) = ctx.selected_manual_tx.get() else {
                    return view! {
                        <div class="bg-white border border-[#EAE3E1] rounded-2xl p-8 text-center text-sm text-[#6E6567]">
                            {t.sman_empty}
                        </div>
                    }.into_view();
                };

                let order_lbl = if tx.order_number.is_empty() {
                    tx.id.clone()
                } else {
                    tx.order_number.clone()
                };
                let cur_lbl = if tx.currency == "KGS" && lang == Lang::Ru {
                    "сом".to_string()
                } else {
                    tx.currency.clone()
                };
                let mut sorted_reasons = tx.reasons.clone();
                sorted_reasons.sort_by(|a, b| {
                    b.impact
                        .partial_cmp(&a.impact)
                        .unwrap_or(std::cmp::Ordering::Equal)
                });

                let mut buyer_indicators: Vec<(String, String)> = Vec::new();
                if tx.is_new_device {
                    buyer_indicators.push((
                        if lang == Lang::Ru { "Новое устройство плательщика".to_string() } else { "First-seen payer device".to_string() },
                        if lang == Lang::Ru { "Риск несанкционированной оплаты владельцем карты".to_string() } else { "Elevated risk of unauthorized cardholder usage".to_string() },
                    ));
                }
                if tx.geo_mismatch {
                    buyer_indicators.push((
                        if lang == Lang::Ru { "ГЕО-расхождение карты и IP".to_string() } else { "Card vs IP geo divergence".to_string() },
                        format!("{} -> {}", tx.card_country, tx.ip_country),
                    ));
                }
                if tx.failed_attempts > 0 {
                    buyer_indicators.push((
                        if lang == Lang::Ru { "Неудачные попытки оплаты".to_string() } else { "Failed payment attempts".to_string() },
                        format!("{}", tx.failed_attempts),
                    ));
                }
                if tx.account_age_days <= 7 {
                    buyer_indicators.push((
                        if lang == Lang::Ru { "Новый аккаунт покупателя".to_string() } else { "New buyer account".to_string() },
                        format!("{} {}", tx.account_age_days, t.drawer_days_unit),
                    ));
                }

                view! {
                    <div class="space-y-5">
                        <div class="flex flex-wrap items-center justify-between gap-3">
                            <div>
                                <div class="flex items-center gap-3">
                                    <h1 class="text-xl font-bold text-[#1D191A] font-mono">
                                        {format!("{} {}", t.sman_order_prefix, order_lbl)}
                                    </h1>
                                    <StatusBadge status=tx.final_status.clone() />
                                </div>
                                <div class="mt-1 font-mono tabular-nums text-xs text-[#6E6567]">
                                    {format!("{} · {:.0} {} (${:.2} USD)", tx.created_at, tx.amount, cur_lbl, tx.amount_usd)}
                                </div>
                            </div>
                        </div>

                        <div class="grid grid-cols-1 lg:grid-cols-2 gap-4">
                            <div class="bg-white border border-[#EAE3E1] rounded-2xl p-5 space-y-4">
                                <h2 class="text-sm font-bold text-[#1D191A]">{t.sman_order_info}</h2>
                                <dl class="grid grid-cols-2 gap-x-4 gap-y-3 text-xs">
                                    <div>
                                        <dt class="text-[#6E6567]">{t.drawer_email}</dt>
                                        <dd class="mt-0.5 font-medium text-[#1D191A] break-all">{tx.user_email}</dd>
                                    </div>
                                    <div>
                                        <dt class="text-[#6E6567]">{t.drawer_card}</dt>
                                        <dd class="mt-0.5 font-mono tabular-nums text-[#1D191A] break-all">
                                            {format!("{}****{} ({})", tx.card_bin, tx.card_last4, tx.card_country)}
                                        </dd>
                                    </div>
                                    <div>
                                        <dt class="text-[#6E6567]">{t.drawer_ip}</dt>
                                        <dd class="mt-0.5 font-mono tabular-nums text-[#1D191A] break-all">
                                            {format!("{} ({})", tx.ip_address, tx.ip_country)}
                                        </dd>
                                    </div>
                                    <div>
                                        <dt class="text-[#6E6567]">"City / Items"</dt>
                                        <dd class="mt-0.5 text-[#1D191A]">
                                            {format!("{} · {} pcs", if tx.delivery_city.is_empty() { "—" } else { tx.delivery_city.as_str() }, tx.items_count)}
                                        </dd>
                                    </div>
                                </dl>
                            </div>

                            <div class="bg-white border border-[#EAE3E1] rounded-2xl p-5 space-y-4">
                                <h2 class="text-sm font-bold text-[#1D191A]">{t.sman_risk_indicators}</h2>
                                <RiskBar score=tx.risk_score />
                                <div class="grid grid-cols-3 gap-2.5 text-xs">
                                    <div class="p-2.5 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7]">
                                        <div class="text-[11px] text-[#6E6567]">{t.drawer_ml_score}</div>
                                        <div class="font-mono font-bold text-[#1D191A]">{format!("{:.1}", tx.ml_score)}</div>
                                    </div>
                                    <div class="p-2.5 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7]">
                                        <div class="text-[11px] text-[#6E6567]">{t.drawer_rule_score}</div>
                                        <div class="font-mono font-bold text-[#1D191A]">{format!("{:.1}", tx.rule_score)}</div>
                                    </div>
                                    <div class="p-2.5 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7]">
                                        <div class="text-[11px] text-[#6E6567]">{t.drawer_velocity}</div>
                                        <div class="font-mono font-bold text-[#1D191A]">{tx.failed_attempts.max(tx.velocity_10m)}</div>
                                    </div>
                                </div>
                            </div>
                        </div>

                        <div class="grid grid-cols-1 lg:grid-cols-2 gap-4">
                            <div class="bg-[#FBF4F3] border border-[#EAE3E1] rounded-2xl p-5 space-y-3">
                                <h2 class="text-sm font-bold text-[#1D191A]">{t.sman_seller_risks}</h2>
                                {if sorted_reasons.is_empty() {
                                    view! {
                                        <div class="text-xs text-[#6E6567]">{t.drawer_no_reasons}</div>
                                    }.into_view()
                                } else {
                                    view! {
                                        <div class="space-y-2">
                                            {sorted_reasons
                                                .into_iter()
                                                .map(|r| {
                                                    let title = if lang == Lang::Ru { r.title_ru } else { r.title_en };
                                                    let desc = if lang == Lang::Ru { r.description_ru } else { r.description_en };
                                                    view! {
                                                        <div class="p-3 rounded-xl border border-[#EAE3E1] bg-white">
                                                            <div class="flex items-center justify-between gap-2 text-xs">
                                                                <div class="flex items-center gap-2">
                                                                    <span class="px-1.5 py-0.5 rounded bg-[#6B242B] text-white font-mono text-[10px] font-semibold">
                                                                        {r.source}
                                                                    </span>
                                                                    <span class="font-semibold text-[#1D191A]">{title}</span>
                                                                </div>
                                                                <span class="font-mono font-semibold text-[#1D191A]">
                                                                    {format!("+{:.1}", r.impact)}
                                                                </span>
                                                            </div>
                                                            <p class="mt-1 text-xs text-[#6E6567]">{desc}</p>
                                                        </div>
                                                    }
                                                })
                                                .collect_view()}
                                        </div>
                                    }.into_view()
                                }}
                            </div>

                            <div class="bg-white border border-[#EAE3E1] rounded-2xl p-5 space-y-3">
                                <h2 class="text-sm font-bold text-[#1D191A]">{t.sman_buyer_risks}</h2>
                                {if buyer_indicators.is_empty() {
                                    view! {
                                        <div class="text-xs text-[#6E6567]">{t.br_no_buyer_risks}</div>
                                    }.into_view()
                                } else {
                                    view! {
                                        <div class="space-y-2">
                                            {buyer_indicators
                                                .into_iter()
                                                .map(|(title, detail)| view! {
                                                    <div class="p-3 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7]">
                                                        <div class="text-xs font-semibold text-[#1D191A]">{title}</div>
                                                        <div class="mt-0.5 font-mono text-xs text-[#6E6567]">{detail}</div>
                                                    </div>
                                                })
                                                .collect_view()}
                                        </div>
                                    }.into_view()
                                }}
                            </div>
                        </div>

                        {move || {
                            error_msg.get().map(|err| view! {
                                <div class="px-4 py-2.5 rounded-xl bg-[#FBECEB] border border-[#F2C4C2] text-xs text-[#B92D2D]">
                                    {err}
                                </div>
                            })
                        }}

                        {move || {
                            saved_ok.get().then(|| view! {
                                <div class="px-4 py-2.5 rounded-xl bg-[#EDF7F0] border border-[#C6E6CF] text-xs text-[#216E39]">
                                    {texts(ctx.lang.get()).drawer_override_saved}
                                </div>
                            })
                        }}

                        <div class="sticky bottom-16 md:static z-20 bg-white/95 border border-[#EAE3E1] rounded-2xl p-3 sm:p-5 -mx-2 sm:mx-0 grid grid-cols-1 sm:flex sm:flex-wrap gap-2.5">
                            <button
                                type="button"
                                disabled=move || saving.get()
                                class="min-h-[44px] px-5 py-2.5 rounded-xl bg-[#216E39] text-white text-xs font-semibold hover:opacity-90 disabled:opacity-60 touch-manipulation"
                                on:click=move |_| apply_decision("APPROVE")
                            >
                                {t.sman_btn_approve}
                            </button>
                            <button
                                type="button"
                                disabled=move || saving.get()
                                class="min-h-[44px] px-5 py-2.5 rounded-xl bg-[#B92D2D] text-white text-xs font-semibold hover:opacity-90 disabled:opacity-60 touch-manipulation"
                                on:click=move |_| apply_decision("BLOCK")
                            >
                                {t.sman_btn_block}
                            </button>
                            <button
                                type="button"
                                disabled=move || saving.get()
                                class="min-h-[44px] px-5 py-2.5 rounded-xl border border-[#EAE3E1] bg-white hover:bg-[#FAF8F7] text-[#1D191A] text-xs font-semibold disabled:opacity-60 touch-manipulation"
                                on:click=move |_| apply_decision("REVIEW")
                            >
                                {t.sman_btn_hold}
                            </button>
                        </div>
                    </div>
                }.into_view()
            }}
        </div>
    }
}
