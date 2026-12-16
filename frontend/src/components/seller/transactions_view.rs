use leptos::*;

use crate::api;
use crate::app::AppContext;
use crate::components::ui::{download_csv_file, RiskBar, StatusBadge};
use crate::i18n::{texts, Lang};
use crate::types::TransactionRecord;

#[component]
pub fn SellerTransactionsView() -> impl IntoView {
    let ctx = use_context::<AppContext>().expect("AppContext must be provided");

    let status_filter = create_rw_signal("ALL".to_string());
    let search_query = create_rw_signal(String::new());
    let min_risk_filter = create_rw_signal("ALL".to_string());
    let all_rows = create_rw_signal(Vec::<TransactionRecord>::new());
    let loading = create_rw_signal(true);
    let exporting = create_rw_signal(false);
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
            let res = api::list_transactions(&token, None, None).await;
            loading.set(false);
            match res {
                Ok(rows) => all_rows.set(rows),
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
        let token = auth.id_token;
        spawn_local(async move {
            let res = api::export_transactions_csv(&token).await;
            exporting.set(false);
            match res {
                Ok(csv) => {
                    if let Err(err) = download_csv_file("veriflow_orders.csv", &csv) {
                        error_msg.set(Some(err));
                    } else {
                        ctx.log_event("seller_transactions", "export_csv", "Exported orders CSV");
                    }
                }
                Err(err) => error_msg.set(Some(err)),
            }
        });
    };

    let filter_buttons = ["ALL", "APPROVE", "REVIEW", "BLOCK"];

    view! {
        <div class="space-y-6 pb-24 md:pb-10">
            <div class="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
                <div>
                    <h1 class="text-xl font-bold text-[#1D191A]">
                        {move || texts(ctx.lang.get()).stx_title}
                    </h1>
                    <p class="mt-0.5 text-sm text-[#6E6567]">
                        {move || texts(ctx.lang.get()).stx_subtitle}
                    </p>
                </div>

                <div class="grid grid-cols-2 sm:flex sm:items-center gap-2">
                    <button
                        type="button"
                        disabled=move || exporting.get()
                        class="min-h-[44px] px-3.5 py-2.5 rounded-xl border border-[#EAE3E1] bg-white hover:bg-[#FAF8F7] text-xs font-medium text-[#1D191A] touch-manipulation"
                        on:click=on_export_csv
                    >
                        {move || texts(ctx.lang.get()).dash_export_csv}
                    </button>
                    <button
                        type="button"
                        class="min-h-[44px] px-4 py-2.5 rounded-xl bg-[#6B242B] hover:bg-[#561C22] text-xs font-semibold text-white touch-manipulation"
                        on:click=move |_| ctx.show_seller_sim.set(true)
                    >
                        {move || texts(ctx.lang.get()).stx_new_test}
                    </button>
                </div>
            </div>

            {move || {
                error_msg.get().map(|err| view! {
                    <div class="px-4 py-2.5 rounded-xl bg-[#FBECEB] border border-[#F2C4C2] text-xs text-[#B92D2D]">
                        {err}
                    </div>
                })
            }}

            <div class="bg-white border border-[#EAE3E1] rounded-2xl overflow-hidden">
                <div class="p-4 border-b border-[#EAE3E1] space-y-3">
                    <div class="flex overflow-x-auto whitespace-nowrap gap-1 p-1 bg-[#FAF8F7] border border-[#EAE3E1] rounded-xl max-w-full">
                        {filter_buttons
                            .into_iter()
                            .map(|code| {
                                view! {
                                    <button
                                        type="button"
                                        class=move || {
                                            if status_filter.get() == code {
                                                "min-h-[44px] shrink-0 px-3 py-1.5 rounded-lg text-xs font-semibold bg-white text-[#1D191A] border border-[#EAE3E1] touch-manipulation"
                                            } else {
                                                "min-h-[44px] shrink-0 px-3 py-1.5 rounded-lg text-xs font-medium text-[#6E6567] touch-manipulation"
                                            }
                                        }
                                        on:click=move |_| status_filter.set(code.to_string())
                                    >
                                        {move || {
                                            let t = texts(ctx.lang.get());
                                            let rows = all_rows.get();
                                            let count = if code == "ALL" {
                                                rows.len()
                                            } else {
                                                rows.iter().filter(|r| r.final_status == code).count()
                                            };
                                            let lbl = match code {
                                                "APPROVE" => t.dash_filter_approve,
                                                "REVIEW" => t.dash_filter_review,
                                                "BLOCK" => t.dash_filter_block,
                                                _ => t.dash_filter_all,
                                            };
                                            format!("{lbl} ({count})")
                                        }}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>

                    <div class="flex flex-col md:flex-row gap-2.5">
                        <input
                            type="text"
                            class="w-full md:flex-1 h-11 px-3 py-1.5 text-base md:text-sm bg-white border border-[#EAE3E1] rounded-xl focus:outline-none focus:border-[#6B242B]"
                            placeholder=move || texts(ctx.lang.get()).dash_search_placeholder
                            prop:value=move || search_query.get()
                            on:input=move |ev| search_query.set(event_target_value(&ev))
                        />

                        <select
                            class="h-11 px-3 py-1.5 text-base md:text-sm bg-white border border-[#EAE3E1] rounded-xl"
                            prop:value=move || min_risk_filter.get()
                            on:change=move |ev| min_risk_filter.set(event_target_value(&ev))
                        >
                            <option value="ALL">{move || texts(ctx.lang.get()).stx_filter_risk}</option>
                            <option value="40">"≥ 40%"</option>
                            <option value="70">"≥ 70%"</option>
                        </select>

                        <button
                            type="button"
                            class="min-h-[44px] px-4 py-2 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7] text-xs font-medium text-[#6E6567] touch-manipulation"
                            on:click=move |_| {
                                status_filter.set("ALL".to_string());
                                search_query.set(String::new());
                                min_risk_filter.set("ALL".to_string());
                            }
                        >
                            {move || texts(ctx.lang.get()).stx_filter_reset}
                        </button>
                    </div>
                </div>

                {move || {
                    let lang = ctx.lang.get();
                    let t = texts(lang);
                    if loading.get() && all_rows.get().is_empty() {
                        return view! {
                            <div class="py-10 text-center text-xs text-[#6E6567]">{t.loading}</div>
                        }.into_view();
                    }

                    let st = status_filter.get();
                    let q = search_query.get().trim().to_lowercase();
                    let min_risk: f64 = min_risk_filter.get().parse::<f64>().unwrap_or(0.0);

                    let filtered: Vec<TransactionRecord> = all_rows
                        .get()
                        .into_iter()
                        .filter(|tx| {
                            if st != "ALL" && tx.final_status != st {
                                return false;
                            }
                            if tx.risk_score < min_risk {
                                return false;
                            }
                            if !q.is_empty() {
                                let hay = format!(
                                    "{} {} {} {} {}",
                                    tx.order_number,
                                    tx.id,
                                    tx.user_email,
                                    tx.delivery_city,
                                    tx.ip_address
                                )
                                .to_lowercase();
                                if !hay.contains(&q) {
                                    return false;
                                }
                            }
                            true
                        })
                        .collect();

                    if filtered.is_empty() {
                        return view! {
                            <div class="py-10 text-center text-xs text-[#6E6567]">{t.dash_empty}</div>
                        }.into_view();
                    }

                    let mobile_cards = filtered
                        .iter()
                        .cloned()
                        .map(|tx| {
                            let tx_click = tx.clone();
                            let display_id = if tx.order_number.is_empty() {
                                tx.id.chars().take(10).collect::<String>()
                            } else {
                                tx.order_number.clone()
                            };
                            let cur_lbl = if tx.currency == "KGS" && lang == Lang::Ru {
                                "сом".to_string()
                            } else {
                                tx.currency.clone()
                            };
                            let city_or_country = if tx.delivery_city.is_empty() {
                                tx.ip_country.clone()
                            } else {
                                tx.delivery_city.clone()
                            };
                            let short_date = tx.created_at.chars().take(10).collect::<String>();

                            view! {
                                <div
                                    class="p-4 space-y-2.5 hover:bg-[#FAF8F7] cursor-pointer touch-manipulation"
                                    on:click=move |_| ctx.open_manual_review(tx_click.clone())
                                >
                                    <div class="flex items-center justify-between gap-2">
                                        <span class="font-mono tabular-nums text-xs font-semibold text-[#1D191A] break-all">
                                            {display_id}
                                        </span>
                                        <StatusBadge status=tx.final_status />
                                    </div>
                                    <div class="flex items-start justify-between gap-2 text-xs">
                                        <div class="min-w-0">
                                            <div class="font-medium text-[#1D191A] break-all">{tx.user_email}</div>
                                            <div class="font-mono text-[11px] text-[#6E6567] break-all">
                                                {format!("{} ({}) · {}", tx.ip_address, tx.ip_country, city_or_country)}
                                            </div>
                                        </div>
                                        <div class="text-right shrink-0">
                                            <div class="font-mono tabular-nums font-semibold text-[#1D191A]">
                                                {format!("{:.0} {}", tx.amount, cur_lbl)}
                                            </div>
                                            <div class="font-mono tabular-nums text-[11px] text-[#6E6567]">
                                                {short_date}
                                            </div>
                                        </div>
                                    </div>
                                    <RiskBar score=tx.risk_score />
                                </div>
                            }
                        })
                        .collect_view();

                    let desktop_rows = filtered
                        .into_iter()
                        .map(|tx| {
                            let tx_click = tx.clone();
                            let display_id = if tx.order_number.is_empty() {
                                tx.id.chars().take(10).collect::<String>()
                            } else {
                                tx.order_number.clone()
                            };
                            let cur_lbl = if tx.currency == "KGS" && lang == Lang::Ru {
                                "сом".to_string()
                            } else {
                                tx.currency.clone()
                            };
                            let city_or_country = if tx.delivery_city.is_empty() {
                                tx.ip_country.clone()
                            } else {
                                tx.delivery_city.clone()
                            };
                            let short_date = tx.created_at.chars().take(10).collect::<String>();

                            view! {
                                <tr
                                    class="hover:bg-[#FAF8F7] cursor-pointer"
                                    on:click=move |_| ctx.open_manual_review(tx_click.clone())
                                >
                                    <td class="py-3 px-4 font-mono tabular-nums font-semibold text-[#1D191A]">
                                        {display_id}
                                    </td>
                                    <td class="py-3 px-4">
                                        <div class="font-medium text-[#1D191A]">{tx.user_email}</div>
                                        <div class="font-mono text-[11px] text-[#6E6567]">
                                            {format!("{}****{}", tx.card_bin, tx.card_last4)}
                                        </div>
                                    </td>
                                    <td class="py-3 px-4 font-mono tabular-nums font-medium text-[#1D191A]">
                                        {format!("{:.0} {}", tx.amount, cur_lbl)}
                                    </td>
                                    <td class="py-3 px-4">
                                        <div class="font-mono tabular-nums text-[#1D191A]">
                                            {format!("{} ({})", tx.ip_address, tx.ip_country)}
                                        </div>
                                        <div class="text-[11px] text-[#6E6567]">{city_or_country}</div>
                                    </td>
                                    <td class="py-3 px-4">
                                        <RiskBar score=tx.risk_score />
                                    </td>
                                    <td class="py-3 px-4">
                                        <StatusBadge status=tx.final_status />
                                    </td>
                                    <td class="py-3 px-4 text-right font-mono tabular-nums text-[#6E6567]">
                                        {short_date}
                                    </td>
                                </tr>
                            }
                        })
                        .collect_view();

                    view! {
                        <>
                            <div class="md:hidden divide-y divide-[#EAE3E1]">
                                {mobile_cards}
                            </div>
                            <div class="hidden md:block overflow-x-auto">
                                <table class="w-full text-left border-collapse">
                                    <thead>
                                        <tr class="bg-[#FAF8F7] border-b border-[#EAE3E1] text-[11px] font-semibold text-[#6E6567] uppercase tracking-wider">
                                            <th class="py-2.5 px-4">{t.dash_col_id}</th>
                                            <th class="py-2.5 px-4">{t.dash_col_customer}</th>
                                            <th class="py-2.5 px-4">{t.dash_col_amount}</th>
                                            <th class="py-2.5 px-4">{t.dash_col_network}</th>
                                            <th class="py-2.5 px-4">{t.dash_col_risk}</th>
                                            <th class="py-2.5 px-4">{t.dash_col_verdict}</th>
                                            <th class="py-2.5 px-4 text-right">{t.dash_col_time}</th>
                                        </tr>
                                    </thead>
                                    <tbody class="divide-y divide-[#EAE3E1] text-xs">
                                        {desktop_rows}
                                    </tbody>
                                </table>
                            </div>
                        </>
                    }.into_view()
                }}
            </div>
        </div>
    }
}
