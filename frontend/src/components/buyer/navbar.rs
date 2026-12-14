use leptos::*;

use crate::app::{AppContext, AppPage, SessionConsent};
use crate::i18n::{texts, Lang};

#[component]
pub fn BuyerNavbar() -> impl IntoView {
    let ctx = use_context::<AppContext>().expect("AppContext must be provided");

    let nav_items = [
        AppPage::BuyerHome,
        AppPage::BuyerResult,
        AppPage::BuyerHistory,
        AppPage::BuyerBlog,
    ];

    let label_for = |page: AppPage, lang: Lang| -> &'static str {
        let t = texts(lang);
        match page {
            AppPage::BuyerHome => t.nav_buyer_home,
            AppPage::BuyerResult => t.nav_buyer_check,
            AppPage::BuyerHistory => t.nav_buyer_history,
            AppPage::BuyerBlog => t.nav_buyer_blog,
            _ => t.nav_buyer_home,
        }
    };

    view! {
        <header class="sticky top-0 z-30 bg-white border-b border-[#EAE3E1] h-[72px]">
            <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 h-full flex items-center justify-between gap-4">
                <button
                    type="button"
                    class="flex items-center gap-2.5 text-left shrink-0"
                    on:click=move |_| ctx.navigate(AppPage::BuyerHome)
                >
                    <div class="w-9 h-9 rounded-xl bg-[#6B242B] text-white flex items-center justify-center">
                        <svg class="w-5 h-5" viewBox="0 0 24 24" fill="none">
                            <path
                                d="M12 2.5L4.5 5.8V11.8C4.5 16.5 7.7 20.6 12 22C16.3 20.6 19.5 16.5 19.5 11.8V5.8L12 2.5Z"
                                stroke="currentColor"
                                stroke-width="2"
                                stroke-linejoin="round"
                            />
                            <path
                                d="M8.8 12.2L11 14.4L15.4 9.8"
                                stroke="currentColor"
                                stroke-width="2"
                                stroke-linecap="round"
                                stroke-linejoin="round"
                            />
                        </svg>
                    </div>
                    <span class="text-base font-bold text-[#1D191A]">
                        {move || texts(ctx.lang.get()).gateway_brand}
                    </span>
                </button>

                <nav class="hidden md:flex items-center gap-6 h-full">
                    {nav_items
                        .into_iter()
                        .map(|page| {
                            view! {
                                <button
                                    type="button"
                                    class=move || {
                                        if ctx.active_page.get() == page {
                                            "h-full inline-flex items-center border-b-2 border-[#6B242B] text-sm font-semibold text-[#6B242B] px-1"
                                        } else {
                                            "h-full inline-flex items-center border-b-2 border-transparent text-sm font-medium text-[#6E6567] hover:text-[#1D191A] px-1"
                                        }
                                    }
                                    on:click=move |_| ctx.navigate(page)
                                >
                                    {move || label_for(page, ctx.lang.get())}
                                </button>
                            }
                        })
                        .collect_view()}
                </nav>

                <div class="flex items-center gap-2">
                    <span class="hidden lg:inline-flex px-2.5 py-1 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7] font-mono tabular-nums text-[11px] text-[#6E6567]">
                        {move || {
                            let info = ctx.current_ip.get();
                            format!("{} · {}", info.ip, info.country_code)
                        }}
                    </span>

                    <button
                        type="button"
                        class="hidden sm:inline-flex items-center justify-center w-8 h-8 rounded-xl border border-[#EAE3E1] bg-white hover:bg-[#FAF8F7] text-[#6E6567]"
                        title=move || texts(ctx.lang.get()).nav_activity
                        on:click=move |_| ctx.navigate(AppPage::Activity)
                    >
                        <svg class="w-4 h-4" viewBox="0 0 24 24" fill="none">
                            <path
                                d="M15 17H5L6.4 15.6C6.8 15.2 7 14.7 7 14.1V10C7 7.2 9.2 5 12 5C14.8 5 17 7.2 17 10V14.1C17 14.7 17.2 15.2 17.6 15.6L19 17H15ZM10 19C10.5 19.9 11.2 20.5 12 20.5C12.8 20.5 13.5 19.9 14 19"
                                stroke="currentColor"
                                stroke-width="1.8"
                                stroke-linecap="round"
                                stroke-linejoin="round"
                            />
                        </svg>
                    </button>

                    <button
                        type="button"
                        class="hidden xl:inline-flex items-center gap-1 px-2.5 py-1 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7] text-[11px] font-medium text-[#6E6567]"
                        on:click=move |_| {
                            let next = match ctx.consent.get_untracked() {
                                SessionConsent::Enabled => SessionConsent::Disabled,
                                _ => SessionConsent::Enabled,
                            };
                            ctx.set_consent(next);
                        }
                    >
                        <span>{move || texts(ctx.lang.get()).sidebar_logging_label}</span>
                        <span class="font-mono font-semibold text-[#6B242B]">
                            {move || {
                                let t = texts(ctx.lang.get());
                                if ctx.consent.get() == SessionConsent::Enabled {
                                    t.sidebar_logging_on
                                } else {
                                    t.sidebar_logging_off
                                }
                            }}
                        </span>
                    </button>

                    <button
                        type="button"
                        class="px-2.5 py-1.5 rounded-xl border border-[#EAE3E1] bg-white hover:bg-[#FAF8F7] text-xs font-medium text-[#1D191A]"
                        on:click=move |_| ctx.navigate(AppPage::Security)
                    >
                        {move || texts(ctx.lang.get()).nav_security}
                    </button>

                    <button
                        type="button"
                        class="px-2.5 py-1.5 rounded-xl border border-[#EAE3E1] bg-white hover:bg-[#FAF8F7] text-xs font-medium text-[#1D191A]"
                        on:click=move |_| ctx.clear_role()
                    >
                        {move || texts(ctx.lang.get()).nav_switch_role}
                    </button>

                    <div class="inline-flex rounded-xl border border-[#EAE3E1] bg-[#FAF8F7] p-0.5 text-[11px] font-medium">
                        <button
                            type="button"
                            class=move || {
                                if ctx.lang.get() == Lang::Ru {
                                    "px-2 py-0.5 rounded-lg bg-[#6B242B] text-white"
                                } else {
                                    "px-2 py-0.5 rounded-lg text-[#6E6567]"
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
                                    "px-2 py-0.5 rounded-lg bg-[#6B242B] text-white"
                                } else {
                                    "px-2 py-0.5 rounded-lg text-[#6E6567]"
                                }
                            }
                            on:click=move |_| ctx.set_lang(Lang::En)
                        >
                            "EN"
                        </button>
                    </div>

                    <button
                        type="button"
                        class="px-2.5 py-1.5 rounded-xl border border-[#EAE3E1] bg-white hover:bg-[#FAF8F7] text-xs font-medium text-[#6E6567]"
                        on:click=move |_| ctx.logout()
                    >
                        {move || texts(ctx.lang.get()).sidebar_logout}
                    </button>
                </div>
            </div>

            <nav class="md:hidden fixed bottom-0 left-0 right-0 z-30 bg-white border-t border-[#EAE3E1] flex items-center justify-around px-1 py-1.5">
                {nav_items
                    .into_iter()
                    .map(|page| {
                        view! {
                            <button
                                type="button"
                                class=move || {
                                    if ctx.active_page.get() == page {
                                        "flex-1 py-1.5 px-1 rounded-xl bg-[#F7EFF0] text-[#6B242B] text-[11px] font-semibold text-center truncate"
                                    } else {
                                        "flex-1 py-1.5 px-1 rounded-xl text-[#6E6567] text-[11px] font-medium text-center truncate"
                                    }
                                }
                                on:click=move |_| ctx.navigate(page)
                            >
                                {move || label_for(page, ctx.lang.get())}
                            </button>
                        }
                    })
                    .collect_view()}
            </nav>
        </header>
    }
}
