use leptos::*;

use crate::api;
use crate::app::{AppContext, SessionConsent};
use crate::components::ui::download_csv_file;
use crate::i18n::{module_label, texts, Lang};
use crate::types::ActivityReportResponse;

fn csv_escape(field: &str) -> String {
    if field.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

fn build_activity_csv(report: &ActivityReportResponse) -> String {
    let mut out = String::from("\u{FEFF}timestamp,module,action,ip_address,ip_country,session_id,details\r\n");
    for log in &report.logs {
        let row = [
            csv_escape(&log.created_at),
            csv_escape(&log.module),
            csv_escape(&log.action),
            csv_escape(&log.ip_address),
            csv_escape(&log.ip_country),
            csv_escape(&log.session_id),
            csv_escape(&log.details),
        ]
        .join(",");
        out.push_str(&row);
        out.push_str("\r\n");
    }
    out
}

fn format_short_time(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.len() >= 19 {
        format!("{} {}", &trimmed[0..10], &trimmed[11..19])
    } else {
        trimmed.to_string()
    }
}

#[component]
pub fn ActivityView() -> impl IntoView {
    let ctx = use_context::<AppContext>().expect("AppContext must be provided");

    let report = create_rw_signal(Option::<ActivityReportResponse>::None);
    let loading = create_rw_signal(true);
    let clearing = create_rw_signal(false);
    let error_msg = create_rw_signal(Option::<String>::None);
    let local_reload = create_rw_signal(0u64);

    create_effect(move |_| {
        let _tick = ctx.refresh_tick.get();
        let _local = local_reload.get();
        let Some(auth) = ctx.session.get() else {
            return;
        };
        loading.set(true);
        error_msg.set(None);
        let token = auth.id_token;
        spawn_local(async move {
            let res = api::get_activity(&token).await;
            loading.set(false);
            match res {
                Ok(data) => report.set(Some(data)),
                Err(err) => error_msg.set(Some(err)),
            }
        });
    });

    let on_download_csv = move |_| {
        if let Some(rep) = report.get_untracked() {
            let csv = build_activity_csv(&rep);
            if let Err(err) = download_csv_file("veriflow_session_audit.csv", &csv) {
                error_msg.set(Some(err));
            } else {
                ctx.log_event("activity", "export_audit_csv", "Downloaded session audit CSV");
            }
        }
    };

    let on_clear = move |_| {
        if clearing.get_untracked() {
            return;
        }
        let Some(auth) = ctx.session.get_untracked() else {
            return;
        };
        clearing.set(true);
        error_msg.set(None);
        let token = auth.id_token;
        spawn_local(async move {
            let res = api::delete_activity(&token).await;
            clearing.set(false);
            match res {
                Ok(_) => local_reload.update(|v| *v = v.wrapping_add(1)),
                Err(err) => error_msg.set(Some(err)),
            }
        });
    };

    view! {
        <div class="space-y-6 pb-24 md:pb-10">
            <div class="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
                <div>
                    <h1 class="text-xl font-bold text-[#1D191A]">
                        {move || texts(ctx.lang.get()).act_title}
                    </h1>
                    <p class="mt-0.5 text-sm text-[#6E6567]">
                        {move || texts(ctx.lang.get()).act_subtitle}
                    </p>
                </div>

                <div class="flex flex-col sm:flex-row items-stretch sm:items-center gap-2">
                    <button
                        type="button"
                        disabled=move || report.get().is_none()
                        class="min-h-[44px] px-4 py-2.5 rounded-xl bg-[#6B242B] hover:bg-[#561C22] text-xs font-semibold text-white disabled:opacity-50 transition-colors touch-manipulation"
                        on:click=on_download_csv
                    >
                        {move || texts(ctx.lang.get()).act_download_csv}
                    </button>
                    <button
                        type="button"
                        disabled=move || clearing.get()
                        class="min-h-[44px] px-4 py-2.5 rounded-xl border border-[#EAE3E1] bg-white hover:bg-[#FAF8F7] text-xs font-medium text-[#B92D2D] disabled:opacity-50 transition-colors touch-manipulation"
                        on:click=on_clear
                    >
                        {move || {
                            let t = texts(ctx.lang.get());
                            if clearing.get() { t.act_clearing } else { t.act_clear_history }
                        }}
                    </button>
                </div>
            </div>

            <Show when=move || ctx.consent.get() != SessionConsent::Enabled>
                <div class="px-4 py-3 rounded-xl border border-[#F3D9AD] bg-[#FDF5E7] text-xs text-[#B56A10]">
                    {move || texts(ctx.lang.get()).act_disabled_banner}
                </div>
            </Show>

            {move || {
                error_msg.get().map(|err| view! {
                    <div class="px-4 py-2.5 rounded-xl bg-[#FBECEB] border border-[#F2C4C2] text-xs text-[#B92D2D]">
                        {err}
                    </div>
                })
            }}

            {move || {
                let lang = ctx.lang.get();
                let t = texts(lang);

                if loading.get() && report.get().is_none() {
                    return view! {
                        <div class="bg-white border border-[#EAE3E1] rounded-2xl p-8 text-center text-sm text-[#6E6567]">
                            {t.loading}
                        </div>
                    }.into_view();
                }

                let rep = report.get().unwrap_or(ActivityReportResponse {
                    total_events: 0,
                    module_stats: Vec::new(),
                    known_ips: Vec::new(),
                    logs: Vec::new(),
                });

                view! {
                    <div class="space-y-6">
                        <div class="grid grid-cols-1 lg:grid-cols-12 gap-6">
                            <div class="lg:col-span-8 bg-white border border-[#EAE3E1] rounded-2xl p-5">
                                <div class="flex items-center justify-between mb-4">
                                    <h2 class="text-sm font-bold text-[#1D191A]">
                                        {t.act_module_stats}
                                    </h2>
                                    <span class="font-mono tabular-nums text-xs text-[#6E6567]">
                                        {if lang == Lang::Ru {
                                            format!("Всего: {}", rep.total_events)
                                        } else {
                                            format!("Total: {}", rep.total_events)
                                        }}
                                    </span>
                                </div>

                                {if rep.module_stats.is_empty() {
                                    view! {
                                        <div class="text-xs text-[#6E6567] py-4">{t.act_empty}</div>
                                    }.into_view()
                                } else {
                                    view! {
                                        <div class="space-y-3">
                                            {rep.module_stats
                                                .iter()
                                                .map(|stat| {
                                                    let pct = stat.share_percent.clamp(0.0, 100.0);
                                                    let bar_style = format!("width: {:.1}%;", pct);
                                                    view! {
                                                        <div>
                                                            <div class="flex items-center justify-between text-xs mb-1">
                                                                <span class="font-medium text-[#1D191A]">
                                                                    {module_label(lang, &stat.module)}
                                                                </span>
                                                                <span class="font-mono tabular-nums text-[#6E6567]">
                                                                    {format!("{} ({:.1}%)", stat.count, pct)}
                                                                </span>
                                                            </div>
                                                            <div class="w-full h-2 bg-[#FAF8F7] rounded-full overflow-hidden border border-[#EAE3E1]">
                                                                <div class="h-full bg-[#6B242B] rounded-full" style=bar_style></div>
                                                            </div>
                                                        </div>
                                                    }
                                                })
                                                .collect_view()}
                                        </div>
                                    }.into_view()
                                }}
                            </div>

                            <div class="lg:col-span-4 bg-white border border-[#EAE3E1] rounded-2xl p-5">
                                <h2 class="text-sm font-bold text-[#1D191A] mb-4">
                                    {t.act_known_ips}
                                </h2>
                                {if rep.known_ips.is_empty() {
                                    view! {
                                        <div class="text-xs text-[#6E6567]">{t.na}</div>
                                    }.into_view()
                                } else {
                                    view! {
                                        <div class="flex flex-wrap gap-2">
                                            {rep.known_ips
                                                .iter()
                                                .map(|ip| view! {
                                                    <span class="px-2.5 py-1 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7] font-mono tabular-nums text-xs text-[#1D191A] break-all">
                                                        {ip.clone()}
                                                    </span>
                                                })
                                                .collect_view()}
                                        </div>
                                    }.into_view()
                                }}
                            </div>
                        </div>

                        <div class="bg-white border border-[#EAE3E1] rounded-2xl overflow-hidden">
                            <div class="px-5 py-3.5 border-b border-[#EAE3E1]">
                                <h2 class="text-sm font-bold text-[#1D191A]">
                                    {t.act_log_table}
                                </h2>
                            </div>
                            <div class="md:hidden divide-y divide-[#EAE3E1]">
                                {if rep.logs.is_empty() {
                                    view! {
                                        <div class="py-8 px-4 text-center text-xs text-[#6E6567]">
                                            {t.act_empty}
                                        </div>
                                    }.into_view()
                                } else {
                                    rep.logs
                                        .iter()
                                        .map(|log| {
                                            view! {
                                                <div class="p-4 space-y-1.5 text-xs">
                                                    <div class="flex items-center justify-between gap-2">
                                                        <span class="font-medium text-[#1D191A]">
                                                            {module_label(lang, &log.module)}
                                                        </span>
                                                        <span class="font-mono tabular-nums text-[11px] text-[#6E6567]">
                                                            {format_short_time(&log.created_at)}
                                                        </span>
                                                    </div>
                                                    <div class="flex flex-wrap items-center justify-between gap-2">
                                                        <span class="font-mono text-[#6B242B] break-all">
                                                            {log.action.clone()}
                                                        </span>
                                                        <span class="font-mono tabular-nums text-[11px] text-[#6E6567] break-all">
                                                            {format!("{} ({})", log.ip_address, log.ip_country)}
                                                        </span>
                                                    </div>
                                                    <div class="text-[#6E6567] break-words">
                                                        {log.details.clone()}
                                                    </div>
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
                                            <th class="py-2.5 px-4">{t.act_col_time}</th>
                                            <th class="py-2.5 px-4">{t.act_col_module}</th>
                                            <th class="py-2.5 px-4">{t.act_col_action}</th>
                                            <th class="py-2.5 px-4">{t.act_col_ip}</th>
                                            <th class="py-2.5 px-4">{t.act_col_details}</th>
                                        </tr>
                                    </thead>
                                    <tbody class="divide-y divide-[#EAE3E1] text-xs">
                                        {if rep.logs.is_empty() {
                                            view! {
                                                <tr>
                                                    <td colspan="5" class="py-8 px-4 text-center text-[#6E6567]">
                                                        {t.act_empty}
                                                    </td>
                                                </tr>
                                            }.into_view()
                                        } else {
                                            rep.logs
                                                .into_iter()
                                                .map(|log| {
                                                    view! {
                                                        <tr class="hover:bg-[#FAF8F7]">
                                                            <td class="py-2.5 px-4 font-mono tabular-nums text-[#6E6567] whitespace-nowrap">
                                                                {format_short_time(&log.created_at)}
                                                            </td>
                                                            <td class="py-2.5 px-4 font-medium text-[#1D191A] whitespace-nowrap">
                                                                {module_label(lang, &log.module)}
                                                            </td>
                                                            <td class="py-2.5 px-4 font-mono text-[#1D191A] whitespace-nowrap">
                                                                {log.action}
                                                            </td>
                                                            <td class="py-2.5 px-4 font-mono tabular-nums text-[#1D191A] whitespace-nowrap">
                                                                {format!("{} ({})", log.ip_address, log.ip_country)}
                                                            </td>
                                                            <td class="py-2.5 px-4 text-[#6E6567]">
                                                                {log.details}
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
                }.into_view()
            }}
        </div>
    }
}
