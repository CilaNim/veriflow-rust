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
                Ok(_) => {
                    local_reload.update(|v| *v = v.wrapping_add(1));
                }
                Err(err) => error_msg.set(Some(err)),
            }
        });
    };

    view! {
        <div class="max-w-7xl mx-auto space-y-6">
            <div class="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
                <div>
                    <h1 class="text-xl font-semibold text-gray-900">
                        {move || texts(ctx.lang.get()).act_title}
                    </h1>
                    <p class="mt-0.5 text-sm text-gray-500">
                        {move || texts(ctx.lang.get()).act_subtitle}
                    </p>
                </div>

                <div class="flex items-center gap-2">
                    <button
                        type="button"
                        disabled=move || report.get().is_none()
                        class="px-3 py-1.5 rounded-md bg-gray-900 hover:bg-gray-800 text-xs font-medium text-white disabled:opacity-50 transition-colors"
                        on:click=on_download_csv
                    >
                        {move || texts(ctx.lang.get()).act_download_csv}
                    </button>
                    <button
                        type="button"
                        disabled=move || clearing.get()
                        class="px-3 py-1.5 rounded-md border border-[#E5E7EB] bg-white hover:bg-gray-50 text-xs font-medium text-[#B91C1C] disabled:opacity-50 transition-colors"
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
                <div class="px-4 py-3 rounded-md border border-[#FDE68A] bg-[#FFFBEB] text-xs text-[#B45309]">
                    {move || texts(ctx.lang.get()).act_disabled_banner}
                </div>
            </Show>

            {move || {
                error_msg.get().map(|err| view! {
                    <div class="px-4 py-2.5 rounded-md bg-[#FEF2F2] border border-[#FECACA] text-xs text-[#B91C1C]">
                        {err}
                    </div>
                })
            }}

            {move || {
                let lang = ctx.lang.get();
                let t = texts(lang);

                if loading.get() && report.get().is_none() {
                    return view! {
                        <div class="bg-white border border-[#E5E7EB] rounded-lg p-8 text-center text-sm text-gray-500">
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
                            <div class="lg:col-span-8 bg-white border border-[#E5E7EB] rounded-lg p-5">
                                <div class="flex items-center justify-between mb-4">
                                    <h2 class="text-sm font-semibold text-gray-900">
                                        {t.act_module_stats}
                                    </h2>
                                    <span class="font-mono tabular-nums text-xs text-gray-500">
                                        {if lang == Lang::Ru {
                                            format!("Всего: {}", rep.total_events)
                                        } else {
                                            format!("Total: {}", rep.total_events)
                                        }}
                                    </span>
                                </div>

                                {if rep.module_stats.is_empty() {
                                    view! {
                                        <div class="text-xs text-gray-500 py-4">{t.act_empty}</div>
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
                                                                <span class="font-medium text-gray-800">
                                                                    {module_label(lang, &stat.module)}
                                                                </span>
                                                                <span class="font-mono tabular-nums text-gray-600">
                                                                    {format!("{} ({:.1}%)", stat.count, pct)}
                                                                </span>
                                                            </div>
                                                            <div class="w-full h-2 bg-gray-100 rounded-full overflow-hidden">
                                                                <div class="h-full bg-gray-900 rounded-full" style=bar_style></div>
                                                            </div>
                                                        </div>
                                                    }
                                                })
                                                .collect_view()}
                                        </div>
                                    }.into_view()
                                }}
                            </div>

                            <div class="lg:col-span-4 bg-white border border-[#E5E7EB] rounded-lg p-5">
                                <h2 class="text-sm font-semibold text-gray-900 mb-4">
                                    {t.act_known_ips}
                                </h2>
                                {if rep.known_ips.is_empty() {
                                    view! {
                                        <div class="text-xs text-gray-500">{t.na}</div>
                                    }.into_view()
                                } else {
                                    view! {
                                        <div class="flex flex-wrap gap-2">
                                            {rep.known_ips
                                                .iter()
                                                .map(|ip| view! {
                                                    <span class="px-2.5 py-1 rounded border border-[#E5E7EB] bg-[#F9FAFB] font-mono tabular-nums text-xs text-gray-800">
                                                        {ip.clone()}
                                                    </span>
                                                })
                                                .collect_view()}
                                        </div>
                                    }.into_view()
                                }}
                            </div>
                        </div>

                        <div class="bg-white border border-[#E5E7EB] rounded-lg overflow-hidden">
                            <div class="px-5 py-3.5 border-b border-[#E5E7EB]">
                                <h2 class="text-sm font-semibold text-gray-900">
                                    {t.act_log_table}
                                </h2>
                            </div>
                            <div class="overflow-x-auto">
                                <table class="w-full text-left border-collapse">
                                    <thead>
                                        <tr class="bg-[#F9FAFB] border-b border-[#E5E7EB] text-[11px] font-medium text-gray-500 uppercase tracking-wider">
                                            <th class="py-2.5 px-4">{t.act_col_time}</th>
                                            <th class="py-2.5 px-4">{t.act_col_module}</th>
                                            <th class="py-2.5 px-4">{t.act_col_action}</th>
                                            <th class="py-2.5 px-4">{t.act_col_ip}</th>
                                            <th class="py-2.5 px-4">{t.act_col_details}</th>
                                        </tr>
                                    </thead>
                                    <tbody class="divide-y divide-[#E5E7EB] text-xs">
                                        {if rep.logs.is_empty() {
                                            view! {
                                                <tr>
                                                    <td colspan="5" class="py-8 px-4 text-center text-gray-500">
                                                        {t.act_empty}
                                                    </td>
                                                </tr>
                                            }.into_view()
                                        } else {
                                            rep.logs
                                                .into_iter()
                                                .map(|log| {
                                                    view! {
                                                        <tr class="hover:bg-[#F9FAFB]">
                                                            <td class="py-2.5 px-4 font-mono tabular-nums text-gray-500 whitespace-nowrap">
                                                                {format_short_time(&log.created_at)}
                                                            </td>
                                                            <td class="py-2.5 px-4 font-medium text-gray-900 whitespace-nowrap">
                                                                {module_label(lang, &log.module)}
                                                            </td>
                                                            <td class="py-2.5 px-4 font-mono text-gray-700 whitespace-nowrap">
                                                                {log.action}
                                                            </td>
                                                            <td class="py-2.5 px-4 font-mono tabular-nums text-gray-700 whitespace-nowrap">
                                                                {format!("{} ({})", log.ip_address, log.ip_country)}
                                                            </td>
                                                            <td class="py-2.5 px-4 text-gray-600">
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
