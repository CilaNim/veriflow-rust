use leptos::*;

use crate::api;
use crate::app::{AppContext, AppPage};
use crate::components::ui::StatusBadge;
use crate::i18n::{platform_label, texts, Lang};
use crate::types::{BuyerFeedbackRequest, ReasonItem};

fn render_reason_cards(reasons: &[ReasonItem], lang: Lang, empty_msg: &'static str) -> View {
    if reasons.is_empty() {
        return view! {
            <div class="p-4 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7] text-xs text-[#6E6567]">
                {empty_msg}
            </div>
        }
        .into_view();
    }

    let mut sorted = reasons.to_vec();
    sorted.sort_by(|a, b| {
        b.impact
            .partial_cmp(&a.impact)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    view! {
        <div class="space-y-2.5">
            {sorted
                .into_iter()
                .map(|r| {
                    let title = if lang == Lang::Ru { r.title_ru } else { r.title_en };
                    let desc = if lang == Lang::Ru { r.description_ru } else { r.description_en };
                    let tag_cls = if r.source.to_uppercase() == "ML" {
                        "px-1.5 py-0.5 rounded bg-[#6B242B] text-white font-mono text-[10px] font-semibold"
                    } else {
                        "px-1.5 py-0.5 rounded bg-[#FAF8F7] text-[#6E6567] border border-[#EAE3E1] font-mono text-[10px] font-semibold"
                    };
                    view! {
                        <div class="p-3.5 rounded-xl border border-[#EAE3E1] bg-white">
                            <div class="flex items-center justify-between gap-2">
                                <div class="flex items-center gap-2 min-w-0">
                                    <span class=tag_cls>{r.source}</span>
                                    <span class="text-xs font-semibold text-[#1D191A] truncate">{title}</span>
                                </div>
                                <span class="font-mono tabular-nums text-xs font-semibold text-[#1D191A] shrink-0">
                                    {format!("+{:.1}", r.impact)}
                                </span>
                            </div>
                            <p class="mt-1 text-xs text-[#6E6567] leading-relaxed">{desc}</p>
                        </div>
                    }
                })
                .collect_view()}
        </div>
    }
    .into_view()
}

#[component]
pub fn BuyerResultView() -> impl IntoView {
    let ctx = use_context::<AppContext>().expect("AppContext must be provided");

    let active_tab = create_rw_signal("overview".to_string());
    let saving_feedback = create_rw_signal(false);
    let feedback_msg = create_rw_signal(Option::<String>::None);
    let error_msg = create_rw_signal(Option::<String>::None);

    let send_feedback = move |kind: &'static str| {
        if saving_feedback.get_untracked() {
            return;
        }
        let Some(rec) = ctx.selected_buyer_check.get_untracked() else {
            return;
        };
        let Some(auth) = ctx.session.get_untracked() else {
            return;
        };
        saving_feedback.set(true);
        feedback_msg.set(None);
        error_msg.set(None);

        let token = auth.id_token;
        let id = rec.id.clone();
        spawn_local(async move {
            let res = api::report_buyer_feedback(
                &token,
                &id,
                &BuyerFeedbackRequest {
                    feedback: kind.to_string(),
                },
            )
            .await;
            saving_feedback.set(false);
            match res {
                Ok(updated) => {
                    ctx.selected_buyer_check.set(Some(updated));
                    ctx.trigger_refresh();
                    let t = texts(ctx.lang.get_untracked());
                    feedback_msg.set(Some(if kind == "REPORT_SCAM" {
                        t.br_feedback_saved_scam.to_string()
                    } else {
                        t.br_feedback_saved_trust.to_string()
                    }));
                    ctx.log_event("buyer_result", "feedback", format!("{id}: {kind}"));
                }
                Err(err) => error_msg.set(Some(err)),
            }
        });
    };

    view! {
        <div class="max-w-6xl mx-auto space-y-6 pb-24 md:pb-10">
            <div class="flex items-center justify-between gap-3">
                <button
                    type="button"
                    class="min-h-[44px] px-4 py-2 rounded-xl border border-[#EAE3E1] bg-white hover:bg-[#FAF8F7] text-xs font-semibold text-[#1D191A] touch-manipulation"
                    on:click=move |_| ctx.navigate(AppPage::BuyerHome)
                >
                    {move || texts(ctx.lang.get()).br_back}
                </button>
            </div>

            {move || {
                let lang = ctx.lang.get();
                let t = texts(lang);
                let Some(rec) = ctx.selected_buyer_check.get() else {
                    return view! {
                        <div class="bg-white border border-[#EAE3E1] rounded-2xl p-8 text-center text-sm text-[#6E6567]">
                            {t.br_empty}
                        </div>
                    }.into_view();
                };

                let bar_color = match rec.verdict.to_uppercase().as_str() {
                    "SCAM" => "bg-[#B92D2D]",
                    "CAUTION" => "bg-[#B56A10]",
                    _ => "bg-[#216E39]",
                };
                let bar_style = format!("width: {}%;", rec.trust_score.min(100));

                let site = rec.extracted_summary.clone();
                let fetch_label = match site.fetch_status.as_str() {
                    "OK" => t.br_status_ok.to_string(),
                    "RESTRICTED_BY_SITE" => t.br_status_restricted.to_string(),
                    "LIMITED_BY_PLATFORM" => if lang == Lang::Ru {
                        "Ограничено площадкой".to_string()
                    } else {
                        "Limited by platform".to_string()
                    },
                    "UNREACHABLE" => t.br_status_unreachable.to_string(),
                    _ => site.fetch_status.clone(),
                };
                let age_str = site
                    .domain_age_days
                    .map(|d| format!("{d} {}", t.br_days_unit))
                    .unwrap_or_else(|| t.br_unknown.to_string());
                let server_geo_str = match (&site.server_ip, &site.server_country) {
                    (Some(ip), Some(cc)) => format!("{ip} ({cc})"),
                    (Some(ip), None) => ip.clone(),
                    _ => t.br_unknown.to_string(),
                };
                let detected_price_str = match (site.detected_price, &site.detected_currency) {
                    (Some(p), Some(c)) => format!("{p:.2} {c}"),
                    (Some(p), None) => format!("{p:.2}"),
                    _ => t.br_unknown.to_string(),
                };
                let contacts_str = {
                    let mut parts = Vec::new();
                    if !site.detected_emails.is_empty() {
                        parts.push(site.detected_emails.join(", "));
                    }
                    if !site.detected_phones.is_empty() {
                        parts.push(site.detected_phones.join(", "));
                    }
                    if let Some(ref legal_id) = site.seller_legal_id {
                        parts.push(legal_id.clone());
                    } else if site.has_legal_entity_signals {
                        parts.push("Legal ID".to_string());
                    }
                    if let Some(ref sname) = site.seller_name {
                        parts.insert(0, sname.clone());
                    }
                    if parts.is_empty() {
                        t.br_unknown.to_string()
                    } else {
                        parts.join(" · ")
                    }
                };
                let safe_og_image = site
                    .og_image
                    .clone()
                    .filter(|u| u.starts_with("https://") || u.starts_with("http://"));

                let recs = if lang == Lang::Ru {
                    rec.recommendations_ru.clone()
                } else {
                    rec.recommendations_en.clone()
                };

                view! {
                    <div class="space-y-6">
                        <div class="bg-white border border-[#EAE3E1] rounded-2xl p-6 grid grid-cols-1 md:grid-cols-12 gap-6 items-center">
                            <div class="md:col-span-5 space-y-3">
                                <div class="text-xs font-semibold uppercase tracking-wider text-[#6E6567]">
                                    {t.br_trust_score}
                                </div>
                                <div class="flex items-baseline gap-2">
                                    <span class="text-5xl font-bold text-[#1D191A] font-mono tabular-nums">
                                        {rec.trust_score}
                                    </span>
                                    <span class="text-base text-[#6E6567] font-mono">"/ 100"</span>
                                </div>
                                <div class="w-full h-2.5 bg-[#EAE3E1] rounded-full overflow-hidden">
                                    <div class=format!("h-full rounded-full {bar_color}") style=bar_style></div>
                                </div>
                            </div>

                            <div class="md:col-span-7 space-y-4">
                                <div class="flex flex-wrap items-center gap-2">
                                    <StatusBadge status=rec.verdict.clone() />
                                    <span class="px-2.5 py-0.5 rounded-lg border border-[#EAE3E1] bg-[#FAF8F7] text-xs font-medium text-[#1D191A]">
                                        {platform_label(lang, &rec.platform)}
                                    </span>
                                    <span class="px-2.5 py-0.5 rounded-lg border border-[#EAE3E1] bg-[#FAF8F7] font-mono tabular-nums text-xs text-[#6E6567]">
                                        {format!("{:.2} ms", rec.latency_ms)}
                                    </span>
                                </div>

                                <div class="font-mono text-xs text-[#1D191A] break-all">
                                    {format!("{} ({})", rec.target_input, rec.normalized_seller)}
                                </div>

                                <div class="grid grid-cols-3 gap-3">
                                    <div class="p-3 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7]">
                                        <div class="text-[11px] text-[#6E6567]">{t.br_risk_score}</div>
                                        <div class="mt-0.5 font-mono tabular-nums text-sm font-bold text-[#1D191A]">
                                            {format!("{:.1}", rec.risk_score)}
                                        </div>
                                    </div>
                                    <div class="p-3 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7]">
                                        <div class="text-[11px] text-[#6E6567]">{t.br_discount}</div>
                                        <div class="mt-0.5 font-mono tabular-nums text-sm font-bold text-[#1D191A]">
                                            {format!("-{:.0}%", rec.discount_percent.max(0.0))}
                                        </div>
                                    </div>
                                    <div class="p-3 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7]">
                                        <div class="text-[11px] text-[#6E6567]">{t.br_complaints}</div>
                                        <div class="mt-0.5 font-mono tabular-nums text-sm font-bold text-[#1D191A]">
                                            {rec.community_complaints}
                                        </div>
                                    </div>
                                </div>
                            </div>
                        </div>

                        <div class="bg-white border border-[#EAE3E1] rounded-2xl p-6 space-y-4">
                            <div class="flex flex-wrap items-center justify-between gap-3">
                                <h2 class="text-sm font-bold text-[#1D191A]">{t.br_facts_title}</h2>
                                <span class=if site.is_https {
                                    "px-2.5 py-0.5 rounded-lg border border-[#C6E6CF] bg-[#EDF7F0] font-mono text-[11px] font-semibold text-[#216E39]"
                                } else {
                                    "px-2.5 py-0.5 rounded-lg border border-[#F2C4C2] bg-[#FBECEB] font-mono text-[11px] font-semibold text-[#B92D2D]"
                                }>
                                    {if site.is_https { "HTTPS" } else { "HTTP" }}
                                </span>
                            </div>

                            {safe_og_image.map(|img_url| view! {
                                <div class="flex items-center gap-4 p-3 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7]">
                                    <img
                                        src=img_url
                                        alt="Site preview"
                                        class="w-16 h-16 rounded-xl object-cover border border-[#EAE3E1] shrink-0"
                                    />
                                    <div class="min-w-0">
                                        <div class="text-xs font-semibold text-[#1D191A] truncate">
                                            {site.og_title.clone().or_else(|| site.page_title.clone()).unwrap_or_else(|| site.registrable_domain.clone())}
                                        </div>
                                        <div class="mt-1 text-xs text-[#6E6567] line-clamp-2">
                                            {site.og_description.clone().unwrap_or_default()}
                                        </div>
                                    </div>
                                </div>
                            })}

                            <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-3 text-xs">
                                <div class="p-3 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7]">
                                    <div class="text-[#6E6567]">{t.br_fetch_status}</div>
                                    <div class="mt-0.5 font-mono font-semibold text-[#1D191A]">{fetch_label}</div>
                                </div>
                                <div class="p-3 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7]">
                                    <div class="text-[#6E6567]">{t.br_domain_age}</div>
                                    <div class="mt-0.5 font-mono font-semibold text-[#1D191A]">{age_str}</div>
                                </div>
                                <div class="p-3 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7]">
                                    <div class="text-[#6E6567]">{t.br_server_geo}</div>
                                    <div class="mt-0.5 font-mono font-semibold text-[#1D191A] break-all">{server_geo_str}</div>
                                </div>
                                <div class="p-3 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7]">
                                    <div class="text-[#6E6567]">{t.br_registrar}</div>
                                    <div class="mt-0.5 font-mono font-semibold text-[#1D191A] break-words">
                                        {site.rdap_registrar.clone().unwrap_or_else(|| t.br_unknown.to_string())}
                                    </div>
                                </div>
                                <div class="p-3 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7]">
                                    <div class="text-[#6E6567]">{t.br_detected_price}</div>
                                    <div class="mt-0.5 font-mono font-semibold text-[#1D191A]">{detected_price_str}</div>
                                </div>
                                <div class="p-3 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7]">
                                    <div class="text-[#6E6567]">{t.br_contacts_legal}</div>
                                    <div class="mt-0.5 font-medium text-[#1D191A] break-all">{contacts_str}</div>
                                </div>
                            </div>
                        </div>

                        <div class="grid grid-cols-1 lg:grid-cols-2 gap-4">
                            <div class="bg-white border border-[#EAE3E1] rounded-2xl p-5 space-y-3">
                                <div class="flex items-center justify-between gap-2">
                                    <h2 class="text-sm font-bold text-[#1D191A]">{t.br_buyer_risks_title}</h2>
                                    <span class="px-2.5 py-0.5 rounded-lg border border-[#EAE3E1] bg-[#FAF8F7] font-mono text-xs font-semibold text-[#1D191A]">
                                        {format!("{:.1} / 100", rec.buyer_risk_score)}
                                    </span>
                                </div>
                                {render_reason_cards(&rec.buyer_risks, lang, t.br_no_buyer_risks)}
                            </div>

                            <div class="bg-white border border-[#EAE3E1] rounded-2xl p-5 space-y-3">
                                <div class="flex items-center justify-between gap-2">
                                    <h2 class="text-sm font-bold text-[#1D191A]">{t.br_seller_risks_title}</h2>
                                    <span class="px-2.5 py-0.5 rounded-lg border border-[#EAE3E1] bg-[#FAF8F7] font-mono text-xs font-semibold text-[#1D191A]">
                                        {format!("{:.1} / 100", rec.seller_risk_score)}
                                    </span>
                                </div>
                                {render_reason_cards(&rec.seller_risks, lang, t.br_no_seller_risks)}
                            </div>
                        </div>

                        <div class="bg-white border border-[#EAE3E1] rounded-2xl p-5 sm:p-6 space-y-5">
                            <div class="flex overflow-x-auto whitespace-nowrap gap-2 border-b border-[#EAE3E1] pb-3">
                                <button
                                    type="button"
                                    class=move || {
                                        if active_tab.get() == "overview" {
                                            "min-h-[44px] shrink-0 px-3.5 py-2 rounded-xl text-xs font-semibold bg-[#6B242B] text-white touch-manipulation"
                                        } else {
                                            "min-h-[44px] shrink-0 px-3.5 py-2 rounded-xl text-xs font-medium bg-[#FAF8F7] border border-[#EAE3E1] text-[#6E6567] touch-manipulation"
                                        }
                                    }
                                    on:click=move |_| active_tab.set("overview".to_string())
                                >
                                    {t.br_tab_overview}
                                </button>
                                <button
                                    type="button"
                                    class=move || {
                                        if active_tab.get() == "details" {
                                            "min-h-[44px] shrink-0 px-3.5 py-2 rounded-xl text-xs font-semibold bg-[#6B242B] text-white touch-manipulation"
                                        } else {
                                            "min-h-[44px] shrink-0 px-3.5 py-2 rounded-xl text-xs font-medium bg-[#FAF8F7] border border-[#EAE3E1] text-[#6E6567] touch-manipulation"
                                        }
                                    }
                                    on:click=move |_| active_tab.set("details".to_string())
                                >
                                    {t.br_tab_details}
                                </button>
                                <button
                                    type="button"
                                    class=move || {
                                        if active_tab.get() == "recs" {
                                            "min-h-[44px] shrink-0 px-3.5 py-2 rounded-xl text-xs font-semibold bg-[#6B242B] text-white touch-manipulation"
                                        } else {
                                            "min-h-[44px] shrink-0 px-3.5 py-2 rounded-xl text-xs font-medium bg-[#FAF8F7] border border-[#EAE3E1] text-[#6E6567] touch-manipulation"
                                        }
                                    }
                                    on:click=move |_| active_tab.set("recs".to_string())
                                >
                                    {t.br_tab_recs}
                                </button>
                            </div>

                            {move || match active_tab.get().as_str() {
                                "details" => render_reason_cards(&rec.reasons, lang, t.drawer_no_reasons),
                                "recs" => view! {
                                    <ul class="list-disc pl-5 space-y-2 text-sm text-[#1D191A]">
                                        {recs.iter().map(|line| view! { <li>{line.clone()}</li> }).collect_view()}
                                    </ul>
                                }.into_view(),
                                _ => view! {
                                    <div class="grid grid-cols-2 sm:grid-cols-4 gap-3 text-xs">
                                        <div class="p-3 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7]">
                                            <div class="text-[#6E6567]">{t.bh_seller_price_label}</div>
                                            <div class="mt-1 font-mono tabular-nums font-semibold text-[#1D191A]">
                                                {format!("{:.2} {}", rec.seller_price, rec.currency)}
                                            </div>
                                        </div>
                                        <div class="p-3 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7]">
                                            <div class="text-[#6E6567]">{t.bh_market_price_label}</div>
                                            <div class="mt-1 font-mono tabular-nums font-semibold text-[#1D191A]">
                                                {format!("{:.2} {}", rec.market_price, rec.currency)}
                                            </div>
                                        </div>
                                        <div class="p-3 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7]">
                                            <div class="text-[#6E6567]">{t.bh_account_age_label}</div>
                                            <div class="mt-1 font-mono tabular-nums font-semibold text-[#1D191A]">
                                                {format!("{} {}", rec.account_age_days, t.drawer_days_unit)}
                                            </div>
                                        </div>
                                        <div class="p-3 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7]">
                                            <div class="text-[#6E6567]">{t.bh_reviews_label}</div>
                                            <div class="mt-1 font-mono tabular-nums font-semibold text-[#1D191A]">
                                                {format!("{} ({:.1})", rec.review_count, rec.rating)}
                                            </div>
                                        </div>
                                    </div>
                                }.into_view(),
                            }}

                            {move || {
                                feedback_msg.get().map(|msg| view! {
                                    <div class="px-3 py-2 rounded-xl bg-[#EDF7F0] border border-[#C6E6CF] text-xs text-[#216E39]">
                                        {msg}
                                    </div>
                                })
                            }}

                            {move || {
                                error_msg.get().map(|err| view! {
                                    <div class="px-3 py-2 rounded-xl bg-[#FBECEB] border border-[#F2C4C2] text-xs text-[#B92D2D]">
                                        {err}
                                    </div>
                                })
                            }}

                            <div class="pt-4 border-t border-[#EAE3E1] grid grid-cols-2 sm:flex sm:flex-wrap items-center gap-2.5">
                                <button
                                    type="button"
                                    disabled=move || saving_feedback.get()
                                    class="min-h-[44px] px-4 py-2.5 rounded-xl bg-[#FBECEB] border border-[#F2C4C2] text-xs font-semibold text-[#B92D2D] hover:opacity-90 disabled:opacity-60 touch-manipulation"
                                    on:click=move |_| send_feedback("REPORT_SCAM")
                                >
                                    {t.br_report_scam}
                                </button>
                                <button
                                    type="button"
                                    disabled=move || saving_feedback.get()
                                    class="min-h-[44px] px-4 py-2.5 rounded-xl bg-[#EDF7F0] border border-[#C6E6CF] text-xs font-semibold text-[#216E39] hover:opacity-90 disabled:opacity-60 touch-manipulation"
                                    on:click=move |_| send_feedback("CONFIRM_SAFE")
                                >
                                    {t.br_confirm_trust}
                                </button>
                            </div>
                        </div>
                    </div>
                }.into_view()
            }}
        </div>
    }
}
