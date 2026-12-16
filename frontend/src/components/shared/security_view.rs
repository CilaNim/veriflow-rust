use leptos::*;

use crate::api;
use crate::app::{AppContext, UserRole};
use crate::i18n::texts;
use crate::types::TrustedIpsResponse;

#[component]
pub fn SecurityView() -> impl IntoView {
    let ctx = use_context::<AppContext>().expect("AppContext must be provided");

    let trusted_data = create_rw_signal(Option::<TrustedIpsResponse>::None);
    let loading = create_rw_signal(true);
    let busy_ip = create_rw_signal(Option::<String>::None);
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
            let res = api::get_trusted_ips(&token).await;
            loading.set(false);
            match res {
                Ok(data) => trusted_data.set(Some(data)),
                Err(err) => error_msg.set(Some(err)),
            }
        });
    });

    let on_revoke = move |ip: String| {
        if busy_ip.get_untracked().is_some() {
            return;
        }
        let Some(auth) = ctx.session.get_untracked() else {
            return;
        };
        busy_ip.set(Some(ip.clone()));
        error_msg.set(None);
        let token = auth.id_token;
        spawn_local(async move {
            let res = api::revoke_trusted_ip(&token, &ip).await;
            busy_ip.set(None);
            match res {
                Ok(updated) => {
                    trusted_data.set(Some(updated));
                    ctx.log_event("security", "revoke_trusted_ip", format!("Revoked IP {ip}"));
                }
                Err(err) => error_msg.set(Some(err)),
            }
        });
    };

    view! {
        <div class="max-w-4xl mx-auto space-y-6 pb-24 md:pb-10">
            <div>
                <h1 class="text-xl font-bold text-[#1D191A]">
                    {move || texts(ctx.lang.get()).sec_title}
                </h1>
                <p class="mt-0.5 text-sm text-[#6E6567]">
                    {move || texts(ctx.lang.get()).sec_subtitle}
                </p>
            </div>

            {move || {
                error_msg.get().map(|err| view! {
                    <div class="px-4 py-2.5 rounded-xl bg-[#FBECEB] border border-[#F2C4C2] text-xs text-[#B92D2D]">
                        {err}
                    </div>
                })
            }}

            <div class="bg-white border border-[#EAE3E1] rounded-2xl p-5 flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3">
                <div class="min-w-0">
                    <div class="text-xs font-medium text-[#6E6567]">
                        {move || texts(ctx.lang.get()).sec_current_ip_label}
                    </div>
                    <div class="mt-1 font-mono tabular-nums text-base font-bold text-[#1D191A] break-all">
                        {move || {
                            let info = ctx.current_ip.get();
                            format!("{} · {}", info.ip, info.country_code)
                        }}
                    </div>
                </div>
                <span class="self-start sm:self-auto px-3 py-1 rounded-full bg-[#EDF7F0] border border-[#C6E6CF] text-xs font-semibold text-[#216E39] shrink-0">
                    "IP Guard Active"
                </span>
            </div>

            <div class="bg-white border border-[#EAE3E1] rounded-2xl p-6 space-y-4">
                <div>
                    <h2 class="text-base font-bold text-[#1D191A]">
                        {move || texts(ctx.lang.get()).sec_trusted_ips_title}
                    </h2>
                    <p class="mt-1 text-xs text-[#6E6567]">
                        {move || texts(ctx.lang.get()).sec_trusted_ips_desc}
                    </p>
                </div>

                {move || {
                    let t = texts(ctx.lang.get());
                    if loading.get() && trusted_data.get().is_none() {
                        return view! {
                            <div class="py-6 text-center text-xs text-[#6E6567]">{t.loading}</div>
                        }.into_view();
                    }

                    let data = trusted_data.get().unwrap_or(TrustedIpsResponse {
                        trusted_ips: Vec::new(),
                        current_ip: ctx.current_ip.get().ip,
                    });
                    let can_revoke = data.trusted_ips.len() > 1;

                    view! {
                        <div class="space-y-2.5">
                            {data.trusted_ips
                                .into_iter()
                                .map(|ip| {
                                    let is_current = ip == data.current_ip;
                                    let ip_for_revoke = ip.clone();
                                    let ip_for_busy = ip.clone();
                                    view! {
                                        <div class="p-3.5 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7] flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3">
                                            <div class="flex flex-wrap items-center gap-2 min-w-0">
                                                <span class="font-mono tabular-nums text-sm font-medium text-[#1D191A] break-all">
                                                    {ip}
                                                </span>
                                                {is_current.then(|| view! {
                                                    <span class="px-2 py-0.5 rounded-full bg-[#EDF7F0] border border-[#C6E6CF] text-[10px] font-semibold text-[#216E39] shrink-0">
                                                        "Current"
                                                    </span>
                                                })}
                                            </div>

                                            <button
                                                type="button"
                                                disabled=move || !can_revoke || busy_ip.get().as_deref() == Some(ip_for_busy.as_str())
                                                class="min-h-[44px] px-4 py-2 rounded-xl border border-[#EAE3E1] bg-white hover:bg-[#FBECEB] text-xs font-medium text-[#B92D2D] disabled:opacity-40 disabled:cursor-not-allowed touch-manipulation shrink-0"
                                                on:click=move |_| on_revoke(ip_for_revoke.clone())
                                            >
                                                {t.sec_revoke_btn}
                                            </button>
                                        </div>
                                    }
                                })
                                .collect_view()}

                            {(!can_revoke).then(|| view! {
                                <div class="text-xs text-[#6E6567] pt-1">
                                    {t.sec_last_ip_hint}
                                </div>
                            })}
                        </div>
                    }.into_view()
                }}
            </div>

            <div class="bg-white border border-[#EAE3E1] rounded-2xl p-6 space-y-4">
                <div>
                    <h2 class="text-base font-bold text-[#1D191A]">
                        {move || texts(ctx.lang.get()).sec_role_title}
                    </h2>
                    <p class="mt-1 text-xs text-[#6E6567]">
                        {move || texts(ctx.lang.get()).sec_role_desc}
                    </p>
                </div>

                <div class="flex flex-col sm:flex-row flex-wrap gap-3">
                    <button
                        type="button"
                        class=move || {
                            if ctx.role_selected.get() == Some(UserRole::Buyer) {
                                "min-h-[44px] px-4 py-2.5 rounded-xl bg-[#6B242B] text-white text-xs font-semibold touch-manipulation"
                            } else {
                                "min-h-[44px] px-4 py-2.5 rounded-xl border border-[#EAE3E1] bg-white hover:bg-[#FAF8F7] text-xs font-semibold text-[#1D191A] touch-manipulation"
                            }
                        }
                        on:click=move |_| ctx.select_role(UserRole::Buyer)
                    >
                        {move || texts(ctx.lang.get()).sec_switch_to_buyer}
                    </button>

                    <button
                        type="button"
                        class=move || {
                            if ctx.role_selected.get() == Some(UserRole::Seller) {
                                "min-h-[44px] px-4 py-2.5 rounded-xl bg-[#6B242B] text-white text-xs font-semibold touch-manipulation"
                            } else {
                                "min-h-[44px] px-4 py-2.5 rounded-xl border border-[#EAE3E1] bg-white hover:bg-[#FAF8F7] text-xs font-semibold text-[#1D191A] touch-manipulation"
                            }
                        }
                        on:click=move |_| ctx.select_role(UserRole::Seller)
                    >
                        {move || texts(ctx.lang.get()).sec_switch_to_seller}
                    </button>
                </div>
            </div>
        </div>
    }
}
