use leptos::*;

use crate::api;
use crate::app::AppContext;
use crate::components::ui::{download_csv_file, KpiCard, RiskBar, StatusBadge};
use crate::i18n::{category_label, texts, Lang};
use crate::types::{MetricsResponse, TransactionRecord};

fn format_short_time(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.len() >= 19 {
        let date = &trimmed[0..10];
        let time = &trimmed[11..19];
        format!("{date} {time}")
    } else {
        trimmed.to_string()
    }
}

#[component]
pub fn DashboardView() -> impl IntoView {
    let ctx = use_context::<AppContext>().expect("AppContext must be provided");

    let status_filter = create_rw_signal("ALL".to_string());
    let search_query = create_rw_signal(String::new());
    let metrics = create_rw_signal(Option::<MetricsResponse>::None);
    let transactions = create_rw_signal(Vec::<TransactionRecord>::new());
    let loading = create_rw_signal(true);
    let exporting = create_rw_signal(false);
    let error_msg = create_rw_signal(Option::<String>::None);
    let request_seq = create_rw_signal(0u64);

    // Fetch metrics whenever refresh_tick changes
    create_effect(move |_| {
        let _tick = ctx.refresh_tick.get();
        let Some(auth) = ctx.session.get() else {
            return;
        };
        let token = auth.id_token;
        spawn_local(async move {
            match api::get_metrics(&token).await {
                Ok(m) => metrics.set(Some(m)),
                Err(e) => error_msg.set(Some(e)),
            }
        });
    });

    // Fetch transactions whenever refresh_tick, status_filter, or search_query changes
    create_effect(move |_| {
        let _tick = ctx.refresh_tick.get();
        let status = status_filter.get();
        let search = search_query.get();
        let Some(auth) = ctx.session.get() else {
            return;
        };

        let seq = request_seq.get_untracked().wrapping_add(1);
        request_seq.set(seq);
        loading.set(true);
        error_msg.set(None);

        let token = auth.id_token;
        spawn_local(async move {
            let status_arg = if status == "ALL" {
                None
            } else {
                Some(status.as_str())
            };
            let search_arg = if search.trim().is_empty() {
                None
            } else {
                Some(search.trim())
            };

            let res = api::list_transactions(&token, status_arg, search_arg).await;
            if request_seq.get_untracked() != seq {
                return;
            }
            loading.set(false);
            match res {
                Ok(rows) => transactions.set(rows),
                Err(err) => error_msg.set(Some(err)),
            }
        });
    });

    let on_export_csv = move |_| {
        if exporting.get_untracked() {
            return;
        }
        let Some(auth) = ctx.session.get_untracked() else {
            return;
        };
        exporting.set(true);
        error_msg.set(None);
        let token = auth.id_token;
        spawn_local(async move {
            let res = api::export_transactions_csv(&token).await;
            exporting.set(false);
            match res {
                Ok(csv) => {
                    if let Err(err) = download_csv_file("veriflow_transactions.csv", &csv) {
                        error_msg.set(Some(err));
                    } else {
                        ctx.log_event("dashboard", "export_csv", "Exported transactions CSV");
                    }
                }
                Err(err) => error_msg.set(Some(err)),
            }
        });
    };

    let filter_buttons = ["ALL", "APPROVE", "REVIEW", "BLOCK"];

    view! {
        <div class="max-w-7xl mx-auto space-y-6">
            <div class="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
                <div>
                    <h1 class="text-xl font-semibold text-gray-900">
                        {move || texts(ctx.lang.get()).dash_title}
                    </h1>
                    <p class="mt-0.5 text-sm text-gray-500">
                        {move || texts(ctx.lang.get()).dash_subtitle}
                    </p>
                </div>

                <div class="flex items-center gap-2">
                    <button
                        type="button"
                        class="px-3 py-1.5 rounded-md border border-[#E5E7EB] bg-white hover:bg-gray-50 text-xs font-medium text-gray-700 transition-colors"
                        on:click=move |_| {
                            ctx.log_event("dashboard", "refresh", "Refreshed transaction queue");
                            ctx.trigger_refresh();
                        }
                    >
                        {move || texts(ctx.lang.get()).dash_refresh}
                    </button>
                    <button
                        type="button"
                        disabled=move || exporting.get()
                        class="px-3 py-1.5 rounded-md bg-gray-900 hover:bg-gray-800 text-xs font-medium text-white disabled:opacity-60 transition-colors"
                        on:click=on_export_csv
                    >
                        {move || texts(ctx.lang.get()).dash_export_csv}
                    </button>
                </div>
            </div>

            <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
                <KpiCard
                    label=Signal::derive(move || texts(ctx.lang.get()).dash_kpi_total.to_string())
                    value=Signal::derive(move || {
                        metrics
                            .get()
                            .map(|m| m.total_checked.to_string())
                            .unwrap_or_else(|| "—".to_string())
                    })
                    subtext=Signal::derive(move || {
                        let t = texts(ctx.lang.get());
                        metrics
                            .get()
                            .map(|m| format!("{}: {} · {}: {}", t.dash_filter_approve, m.approved_count, t.dash_filter_review, m.review_count))
                            .unwrap_or_default()
                    })
                />
                <KpiCard
                    label=Signal::derive(move || texts(ctx.lang.get()).dash_kpi_blocked.to_string())
                    value=Signal::derive(move || {
                        metrics
                            .get()
                            .map(|m| m.blocked_count.to_string())
                            .unwrap_or_else(|| "—".to_string())
                    })
                    subtext=Signal::derive(move || {
                        let lang = ctx.lang.get();
                        metrics
                            .get()
                            .map(|m| {
                                if lang == Lang::Ru {
                                    format!("Ср. риск: {:.1}", m.avg_risk_score)
                                } else {
                                    format!("Avg risk: {:.1}", m.avg_risk_score)
                                }
                            })
                            .unwrap_or_default()
                    })
                />
                <KpiCard
                    label=Signal::derive(move || texts(ctx.lang.get()).dash_kpi_prevented.to_string())
                    value=Signal::derive(move || {
                        metrics
                            .get()
                            .map(|m| format!("${:.2}", m.prevented_loss_usd))
                            .unwrap_or_else(|| "—".to_string())
                    })
                />
                <KpiCard
                    label=Signal::derive(move || texts(ctx.lang.get()).dash_kpi_latency.to_string())
                    value=Signal::derive(move || {
                        metrics
                            .get()
                            .map(|m| format!("{:.2} ms", m.avg_latency_ms))
                            .unwrap_or_else(|| "—".to_string())
                    })
                    subtext=Signal::derive(move || {
                        let t = texts(ctx.lang.get());
                        metrics
                            .get()
                            .map(|m| format!("{}: {:.3}", t.dash_kpi_roc_auc, m.ml_roc_auc))
                            .unwrap_or_default()
                    })
                />
            </div>

            {move || {
                error_msg.get().map(|err| view! {
                    <div class="px-4 py-2.5 rounded-md bg-[#FEF2F2] border border-[#FECACA] text-xs text-[#B91C1C]">
                        {err}
                    </div>
                })
            }}

            <div class="bg-white border border-[#E5E7EB] rounded-lg overflow-hidden">
                <div class="p-4 border-b border-[#E5E7EB] flex flex-col md:flex-row md:items-center md:justify-between gap-3">
                    <div class="inline-flex flex-wrap items-center gap-1 p-1 bg-[#F9FAFB] border border-[#E5E7EB] rounded-md">
                        {filter_buttons
                            .into_iter()
                            .map(|code| {
                                view! {
                                    <button
                                        type="button"
                                        class=move || {
                                            if status_filter.get() == code {
                                                "px-3 py-1 rounded text-xs font-medium bg-white text-gray-900 border border-[#E5E7EB]"
                                            } else {
                                                "px-3 py-1 rounded text-xs font-medium text-gray-600 hover:text-gray-900"
                                            }
                                        }
                                        on:click=move |_| {
                                            status_filter.set(code.to_string());
                                            ctx.log_event("dashboard", "filter_status", format!("Filter: {code}"));
                                        }
                                    >
                                        {move || {
                                            let t = texts(ctx.lang.get());
                                            match code {
                                                "APPROVE" => t.dash_filter_approve,
                                                "REVIEW" => t.dash_filter_review,
                                                "BLOCK" => t.dash_filter_block,
                                                _ => t.dash_filter_all,
                                            }
                                        }}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>

                    <div class="w-full md:w-72">
                        <input
                            type="text"
                            class="w-full px-3 py-1.5 text-sm bg-white border border-[#E5E7EB] rounded-md focus:outline-none focus:border-gray-900"
                            placeholder=move || texts(ctx.lang.get()).dash_search_placeholder
                            prop:value=move || search_query.get()
                            on:input=move |ev| search_query.set(event_target_value(&ev))
                            on:change=move |_| {
                                let q = search_query.get_untracked();
                                if !q.trim().is_empty() {
                                    ctx.log_event("dashboard", "search", format!("Search: {}", q.trim()));
                                }
                            }
                        />
                    </div>
                </div>

                <div class="overflow-x-auto">
                    <table class="w-full text-left border-collapse">
                        <thead>
                            <tr class="bg-[#F9FAFB] border-b border-[#E5E7EB] text-[11px] font-medium text-gray-500 uppercase tracking-wider">
                                <th class="py-2.5 px-4">{move || texts(ctx.lang.get()).dash_col_id}</th>
                                <th class="py-2.5 px-4">{move || texts(ctx.lang.get()).dash_col_customer}</th>
                                <th class="py-2.5 px-4">{move || texts(ctx.lang.get()).dash_col_amount}</th>
                                <th class="py-2.5 px-4">{move || texts(ctx.lang.get()).dash_col_network}</th>
                                <th class="py-2.5 px-4">{move || texts(ctx.lang.get()).dash_col_risk}</th>
                                <th class="py-2.5 px-4">{move || texts(ctx.lang.get()).dash_col_verdict}</th>
                                <th class="py-2.5 px-4 text-right">{move || texts(ctx.lang.get()).dash_col_time}</th>
                            </tr>
                        </thead>
                        <tbody class="divide-y divide-[#E5E7EB] text-sm">
                            {move || {
                                let lang = ctx.lang.get();
                                let t = texts(lang);
                                if loading.get() && transactions.get().is_empty() {
                                    return view! {
                                        <tr>
                                            <td colspan="7" class="py-10 px-4 text-center text-sm text-gray-500">
                                                {t.loading}
                                            </td>
                                        </tr>
                                    }.into_view();
                                }

                                let list = transactions.get();
                                if list.is_empty() {
                                    return view! {
                                        <tr>
                                            <td colspan="7" class="py-10 px-4 text-center text-sm text-gray-500">
                                                {t.dash_empty}
                                            </td>
                                        </tr>
                                    }.into_view();
                                }

                                list.into_iter()
                                    .map(|tx| {
                                        let tx_for_click = tx.clone();
                                        let short_id = if tx.id.len() > 10 {
                                            format!("{}...", &tx.id[..10])
                                        } else {
                                            tx.id.clone()
                                        };
                                        let show_usd = tx.currency.to_uppercase() != "USD";
                                        let cat = category_label(lang, &tx.merchant_category);
                                        let short_time = format_short_time(&tx.created_at);
                                        let geo_label = if lang == Lang::Ru { "ГЕО" } else { "GEO" };

                                        view! {
                                            <tr
                                                class="hover:bg-[#F9FAFB] cursor-pointer transition-colors"
                                                on:click=move |_| {
                                                    ctx.log_event(
                                                        "dashboard",
                                                        "inspect_transaction",
                                                        format!("Opened transaction {}", tx_for_click.id),
                                                    );
                                                    ctx.selected_tx.set(Some(tx_for_click.clone()));
                                                }
                                            >
                                                <td class="py-3 px-4 align-middle">
                                                    <div class="font-mono tabular-nums text-xs font-medium text-gray-900">
                                                        {short_id}
                                                    </div>
                                                    <div class="text-[11px] text-gray-500">
                                                        {cat}
                                                    </div>
                                                </td>
                                                <td class="py-3 px-4 align-middle">
                                                    <div class="text-xs font-medium text-gray-900">
                                                        {tx.user_email.clone()}
                                                    </div>
                                                    <div class="font-mono tabular-nums text-[11px] text-gray-500">
                                                        {format!("{}****{} ({})", tx.card_bin, tx.card_last4, tx.card_country)}
                                                    </div>
                                                </td>
                                                <td class="py-3 px-4 align-middle">
                                                    <div class="font-mono tabular-nums text-xs font-medium text-gray-900">
                                                        {format!("{:.2} {}", tx.amount, tx.currency)}
                                                    </div>
                                                    {show_usd.then(|| view! {
                                                        <div class="font-mono tabular-nums text-[11px] text-gray-500">
                                                            {format!("${:.2} USD", tx.amount_usd)}
                                                        </div>
                                                    })}
                                                </td>
                                                <td class="py-3 px-4 align-middle">
                                                    <div class="font-mono tabular-nums text-xs text-gray-800">
                                                        {format!("{} · {}", tx.ip_address, tx.ip_country)}
                                                    </div>
                                                    {tx.geo_mismatch.then(|| view! {
                                                        <span class="inline-block mt-0.5 px-1.5 py-0.5 rounded bg-[#FFFBEB] text-[#B45309] border border-[#FDE68A] font-mono text-[10px] font-medium">
                                                            {geo_label}
                                                        </span>
                                                    })}
                                                </td>
                                                <td class="py-3 px-4 align-middle">
                                                    <RiskBar score=tx.risk_score />
                                                </td>
                                                <td class="py-3 px-4 align-middle">
                                                    <div class="flex items-center gap-1.5">
                                                        <StatusBadge status=tx.final_status.clone() />
                                                        {tx.is_overridden.then(|| view! {
                                                            <span class="text-[10px] font-medium text-gray-500 border border-[#E5E7EB] rounded px-1 py-0.5 bg-[#F9FAFB]">
                                                                {t.drawer_overridden_badge}
                                                            </span>
                                                        })}
                                                    </div>
                                                </td>
                                                <td class="py-3 px-4 align-middle text-right font-mono tabular-nums text-xs text-gray-500 whitespace-nowrap">
                                                    {short_time}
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
