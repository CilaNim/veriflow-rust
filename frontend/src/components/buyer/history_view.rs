use leptos::*;

use crate::api;
use crate::app::{AppContext, AppPage};
use crate::components::ui::{download_csv_file, KpiCard, StatusBadge};
use crate::i18n::{platform_label, texts};
use crate::types::{BuyerCheckRecord, BuyerStatsResponse};

#[component]
pub fn BuyerHistoryView() -> impl IntoView {
    let ctx = use_context::<AppContext>().expect("AppContext must be provided");

    let verdict_filter = create_rw_signal("ALL".to_string());
    let search_query = create_rw_signal(String::new());
    let stats = create_rw_signal(Option::<BuyerStatsResponse>::None);
    let checks = create_rw_signal(Vec::<BuyerCheckRecord>::new());
    let loading = create_rw_signal(true);
    let exporting = create_rw_signal(false);
    let error_msg = create_rw_signal(Option::<String>::None);
    let req_seq = create_rw_signal(0u64);

    create_effect(move |_| {
        let _tick = ctx.refresh_tick.get();
        let Some(auth) = ctx.session.get() else {
            return;
        };
        let token = auth.id_token;
        spawn_local(async move {
            if let Ok(s) = api::get_buyer_stats(&token).await {
                stats.set(Some(s));
            }
        });
    });

    create_effect(move |_| {
        let _tick = ctx.refresh_tick.get();
        let v = verdict_filter.get();
        let q = search_query.get();
        let Some(auth) = ctx.session.get() else {
            return;
        };

        let seq = req_seq.get_untracked().wrapping_add(1);
        req_seq.set(seq);
        loading.set(true);
        error_msg.set(None);

        let token = auth.id_token;
        spawn_local(async move {
            let v_arg = if v == "ALL" { None } else { Some(v.as_str()) };
            let q_arg = if q.trim().is_empty() {
                None
            } else {
                Some(q.trim())
            };
            let res = api::list_buyer_checks(&token, v_arg, q_arg).await;
            if req_seq.get_untracked() != seq {
                return;
            }
            loading.set(false);
            match res {
                Ok(list) => checks.set(list),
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
            let res = api::export_buyer_checks_csv(&token).await;
            exporting.set(false);
            match res {
                Ok(csv) => {
                    if let Err(err) = download_csv_file("veriflow_buyer_checks.csv", &csv) {
                        error_msg.set(Some(err));
                    } else {
                        ctx.log_event("buyer_history", "export_csv", "Exported buyer checks CSV");
                    }
                }
                Err(err) => error_msg.set(Some(err)),
            }
        });
    };

    let filters = ["ALL", "SAFE", "CAUTION", "SCAM"];

    view! {
        <div class="space-y-6 pb-24 md:pb-10">
            <div class="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
                <div>
                    <h1 class="text-xl font-bold text-[#1D191A]">
                        {move || texts(ctx.lang.get()).bhist_title}
                    </h1>
                    <p class="mt-0.5 text-sm text-[#6E6567]">
                        {move || texts(ctx.lang.get()).bhist_subtitle}
                    </p>
                </div>

                <button
                    type="button"
                    disabled=move || exporting.get()
                    class="min-h-[44px] w-full sm:w-auto px-4 py-2.5 rounded-xl bg-[#6B242B] hover:bg-[#561C22] text-xs font-semibold text-white disabled:opacity-60 touch-manipulation"
                    on:click=on_export_csv
                >
                    {move || texts(ctx.lang.get()).bhist_export_csv}
                </button>
            </div>

            <div class="grid grid-cols-1 sm:grid-cols-3 gap-4">
                <KpiCard
                    label=Signal::derive(move || texts(ctx.lang.get()).bhist_stats_total.to_string())
                    value=Signal::derive(move || {
                        stats.get().map(|s| s.total_checks.to_string()).unwrap_or_else(|| "—".to_string())
                    })
                />
                <KpiCard
                    label=Signal::derive(move || texts(ctx.lang.get()).bhist_stats_scam.to_string())
                    value=Signal::derive(move || {
                        stats.get().map(|s| s.scam_count.to_string()).unwrap_or_else(|| "—".to_string())
                    })
                />
                <KpiCard
                    label=Signal::derive(move || texts(ctx.lang.get()).bhist_stats_saved.to_string())
                    value=Signal::derive(move || {
                        stats
                            .get()
                            .map(|s| format!("{:.1} / 100", s.avg_trust_score))
                            .unwrap_or_else(|| "—".to_string())
                    })
                />
            </div>

            {move || {
                error_msg.get().map(|err| view! {
                    <div class="px-4 py-2.5 rounded-xl bg-[#FBECEB] border border-[#F2C4C2] text-xs text-[#B92D2D]">
                        {err}
                    </div>
                })
            }}

            <div class="bg-white border border-[#EAE3E1] rounded-2xl overflow-hidden">
                <div class="p-4 border-b border-[#EAE3E1] flex flex-col md:flex-row md:items-center md:justify-between gap-3">
                    <div class="flex overflow-x-auto whitespace-nowrap gap-1 p-1 bg-[#FAF8F7] border border-[#EAE3E1] rounded-xl max-w-full">
                        {filters
                            .into_iter()
                            .map(|code| {
                                view! {
                                    <button
                                        type="button"
                                        class=move || {
                                            if verdict_filter.get() == code {
                                                "min-h-[44px] shrink-0 px-3 py-1.5 rounded-lg text-xs font-semibold bg-white text-[#1D191A] border border-[#EAE3E1] touch-manipulation"
                                            } else {
                                                "min-h-[44px] shrink-0 px-3 py-1.5 rounded-lg text-xs font-medium text-[#6E6567] touch-manipulation"
                                            }
                                        }
                                        on:click=move |_| verdict_filter.set(code.to_string())
                                    >
                                        {move || {
                                            let t = texts(ctx.lang.get());
                                            match code {
                                                "SAFE" => t.bhist_filter_safe,
                                                "CAUTION" => t.bhist_filter_caution,
                                                "SCAM" => t.bhist_filter_scam,
                                                _ => t.bhist_filter_all,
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
                            class="w-full h-11 px-3 py-1.5 text-base md:text-sm bg-white border border-[#EAE3E1] rounded-xl focus:outline-none focus:border-[#6B242B]"
                            placeholder=move || texts(ctx.lang.get()).bhist_search_placeholder
                            prop:value=move || search_query.get()
                            on:input=move |ev| search_query.set(event_target_value(&ev))
                        />
                    </div>
                </div>

                <div class="divide-y divide-[#EAE3E1]">
                    {move || {
                        let lang = ctx.lang.get();
                        let t = texts(lang);
                        if loading.get() && checks.get().is_empty() {
                            return view! {
                                <div class="p-8 text-center text-sm text-[#6E6567]">{t.loading}</div>
                            }.into_view();
                        }
                        let list = checks.get();
                        if list.is_empty() {
                            return view! {
                                <div class="p-8 text-center text-sm text-[#6E6567]">{t.bhist_empty}</div>
                            }.into_view();
                        }

                        list.into_iter()
                            .map(|row| {
                                let row_click = row.clone();
                                view! {
                                    <div
                                        class="p-4 flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3 hover:bg-[#FAF8F7] cursor-pointer transition-colors touch-manipulation"
                                        on:click=move |_| {
                                            ctx.selected_buyer_check.set(Some(row_click.clone()));
                                            ctx.navigate(AppPage::BuyerResult);
                                        }
                                    >
                                        <div class="min-w-0">
                                            <div class="font-mono text-sm font-semibold text-[#1D191A] break-all">
                                                {row.target_input}
                                            </div>
                                            <div class="mt-0.5 text-xs text-[#6E6567] flex flex-wrap items-center gap-2">
                                                <span>{platform_label(lang, &row.platform)}</span>
                                                <span class="font-mono tabular-nums">
                                                    {format!("{:.2} {}", row.seller_price, row.currency)}
                                                </span>
                                                <span class="font-mono tabular-nums">{row.created_at}</span>
                                            </div>
                                        </div>

                                        <div class="flex items-center gap-2.5 shrink-0">
                                            <span class="px-2.5 py-0.5 rounded-lg border border-[#EAE3E1] bg-[#FAF8F7] font-mono tabular-nums text-xs font-semibold text-[#1D191A]">
                                                {format!("{}/100", row.trust_score)}
                                            </span>
                                            <StatusBadge status=row.verdict />
                                        </div>
                                    </div>
                                }
                            })
                            .collect_view()
                    }}
                </div>
            </div>
        </div>
    }
}
