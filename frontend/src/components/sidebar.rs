use leptos::*;

use crate::app::{AppContext, AppPage, SessionConsent};
use crate::i18n::{texts, Lang};

#[component]
pub fn Sidebar() -> impl IntoView {
    let ctx = use_context::<AppContext>().expect("AppContext must be provided");

    let nav_items = [
        AppPage::Dashboard,
        AppPage::Simulator,
        AppPage::Activity,
        AppPage::Settings,
    ];

    view! {
        <aside class="w-[240px] shrink-0 bg-white border-r border-[#E5E7EB] flex flex-col justify-between min-h-screen">
            <div class="p-4">
                <div class="flex items-center justify-between pb-4 border-b border-[#E5E7EB]">
                    <div class="flex items-center gap-2.5">
                        <div class="w-7 h-7 rounded bg-gray-900 text-white flex items-center justify-center font-mono text-xs font-semibold">
                            "VF"
                        </div>
                        <div>
                            <div class="text-sm font-semibold text-gray-900 leading-tight">
                                {move || texts(ctx.lang.get()).brand_name}
                            </div>
                            <div class="text-[11px] text-gray-500 leading-tight">
                                {move || texts(ctx.lang.get()).brand_subtitle}
                            </div>
                        </div>
                    </div>
                </div>

                <div class="mt-3 flex items-center justify-between">
                    <span class="text-[11px] font-medium text-gray-400 uppercase tracking-wider">
                        "Lang"
                    </span>
                    <div class="inline-flex rounded border border-[#E5E7EB] bg-[#F9FAFB] p-0.5 text-[11px] font-medium">
                        <button
                            type="button"
                            class=move || {
                                if ctx.lang.get() == Lang::Ru {
                                    "px-2 py-0.5 rounded bg-white text-gray-900 border border-[#E5E7EB]"
                                } else {
                                    "px-2 py-0.5 rounded text-gray-500 hover:text-gray-900"
                                }
                            }
                            on:click=move |_| ctx.set_lang(Lang::Ru)
                        >
                            "RU"
                        </button>
                        <button
                            type="button"
                            class=move || {
                                if ctx.lang.get() == Lang::En {
                                    "px-2 py-0.5 rounded bg-white text-gray-900 border border-[#E5E7EB]"
                                } else {
                                    "px-2 py-0.5 rounded text-gray-500 hover:text-gray-900"
                                }
                            }
                            on:click=move |_| ctx.set_lang(Lang::En)
                        >
                            "EN"
                        </button>
                    </div>
                </div>

                <nav class="mt-5 space-y-1">
                    {nav_items
                        .into_iter()
                        .map(|page| {
                            view! {
                                <button
                                    type="button"
                                    class=move || {
                                        if ctx.active_page.get() == page {
                                            "w-full text-left px-3 py-2 rounded-md text-sm font-medium bg-gray-900 text-white transition-colors"
                                        } else {
                                            "w-full text-left px-3 py-2 rounded-md text-sm font-medium text-gray-600 hover:bg-gray-100 hover:text-gray-900 transition-colors"
                                        }
                                    }
                                    on:click=move |_| ctx.navigate(page)
                                >
                                    {move || {
                                        let t = texts(ctx.lang.get());
                                        match page {
                                            AppPage::Dashboard => t.nav_dashboard,
                                            AppPage::Simulator => t.nav_simulator,
                                            AppPage::Activity => t.nav_activity,
                                            AppPage::Settings => t.nav_settings,
                                        }
                                    }}
                                </button>
                            }
                        })
                        .collect_view()}
                </nav>
            </div>

            <div class="p-4 border-t border-[#E5E7EB] space-y-3">
                <button
                    type="button"
                    class="w-full flex items-center justify-between px-3 py-2 rounded-md border border-[#E5E7EB] bg-[#F9FAFB] hover:bg-gray-100 text-xs transition-colors"
                    on:click=move |_| {
                        let next = match ctx.consent.get_untracked() {
                            SessionConsent::Enabled => SessionConsent::Disabled,
                            _ => SessionConsent::Enabled,
                        };
                        ctx.set_consent(next);
                    }
                >
                    <span class="text-gray-600 font-medium">
                        {move || texts(ctx.lang.get()).sidebar_logging_label}
                    </span>
                    {move || {
                        let t = texts(ctx.lang.get());
                        if ctx.consent.get() == SessionConsent::Enabled {
                            view! {
                                <span class="px-1.5 py-0.5 rounded bg-[#F0FDF4] text-[#15803D] border border-[#BBF7D0] font-mono text-[11px] font-medium">
                                    {t.sidebar_logging_on}
                                </span>
                            }
                        } else {
                            view! {
                                <span class="px-1.5 py-0.5 rounded bg-gray-100 text-gray-600 border border-[#E5E7EB] font-mono text-[11px] font-medium">
                                    {t.sidebar_logging_off}
                                </span>
                            }
                        }
                    }}
                </button>

                <div class="px-3 py-2 rounded-md border border-[#E5E7EB] bg-[#F9FAFB]">
                    <div class="text-[11px] text-gray-500">
                        {move || texts(ctx.lang.get()).sidebar_ip_label}
                    </div>
                    <div class="mt-0.5 font-mono tabular-nums text-xs text-gray-900 truncate">
                        {move || {
                            let info = ctx.current_ip.get();
                            format!("{} · {}", info.ip, info.country_code)
                        }}
                    </div>
                </div>

                <div class="pt-1">
                    <div class="text-xs text-gray-700 font-medium truncate px-1">
                        {move || {
                            ctx.session
                                .get()
                                .map(|s| s.user.email)
                                .unwrap_or_default()
                        }}
                    </div>
                    <button
                        type="button"
                        class="mt-2 w-full py-1.5 px-3 rounded-md border border-[#E5E7EB] bg-white hover:bg-gray-50 text-xs font-medium text-gray-700 transition-colors"
                        on:click=move |_| ctx.logout()
                    >
                        {move || texts(ctx.lang.get()).sidebar_logout}
                    </button>
                </div>
            </div>
        </aside>
    }
}
