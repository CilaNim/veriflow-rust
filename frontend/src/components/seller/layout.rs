use leptos::*;

use crate::app::{AppContext, AppPage, SessionConsent};
use crate::components::seller::SellerSimulatorModal;
use crate::i18n::{texts, Lang};

#[component]
pub fn SellerLayout(children: Children) -> impl IntoView {
    let ctx = use_context::<AppContext>().expect("AppContext must be provided");
    let show_support = create_rw_signal(false);

    let nav_items = [
        AppPage::SellerOverview,
        AppPage::SellerTransactions,
        AppPage::SellerManualReview,
        AppPage::SellerRules,
        AppPage::SellerAnalytics,
        AppPage::SellerIntegrations,
        AppPage::SellerSettings,
    ];

    let label_for = |page: AppPage, lang: Lang| -> &'static str {
        let t = texts(lang);
        match page {
            AppPage::SellerOverview => t.snav_overview,
            AppPage::SellerTransactions => t.snav_transactions,
            AppPage::SellerManualReview => t.snav_manual_review,
            AppPage::SellerRules => t.snav_rules,
            AppPage::SellerAnalytics => t.snav_analytics,
            AppPage::SellerIntegrations => t.snav_integrations,
            AppPage::SellerSettings => t.snav_settings,
            _ => t.snav_overview,
        }
    };

    view! {
        <div class="min-h-screen flex bg-[#FAF8F7] text-[#1D191A]">
            <aside class="hidden md:flex w-[240px] shrink-0 bg-white border-r border-[#EAE3E1] p-4 flex-col justify-between sticky top-0 h-screen">
                <div class="space-y-6">
                    <div class="flex items-center gap-2.5 px-1">
                        <div class="w-9 h-9 rounded-xl bg-[#6B242B] text-white flex items-center justify-center shrink-0">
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
                        <div>
                            <div class="text-sm font-bold text-[#1D191A] leading-tight">
                                {move || texts(ctx.lang.get()).seller_brand}
                            </div>
                            <div class="text-[11px] text-[#6E6567] leading-tight">
                                {move || texts(ctx.lang.get()).brand_name}
                            </div>
                        </div>
                    </div>

                    <nav class="space-y-1">
                        {nav_items
                            .into_iter()
                            .map(|page| {
                                view! {
                                    <button
                                        type="button"
                                        class=move || {
                                            if ctx.active_page.get() == page {
                                                "w-full text-left px-3 py-2 rounded-xl text-xs font-semibold bg-[#6B242B] text-white transition-colors"
                                            } else {
                                                "w-full text-left px-3 py-2 rounded-xl text-xs font-medium text-[#6E6567] hover:bg-[#FAF8F7] hover:text-[#1D191A] transition-colors"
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
                </div>

                <div class="p-3.5 rounded-2xl border border-[#EAE3E1] bg-[#FBF4F3] space-y-2.5">
                    <div class="text-xs font-bold text-[#1D191A]">
                        {move || texts(ctx.lang.get()).shelp_title}
                    </div>
                    <button
                        type="button"
                        class="w-full py-2 px-3 rounded-xl border border-[#EAE3E1] bg-white hover:bg-[#FAF8F7] text-xs font-semibold text-[#1D191A]"
                        on:click=move |_| show_support.set(true)
                    >
                        {move || texts(ctx.lang.get()).shelp_cta}
                    </button>
                </div>
            </aside>

            <div class="flex-1 min-w-0 flex flex-col">
                <header class="sticky top-0 z-20 h-16 bg-white border-b border-[#EAE3E1] px-4 sm:px-6 flex items-center justify-between gap-3">
                    <div class="flex items-center gap-2.5">
                        <span class="px-3 py-1 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7] text-xs font-semibold text-[#1D191A]">
                            {move || format!("{} ⌄", texts(ctx.lang.get()).seller_store_label)}
                        </span>
                        <span class="px-2.5 py-0.5 rounded-full bg-[#F7EFF0] border border-[#E5CFD1] font-mono text-[10px] font-bold text-[#6B242B]">
                            {move || texts(ctx.lang.get()).seller_demo_badge}
                        </span>
                    </div>

                    <div class="flex items-center gap-2">
                        <button
                            type="button"
                            class="hidden lg:inline-flex items-center gap-1 px-2.5 py-1 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7] text-[11px] text-[#6E6567]"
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

                        <span class="hidden xl:inline-flex px-2.5 py-1 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7] font-mono tabular-nums text-[11px] text-[#6E6567]">
                            {move || {
                                let info = ctx.current_ip.get();
                                format!("{} · {}", info.ip, info.country_code)
                            }}
                        </span>

                        <button
                            type="button"
                            class="hidden sm:inline-flex items-center justify-center w-8 h-8 rounded-xl border border-[#EAE3E1] bg-white hover:bg-[#FAF8F7] text-[#6E6567]"
                            on:click=move |_| ctx.navigate(AppPage::SellerAnalytics)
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
                </header>

                <main class="flex-1 w-full max-w-7xl mx-auto p-4 sm:p-6 pb-24 md:pb-8">
                    {children()}
                </main>
            </div>

            <nav class="md:hidden fixed bottom-0 left-0 right-0 z-30 bg-white border-t border-[#EAE3E1] flex items-center justify-around px-1 py-1.5">
                {[
                    AppPage::SellerOverview,
                    AppPage::SellerTransactions,
                    AppPage::SellerManualReview,
                    AppPage::SellerRules,
                    AppPage::SellerSettings,
                ]
                .into_iter()
                .map(|page| {
                    view! {
                        <button
                            type="button"
                            class=move || {
                                if ctx.active_page.get() == page {
                                    "flex-1 py-1.5 px-1 rounded-xl bg-[#F7EFF0] text-[#6B242B] text-[10px] font-semibold text-center truncate"
                                } else {
                                    "flex-1 py-1.5 px-1 rounded-xl text-[#6E6567] text-[10px] font-medium text-center truncate"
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

            <Show when=move || ctx.show_seller_sim.get()>
                <SellerSimulatorModal />
            </Show>

            <Show when=move || show_support.get()>
                <div
                    class="fixed inset-0 z-50 bg-[#1D191A]/40 flex items-center justify-center p-4"
                    on:click=move |_| show_support.set(false)
                >
                    <div
                        class="w-full max-w-lg bg-white border border-[#EAE3E1] rounded-2xl p-6 space-y-4"
                        on:click=move |ev| ev.stop_propagation()
                    >
                        <div class="flex items-center justify-between">
                            <h2 class="text-base font-bold text-[#1D191A]">
                                {move || texts(ctx.lang.get()).shelp_cta}
                            </h2>
                            <button
                                type="button"
                                class="px-2.5 py-1 rounded-lg border border-[#EAE3E1] text-xs"
                                on:click=move |_| show_support.set(false)
                            >
                                {move || texts(ctx.lang.get()).close}
                            </button>
                        </div>

                        <div class="grid grid-cols-1 sm:grid-cols-2 gap-2.5 text-xs">
                            <div class="p-3 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7]">
                                <div class="font-semibold text-[#1D191A]">"Жанара"</div>
                                <div class="font-mono text-[#6B242B]">"@batinmaster"</div>
                                <div class="text-[#6E6567] mt-1">"Project Manager"</div>
                            </div>
                            <div class="p-3 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7]">
                                <div class="font-semibold text-[#1D191A]">"Сальма"</div>
                                <div class="font-mono text-[#6B242B]">"@salma_nazar"</div>
                                <div class="text-[#6E6567] mt-1">"Designer (UI/UX)"</div>
                            </div>
                            <div class="p-3 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7]">
                                <div class="font-semibold text-[#1D191A]">"Бегимай"</div>
                                <div class="font-mono text-[#6B242B]">"@loatheoncyrillic"</div>
                                <div class="text-[#6E6567] mt-1">"Pitcher"</div>
                            </div>
                            <div class="p-3 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7]">
                                <div class="font-semibold text-[#1D191A]">"Бибол"</div>
                                <div class="font-mono text-[#6B242B]">"@CiLaNiM"</div>
                                <div class="text-[#6E6567] mt-1">"Frontend-разработка"</div>
                            </div>
                            <div class="p-3 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7]">
                                <div class="font-semibold text-[#1D191A]">"Суля"</div>
                                <div class="font-mono text-[#6B242B]">"@k_d_r_v"</div>
                                <div class="text-[#6E6567] mt-1">"Backend-разработка"</div>
                            </div>
                        </div>
                    </div>
                </div>
            </Show>
        </div>
    }
}
