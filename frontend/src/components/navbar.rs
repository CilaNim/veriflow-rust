use leptos::*;

use crate::app::{AppContext, AppPage, SessionConsent, UserRole};
use crate::i18n::{texts, Lang};

#[component]
pub fn Navbar() -> impl IntoView {
    let ctx = use_context::<AppContext>().expect("AppContext must be provided");

    let buyer_pages = [
        AppPage::BuyerHome,
        AppPage::BuyerHistory,
        AppPage::BuyerBlog,
        AppPage::Activity,
        AppPage::Security,
    ];
    let seller_pages = [
        AppPage::SellerDashboard,
        AppPage::SellerSimulator,
        AppPage::SellerSettings,
        AppPage::Activity,
        AppPage::Security,
    ];

    let page_label = move |page: AppPage, lang: Lang| -> &'static str {
        let t = texts(lang);
        match page {
            AppPage::BuyerHome | AppPage::BuyerResult => t.nav_buyer_check,
            AppPage::BuyerHistory => t.nav_buyer_history,
            AppPage::BuyerBlog => t.nav_buyer_blog,
            AppPage::SellerDashboard => t.nav_seller_monitor,
            AppPage::SellerSimulator => t.nav_seller_sim,
            AppPage::SellerSettings => t.nav_seller_rules,
            AppPage::Activity => t.nav_activity,
            AppPage::Security => t.nav_security,
        }
    };

    view! {
        <header class="sticky top-0 z-30 bg-white border-b border-[#EAE3E1]">
            <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 h-16 flex items-center justify-between gap-3">
                <div class="flex items-center gap-3 shrink-0">
                    <button
                        type="button"
                        class="flex items-center gap-2.5 text-left"
                        on:click=move |_| {
                            let home = match ctx.role_selected.get_untracked() {
                                Some(UserRole::Seller) => AppPage::SellerDashboard,
                                _ => AppPage::BuyerHome,
                            };
                            ctx.navigate(home);
                        }
                    >
                        <div class="w-8 h-8 rounded-xl bg-[#6B242B] text-white flex items-center justify-center font-mono text-xs font-semibold">
                            "VF"
                        </div>
                        <div>
                            <div class="text-sm font-bold text-[#1D191A] leading-tight">
                                {move || texts(ctx.lang.get()).brand_name}
                            </div>
                            <div class="text-[11px] font-medium text-[#6B242B] leading-tight">
                                {move || {
                                    let t = texts(ctx.lang.get());
                                    match ctx.role_selected.get() {
                                        Some(UserRole::Seller) => t.nav_role_seller,
                                        _ => t.nav_role_buyer,
                                    }
                                }}
                            </div>
                        </div>
                    </button>
                </div>

                <nav class="hidden md:flex items-center gap-1">
                    {move || {
                        let role = ctx.role_selected.get().unwrap_or(UserRole::Buyer);
                        let pages = if role == UserRole::Seller {
                            seller_pages.to_vec()
                        } else {
                            buyer_pages.to_vec()
                        };
                        pages
                            .into_iter()
                            .map(|page| {
                                view! {
                                    <button
                                        type="button"
                                        class=move || {
                                            let current = ctx.active_page.get();
                                            let is_active = current == page
                                                || (page == AppPage::BuyerHome && current == AppPage::BuyerResult);
                                            if is_active {
                                                "px-3 py-1.5 rounded-xl text-xs font-semibold bg-[#6B242B] text-white transition-colors"
                                            } else {
                                                "px-3 py-1.5 rounded-xl text-xs font-medium text-[#6E6567] hover:bg-[#FAF8F7] hover:text-[#1D191A] transition-colors"
                                            }
                                        }
                                        on:click=move |_| ctx.navigate(page)
                                    >
                                        {move || page_label(page, ctx.lang.get())}
                                    </button>
                                }
                            })
                            .collect_view()
                    }}
                </nav>

                <div class="flex items-center gap-2">
                    <button
                        type="button"
                        class="hidden lg:inline-flex items-center gap-1.5 px-2.5 py-1 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7] text-[11px] font-medium text-[#6E6567] hover:text-[#1D191A]"
                        on:click=move |_| {
                            let next = match ctx.consent.get_untracked() {
                                SessionConsent::Enabled => SessionConsent::Disabled,
                                _ => SessionConsent::Enabled,
                            };
                            ctx.set_consent(next);
                        }
                    >
                        <span>{move || texts(ctx.lang.get()).sidebar_logging_label}</span>
                        {move || {
                            let t = texts(ctx.lang.get());
                            if ctx.consent.get() == SessionConsent::Enabled {
                                view! { <span class="font-mono text-[#216E39] font-semibold">{t.sidebar_logging_on}</span> }
                            } else {
                                view! { <span class="font-mono text-[#6E6567] font-semibold">{t.sidebar_logging_off}</span> }
                            }
                        }}
                    </button>

                    <span class="hidden xl:inline-flex px-2.5 py-1 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7] font-mono tabular-nums text-[11px] text-[#6E6567]">
                        {move || {
                            let info = ctx.current_ip.get();
                            format!("{} · {}", info.ip, info.country_code)
                        }}
                    </span>

                    <button
                        type="button"
                        class="px-2.5 py-1 rounded-xl border border-[#EAE3E1] bg-white hover:bg-[#FAF8F7] text-xs font-medium text-[#1D191A]"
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
                        class="px-2.5 py-1 rounded-xl border border-[#EAE3E1] bg-white hover:bg-[#FAF8F7] text-xs font-medium text-[#6E6567] hover:text-[#1D191A]"
                        on:click=move |_| ctx.logout()
                    >
                        {move || texts(ctx.lang.get()).sidebar_logout}
                    </button>
                </div>
            </div>

            <nav class="md:hidden fixed bottom-0 left-0 right-0 z-30 bg-white border-t border-[#EAE3E1] flex items-center justify-around px-1 py-1.5">
                {move || {
                    let role = ctx.role_selected.get().unwrap_or(UserRole::Buyer);
                    let pages = if role == UserRole::Seller {
                        seller_pages.to_vec()
                    } else {
                        buyer_pages.to_vec()
                    };
                    pages
                        .into_iter()
                        .map(|page| {
                            view! {
                                <button
                                    type="button"
                                    class=move || {
                                        let current = ctx.active_page.get();
                                        let is_active = current == page
                                            || (page == AppPage::BuyerHome && current == AppPage::BuyerResult);
                                        if is_active {
                                            "flex-1 py-1.5 px-1 rounded-xl bg-[#F7EFF0] text-[#6B242B] text-[11px] font-semibold text-center truncate"
                                        } else {
                                            "flex-1 py-1.5 px-1 rounded-xl text-[#6E6567] text-[11px] font-medium text-center truncate"
                                        }
                                    }
                                    on:click=move |_| ctx.navigate(page)
                                >
                                    {move || page_label(page, ctx.lang.get())}
                                </button>
                            }
                        })
                        .collect_view()
                }}
            </nav>
        </header>
    }
}
