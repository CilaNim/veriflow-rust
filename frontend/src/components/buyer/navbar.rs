use leptos::*;

use crate::app::{AppContext, AppPage, SessionConsent};
use crate::i18n::{texts, Lang};

#[component]
pub fn BuyerNavbar() -> impl IntoView {
    let ctx = use_context::<AppContext>().expect("AppContext must be provided");
    let show_mobile_sheet = create_rw_signal(false);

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

    let mobile_label_for = |page: AppPage, lang: Lang| -> &'static str {
        match (lang, page) {
            (Lang::Ru, AppPage::BuyerHome) => "Главная",
            (Lang::Ru, AppPage::BuyerResult) => "Проверка",
            (Lang::Ru, AppPage::BuyerHistory) => "История",
            (Lang::Ru, AppPage::BuyerBlog) => "Советы",
            (Lang::En, AppPage::BuyerHome) => "Home",
            (Lang::En, AppPage::BuyerResult) => "Check",
            (Lang::En, AppPage::BuyerHistory) => "History",
            (Lang::En, AppPage::BuyerBlog) => "Tips",
            _ => "Home",
        }
    };

    let mobile_icon = |page: AppPage| -> View {
        match page {
            AppPage::BuyerHome => view! {
                <svg class="w-4 h-4 mx-auto" viewBox="0 0 24 24" fill="none">
                    <path d="M4 10.5L12 4L20 10.5V19.5C20 20.1 19.6 20.5 19 20.5H5C4.4 20.5 4 20.1 4 19.5V10.5Z" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round" />
                </svg>
            }.into_view(),
            AppPage::BuyerResult => view! {
                <svg class="w-4 h-4 mx-auto" viewBox="0 0 24 24" fill="none">
                    <path d="M12 3L5 6V11.5C5 16 8 19.8 12 21C16 19.8 19 16 19 11.5V6L12 3Z" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round" />
                    <path d="M9 12L11 14L15 10" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" />
                </svg>
            }.into_view(),
            AppPage::BuyerHistory => view! {
                <svg class="w-4 h-4 mx-auto" viewBox="0 0 24 24" fill="none">
                    <circle cx="12" cy="12" r="8.5" stroke="currentColor" stroke-width="1.8" />
                    <path d="M12 7.5V12L15 14" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" />
                </svg>
            }.into_view(),
            _ => view! {
                <svg class="w-4 h-4 mx-auto" viewBox="0 0 24 24" fill="none">
                    <path d="M5 5.5C5 4.7 5.7 4 6.5 4H19V20H6.5C5.7 20 5 19.3 5 18.5V5.5Z" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round" />
                    <path d="M8.5 8.5H15.5M8.5 12H15.5M8.5 15.5H13" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" />
                </svg>
            }.into_view(),
        }
    };

    view! {
        <header class="sticky top-0 z-30 bg-white border-b border-[#EAE3E1] pt-[env(safe-area-inset-top)]">
            <div class="md:hidden h-14 px-3 flex items-center justify-between gap-2">
                <button
                    type="button"
                    class="flex items-center gap-2 text-left min-w-0 min-h-[44px] touch-manipulation"
                    on:click=move |_| ctx.navigate(AppPage::BuyerHome)
                >
                    <div class="w-8 h-8 shrink-0 rounded-xl bg-[#6B242B] text-white flex items-center justify-center">
                        <svg class="w-4 h-4" viewBox="0 0 24 24" fill="none">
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
                    <div class="flex items-center gap-1.5 min-w-0">
                        <span class="text-sm font-bold text-[#1D191A] truncate">
                            {move || texts(ctx.lang.get()).gateway_brand}
                        </span>
                        <span class="px-2 py-0.5 rounded-full bg-[#F7EFF0] border border-[#E5CFD1] text-[10px] font-semibold text-[#6B242B] shrink-0">
                            {move || texts(ctx.lang.get()).nav_role_buyer}
                        </span>
                    </div>
                </button>

                <div class="flex items-center gap-1 shrink-0">
                    <div class="inline-flex rounded-xl border border-[#EAE3E1] bg-[#FAF8F7] p-0.5 text-[11px] font-medium">
                        <button
                            type="button"
                            class=move || {
                                if ctx.lang.get() == Lang::Ru {
                                    "min-h-[36px] min-w-[36px] px-2 rounded-lg bg-[#6B242B] text-white touch-manipulation"
                                } else {
                                    "min-h-[36px] min-w-[36px] px-2 rounded-lg text-[#6E6567] touch-manipulation"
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
                                    "min-h-[36px] min-w-[36px] px-2 rounded-lg bg-[#6B242B] text-white touch-manipulation"
                                } else {
                                    "min-h-[36px] min-w-[36px] px-2 rounded-lg text-[#6E6567] touch-manipulation"
                                }
                            }
                            on:click=move |_| ctx.set_lang(Lang::En)
                        >
                            "EN"
                        </button>
                    </div>

                    <button
                        type="button"
                        class="min-h-[44px] min-w-[44px] inline-flex items-center justify-center rounded-xl border border-[#EAE3E1] bg-[#FAF8F7] touch-manipulation"
                        title=move || texts(ctx.lang.get()).sidebar_logging_label
                        on:click=move |_| {
                            let next = match ctx.consent.get_untracked() {
                                SessionConsent::Enabled => SessionConsent::Disabled,
                                _ => SessionConsent::Enabled,
                            };
                            ctx.set_consent(next);
                        }
                    >
                        <span class=move || {
                            if ctx.consent.get() == SessionConsent::Enabled {
                                "w-2.5 h-2.5 rounded-full bg-[#216E39]"
                            } else {
                                "w-2.5 h-2.5 rounded-full bg-[#9CA3AF]"
                            }
                        }></span>
                    </button>

                    <button
                        type="button"
                        class="min-h-[44px] min-w-[44px] rounded-full bg-[#F7EFF0] border border-[#E5CFD1] text-[#6B242B] text-xs font-bold inline-flex items-center justify-center touch-manipulation"
                        aria-label="Account"
                        on:click=move |_| show_mobile_sheet.set(true)
                    >
                        {move || {
                            ctx.session
                                .get()
                                .and_then(|s| s.user.email.chars().next())
                                .map(|c| c.to_ascii_uppercase().to_string())
                                .unwrap_or_else(|| "U".to_string())
                        }}
                    </button>
                </div>
            </div>

            <div class="hidden md:flex max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 h-[72px] items-center justify-between gap-4">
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

            <nav class="md:hidden fixed bottom-0 inset-x-0 z-40 bg-white/95 border-t border-[#EAE3E1] pb-[calc(0.5rem+env(safe-area-inset-bottom))] pt-1 px-1 grid grid-cols-4 gap-1">
                {nav_items
                    .into_iter()
                    .map(|page| {
                        view! {
                            <button
                                type="button"
                                class=move || {
                                    if ctx.active_page.get() == page {
                                        "min-h-[44px] min-w-[44px] py-1 px-1 rounded-xl bg-[#F7EFF0] text-[#6B242B] flex flex-col items-center justify-center gap-0.5 touch-manipulation"
                                    } else {
                                        "min-h-[44px] min-w-[44px] py-1 px-1 rounded-xl text-[#6E6567] flex flex-col items-center justify-center gap-0.5 touch-manipulation"
                                    }
                                }
                                on:click=move |_| ctx.navigate(page)
                            >
                                {mobile_icon(page)}
                                <span class="text-[11px] font-semibold leading-tight truncate max-w-full">
                                    {move || mobile_label_for(page, ctx.lang.get())}
                                </span>
                            </button>
                        }
                    })
                    .collect_view()}
            </nav>

            <Show when=move || show_mobile_sheet.get()>
                <div
                    class="md:hidden fixed inset-0 z-50 bg-[#1D191A]/40 flex items-end"
                    on:click=move |_| show_mobile_sheet.set(false)
                >
                    <div
                        class="w-full bg-white border-t border-[#EAE3E1] rounded-t-2xl p-5 pb-[calc(1.25rem+env(safe-area-inset-bottom))] space-y-4"
                        on:click=|ev| ev.stop_propagation()
                    >
                        <div class="flex items-center justify-between gap-3">
                            <div class="min-w-0">
                                <div class="text-sm font-bold text-[#1D191A] truncate">
                                    {move || {
                                        ctx.session
                                            .get()
                                            .map(|s| s.user.full_name)
                                            .unwrap_or_default()
                                    }}
                                </div>
                                <div class="text-xs text-[#6E6567] truncate">
                                    {move || {
                                        ctx.session
                                            .get()
                                            .map(|s| s.user.email)
                                            .unwrap_or_default()
                                    }}
                                </div>
                            </div>
                            <button
                                type="button"
                                class="min-h-[44px] min-w-[44px] px-3 rounded-xl border border-[#EAE3E1] bg-white text-xs font-medium text-[#1D191A] touch-manipulation"
                                on:click=move |_| show_mobile_sheet.set(false)
                            >
                                {move || texts(ctx.lang.get()).close}
                            </button>
                        </div>

                        <div class="p-3 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7] flex items-center justify-between gap-2 text-xs">
                            <span class="text-[#6E6567]">{move || texts(ctx.lang.get()).auth_ip_label}</span>
                            <span class="font-mono tabular-nums font-semibold text-[#1D191A] break-all text-right">
                                {move || {
                                    let info = ctx.current_ip.get();
                                    format!("{} ({})", info.ip, info.country_code)
                                }}
                            </span>
                        </div>

                        <div class="space-y-2">
                            <button
                                type="button"
                                class="w-full min-h-[44px] px-4 py-2.5 rounded-xl border border-[#EAE3E1] bg-white text-left text-sm font-medium text-[#1D191A] touch-manipulation"
                                on:click=move |_| {
                                    show_mobile_sheet.set(false);
                                    ctx.navigate(AppPage::Security);
                                }
                            >
                                {move || texts(ctx.lang.get()).nav_security}
                            </button>
                            <button
                                type="button"
                                class="w-full min-h-[44px] px-4 py-2.5 rounded-xl border border-[#EAE3E1] bg-white text-left text-sm font-medium text-[#1D191A] touch-manipulation"
                                on:click=move |_| {
                                    show_mobile_sheet.set(false);
                                    ctx.navigate(AppPage::Activity);
                                }
                            >
                                {move || texts(ctx.lang.get()).nav_activity}
                            </button>
                            <button
                                type="button"
                                class="w-full min-h-[44px] px-4 py-2.5 rounded-xl border border-[#EAE3E1] bg-white flex items-center justify-between text-sm font-medium text-[#1D191A] touch-manipulation"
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
                                class="w-full min-h-[44px] px-4 py-2.5 rounded-xl border border-[#EAE3E1] bg-white text-left text-sm font-medium text-[#1D191A] touch-manipulation"
                                on:click=move |_| {
                                    show_mobile_sheet.set(false);
                                    ctx.clear_role();
                                }
                            >
                                {move || texts(ctx.lang.get()).nav_switch_role}
                            </button>
                            <button
                                type="button"
                                class="w-full min-h-[44px] px-4 py-2.5 rounded-xl border border-[#F2C4C2] bg-[#FBECEB] text-left text-sm font-semibold text-[#B92D2D] touch-manipulation"
                                on:click=move |_| {
                                    show_mobile_sheet.set(false);
                                    ctx.logout();
                                }
                            >
                                {move || texts(ctx.lang.get()).sidebar_logout}
                            </button>
                        </div>
                    </div>
                </div>
            </Show>
        </header>
    }
}
