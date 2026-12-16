use leptos::*;

use crate::api;
use crate::app::{AppContext, AppPage};
use crate::components::ui::{KpiCard, RiskBar, StatusBadge};
use crate::i18n::{texts, Lang};
use crate::types::{MetricsResponse, TransactionRecord};

#[component]
pub fn SellerOverviewView() -> impl IntoView {
    let ctx = use_context::<AppContext>().expect("AppContext must be provided");

    let metrics = create_rw_signal(Option::<MetricsResponse>::None);
    let suspicious = create_rw_signal(Vec::<TransactionRecord>::new());
    let loading = create_rw_signal(true);
    let error_msg = create_rw_signal(Option::<String>::None);

    create_effect(move |_| {
        let _tick = ctx.refresh_tick.get();
        let Some(auth) = ctx.session.get() else {
            return;
        };
        loading.set(true);
        error_msg.set(None);

        let token = auth.id_token;
        spawn_local(async move {
            let m_res = api::get_metrics(&token).await;
            let t_res = api::list_transactions(&token, None, None).await;
            loading.set(false);
            match m_res {
                Ok(m) => metrics.set(Some(m)),
                Err(e) => error_msg.set(Some(e)),
            }
            if let Ok(rows) = t_res {
                let filtered: Vec<TransactionRecord> = rows
                    .into_iter()
                    .filter(|r| r.final_status != "APPROVE")
                    .take(5)
                    .collect();
                suspicious.set(filtered);
            }
        });
    });

    view! {
        <div class="space-y-6 pb-24 md:pb-10">
            <div class="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
                <div>
                    <h1 class="text-xl font-bold text-[#1D191A]">
                        {move || texts(ctx.lang.get()).sover_title}
                    </h1>
                    <p class="mt-0.5 text-sm text-[#6E6567]">
                        {move || texts(ctx.lang.get()).sover_subtitle}
                    </p>
                </div>

                <button
                    type="button"
                    class="min-h-[44px] w-full sm:w-auto px-4 py-2.5 rounded-xl bg-[#6B242B] hover:bg-[#561C22] text-xs font-semibold text-white self-start sm:self-auto touch-manipulation"
                    on:click=move |_| ctx.show_seller_sim.set(true)
                >
                    {move || texts(ctx.lang.get()).stx_new_test}
                </button>
            </div>

            {move || {
                error_msg.get().map(|err| view! {
                    <div class="px-4 py-2.5 rounded-xl bg-[#FBECEB] border border-[#F2C4C2] text-xs text-[#B92D2D]">
                        {err}
                    </div>
                })
            }}

            <div class="grid grid-cols-2 lg:grid-cols-4 gap-3 sm:gap-4">
                <KpiCard
                    label=Signal::derive(move || texts(ctx.lang.get()).sover_kpi_checked.to_string())
                    value=Signal::derive(move || {
                        metrics.get().map(|m| m.total_checked.to_string()).unwrap_or_else(|| "—".to_string())
                    })
                    subtext=Signal::derive(move || {
                        metrics
                            .get()
                            .map(|m| format!("{:.2} ms · AUC {:.3}", m.avg_latency_ms, m.ml_roc_auc))
                            .unwrap_or_default()
                    })
                />
                <KpiCard
                    label=Signal::derive(move || texts(ctx.lang.get()).sover_kpi_review.to_string())
                    value=Signal::derive(move || {
                        metrics.get().map(|m| m.review_count.to_string()).unwrap_or_else(|| "—".to_string())
                    })
                />
                <KpiCard
                    label=Signal::derive(move || texts(ctx.lang.get()).sover_kpi_blocked.to_string())
                    value=Signal::derive(move || {
                        metrics.get().map(|m| m.blocked_count.to_string()).unwrap_or_else(|| "—".to_string())
                    })
                    subtext=Signal::derive(move || {
                        metrics
                            .get()
                            .map(|m| format!("${:.0} saved", m.prevented_loss_usd))
                            .unwrap_or_default()
                    })
                />
                <KpiCard
                    label=Signal::derive(move || texts(ctx.lang.get()).sover_kpi_needs_review.to_string())
                    value=Signal::derive(move || {
                        metrics.get().map(|m| m.needs_review_count.to_string()).unwrap_or_else(|| "—".to_string())
                    })
                />
            </div>

            <div class="grid grid-cols-1 lg:grid-cols-12 gap-5">
                <div class="lg:col-span-7 bg-white border border-[#EAE3E1] rounded-2xl p-5 space-y-4">
                    <div class="flex items-center justify-between gap-2">
                        <h2 class="text-sm font-bold text-[#1D191A]">
                            {move || texts(ctx.lang.get()).sover_chart_activity}
                        </h2>
                        <div class="flex items-center gap-3 text-[11px] text-[#6E6567]">
                            <span class="inline-flex items-center gap-1">
                                <span class="w-2.5 h-2.5 rounded-full bg-[#216E39]"></span>
                                {move || texts(ctx.lang.get()).dash_filter_approve}
                            </span>
                            <span class="inline-flex items-center gap-1">
                                <span class="w-2.5 h-2.5 rounded-full bg-[#B56A10]"></span>
                                {move || texts(ctx.lang.get()).dash_filter_review}
                            </span>
                            <span class="inline-flex items-center gap-1">
                                <span class="w-2.5 h-2.5 rounded-full bg-[#B92D2D]"></span>
                                {move || texts(ctx.lang.get()).dash_filter_block}
                            </span>
                        </div>
                    </div>

                    <div class="w-full">
                        {move || {
                            let points = metrics
                                .get()
                                .map(|m| m.daily_activity)
                                .unwrap_or_default();
                            if points.is_empty() {
                                return view! {
                                    <div class="py-10 text-center text-xs text-[#6E6567]">
                                        {texts(ctx.lang.get()).loading}
                                    </div>
                                }.into_view();
                            }

                            let max_total = points
                                .iter()
                                .map(|p| p.approved + p.review + p.blocked)
                                .max()
                                .unwrap_or(1)
                                .max(1) as f64;

                            view! {
                                <svg class="w-full h-auto" viewBox="0 0 460 165">
                                    {points
                                        .into_iter()
                                        .take(7)
                                        .enumerate()
                                        .map(|(idx, pt)| {
                                            let x = 24 + idx * 62;
                                            let scale = 110.0 / max_total;
                                            let h_a = (pt.approved as f64) * scale;
                                            let h_r = (pt.review as f64) * scale;
                                            let h_b = (pt.blocked as f64) * scale;
                                            let y_a = 132.0 - h_a;
                                            let y_r = y_a - h_r;
                                            let y_b = y_r - h_b;
                                            view! {
                                                <g>
                                                    <rect x=x y=format!("{y_a:.1}") width="28" height=format!("{h_a:.1}") rx="3" fill="#216E39" />
                                                    <rect x=x y=format!("{y_r:.1}") width="28" height=format!("{h_r:.1}") rx="3" fill="#B56A10" />
                                                    <rect x=x y=format!("{y_b:.1}") width="28" height=format!("{h_b:.1}") rx="3" fill="#B92D2D" />
                                                    <text x=x + 14 y="152" text-anchor="middle" font-size="10" fill="#6E6567">
                                                        {pt.label}
                                                    </text>
                                                </g>
                                            }
                                        })
                                        .collect_view()}
                                </svg>
                            }.into_view()
                        }}
                    </div>
                </div>

                <div class="lg:col-span-5 bg-white border border-[#EAE3E1] rounded-2xl p-5 space-y-4">
                    <h2 class="text-sm font-bold text-[#1D191A]">
                        {move || texts(ctx.lang.get()).sover_chart_decisions}
                    </h2>

                    {move || {
                        let t = texts(ctx.lang.get());
                        let Some(m) = metrics.get() else {
                            return view! {
                                <div class="py-10 text-center text-xs text-[#6E6567]">{t.loading}</div>
                            }.into_view();
                        };

                        let total = m.total_checked.max(1) as f64;
                        let r = 46.0_f64;
                        let circ = 2.0 * std::f64::consts::PI * r;
                        let len_a = (m.approved_count as f64 / total) * circ;
                        let len_r = (m.review_count as f64 / total) * circ;
                        let len_b = (m.blocked_count as f64 / total) * circ;

                        view! {
                            <div class="flex items-center gap-6 flex-wrap">
                                <svg width="132" height="132" viewBox="0 0 132 132">
                                    <circle
                                        cx="66" cy="66" r="46" fill="none" stroke="#216E39" stroke-width="16"
                                        stroke-dasharray=format!("{len_a:.2} {:.2}", circ - len_a)
                                        transform="rotate(-90 66 66)"
                                    />
                                    <circle
                                        cx="66" cy="66" r="46" fill="none" stroke="#B56A10" stroke-width="16"
                                        stroke-dasharray=format!("{len_r:.2} {:.2}", circ - len_r)
                                        stroke-dashoffset=format!("-{len_a:.2}")
                                        transform="rotate(-90 66 66)"
                                    />
                                    <circle
                                        cx="66" cy="66" r="46" fill="none" stroke="#B92D2D" stroke-width="16"
                                        stroke-dasharray=format!("{len_b:.2} {:.2}", circ - len_b)
                                        stroke-dashoffset=format!("-{:.2}", len_a + len_r)
                                        transform="rotate(-90 66 66)"
                                    />
                                    <text x="66" y="71" text-anchor="middle" font-size="18" font-weight="700" fill="#1D191A">
                                        {m.total_checked}
                                    </text>
                                </svg>

                                <div class="space-y-2 text-xs font-mono tabular-nums">
                                    <div class="text-[#216E39]">{format!("{}: {}", t.dash_filter_approve, m.approved_count)}</div>
                                    <div class="text-[#B56A10]">{format!("{}: {}", t.dash_filter_review, m.review_count)}</div>
                                    <div class="text-[#B92D2D]">{format!("{}: {}", t.dash_filter_block, m.blocked_count)}</div>
                                </div>
                            </div>
                        }.into_view()
                    }}
                </div>
            </div>

            <div class="bg-white border border-[#EAE3E1] rounded-2xl overflow-hidden">
                <div class="px-5 py-4 border-b border-[#EAE3E1] flex items-center justify-between gap-2">
                    <h2 class="text-sm font-bold text-[#1D191A]">
                        {move || texts(ctx.lang.get()).sover_recent_suspicious}
                    </h2>
                    <button
                        type="button"
                        class="min-h-[44px] px-2 text-xs font-semibold text-[#6B242B] hover:underline touch-manipulation shrink-0"
                        on:click=move |_| ctx.navigate(AppPage::SellerTransactions)
                    >
                        {move || texts(ctx.lang.get()).sover_view_all}
                    </button>
                </div>

                <div class="md:hidden divide-y divide-[#EAE3E1]">
                    {move || {
                        let lang = ctx.lang.get();
                        let t = texts(lang);
                        if loading.get() && suspicious.get().is_empty() {
                            return view! {
                                <div class="py-8 px-4 text-center text-xs text-[#6E6567]">{t.loading}</div>
                            }.into_view();
                        }
                        let rows = suspicious.get();
                        if rows.is_empty() {
                            return view! {
                                <div class="py-8 px-4 text-center text-xs text-[#6E6567]">{t.dash_empty}</div>
                            }.into_view();
                        }
                        rows.into_iter()
                            .map(|tx| {
                                let tx_click = tx.clone();
                                let display_order = if tx.order_number.is_empty() {
                                    tx.id.clone()
                                } else {
                                    tx.order_number.clone()
                                };
                                let city_label = if tx.delivery_city.is_empty() {
                                    tx.ip_country.clone()
                                } else {
                                    tx.delivery_city.clone()
                                };
                                let amt_cur = if tx.currency == "KGS" && lang == Lang::Ru {
                                    "сом".to_string()
                                } else {
                                    tx.currency.clone()
                                };
                                view! {
                                    <div
                                        class="p-4 space-y-2.5 hover:bg-[#FAF8F7] cursor-pointer touch-manipulation"
                                        on:click=move |_| ctx.open_manual_review(tx_click.clone())
                                    >
                                        <div class="flex items-center justify-between gap-2">
                                            <span class="font-mono tabular-nums text-xs font-semibold text-[#1D191A] break-all">
                                                {display_order}
                                            </span>
                                            <StatusBadge status=tx.final_status />
                                        </div>
                                        <div class="flex items-center justify-between gap-2 text-xs">
                                            <div class="min-w-0">
                                                <div class="font-medium text-[#1D191A] break-all">{tx.user_email}</div>
                                                <div class="text-[11px] text-[#6E6567]">{city_label}</div>
                                            </div>
                                            <div class="font-mono tabular-nums font-semibold text-[#1D191A] shrink-0">
                                                {format!("{:.0} {}", tx.amount, amt_cur)}
                                            </div>
                                        </div>
                                        <RiskBar score=tx.risk_score />
                                    </div>
                                }
                            })
                            .collect_view()
                    }}
                </div>

                <div class="hidden md:block overflow-x-auto">
                    <table class="w-full text-left border-collapse">
                        <thead>
                            <tr class="bg-[#FAF8F7] border-b border-[#EAE3E1] text-[11px] font-semibold text-[#6E6567] uppercase tracking-wider">
                                <th class="py-2.5 px-4">{move || texts(ctx.lang.get()).dash_col_id}</th>
                                <th class="py-2.5 px-4">{move || texts(ctx.lang.get()).dash_col_customer}</th>
                                <th class="py-2.5 px-4">{move || texts(ctx.lang.get()).dash_col_amount}</th>
                                <th class="py-2.5 px-4">{move || texts(ctx.lang.get()).dash_col_risk}</th>
                                <th class="py-2.5 px-4">{move || texts(ctx.lang.get()).dash_col_verdict}</th>
                            </tr>
                        </thead>
                        <tbody class="divide-y divide-[#EAE3E1] text-xs">
                            {move || {
                                let lang = ctx.lang.get();
                                let t = texts(lang);
                                if loading.get() && suspicious.get().is_empty() {
                                    return view! {
                                        <tr><td colspan="5" class="py-8 text-center text-[#6E6567]">{t.loading}</td></tr>
                                    }.into_view();
                                }
                                let rows = suspicious.get();
                                if rows.is_empty() {
                                    return view! {
                                        <tr><td colspan="5" class="py-8 text-center text-[#6E6567]">{t.dash_empty}</td></tr>
                                    }.into_view();
                                }
                                rows.into_iter()
                                    .map(|tx| {
                                        let tx_click = tx.clone();
                                        let display_order = if tx.order_number.is_empty() {
                                            tx.id.clone()
                                        } else {
                                            tx.order_number.clone()
                                        };
                                        let city_label = if tx.delivery_city.is_empty() {
                                            tx.ip_country.clone()
                                        } else {
                                            tx.delivery_city.clone()
                                        };
                                        let amt_cur = if tx.currency == "KGS" && lang == Lang::Ru {
                                            "сом".to_string()
                                        } else {
                                            tx.currency.clone()
                                        };
                                        view! {
                                            <tr
                                                class="hover:bg-[#FAF8F7] cursor-pointer"
                                                on:click=move |_| ctx.open_manual_review(tx_click.clone())
                                            >
                                                <td class="py-3 px-4 font-mono tabular-nums font-semibold text-[#1D191A]">
                                                    {display_order}
                                                </td>
                                                <td class="py-3 px-4">
                                                    <div class="font-medium text-[#1D191A]">{tx.user_email}</div>
                                                    <div class="text-[11px] text-[#6E6567]">{city_label}</div>
                                                </td>
                                                <td class="py-3 px-4 font-mono tabular-nums font-medium text-[#1D191A]">
                                                    {format!("{:.0} {}", tx.amount, amt_cur)}
                                                </td>
                                                <td class="py-3 px-4">
                                                    <RiskBar score=tx.risk_score />
                                                </td>
                                                <td class="py-3 px-4">
                                                    <StatusBadge status=tx.final_status />
                                                </td>
                                            </tr>
                                        }
                                    })
                                    .collect_view()
                            }}
                        </tbody>
                    </table>
                </div>
            </div>
        </div>
    }
}
