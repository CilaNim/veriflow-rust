use leptos::*;

use crate::app::{AppContext, UserRole};
use crate::i18n::{texts, Lang};

#[component]
pub fn RoleGatewayView() -> impl IntoView {
    let ctx = use_context::<AppContext>().expect("AppContext must be provided");

    view! {
        <div
            class="min-h-[100dvh] bg-[#FAF8F7] text-[#1D191A] flex flex-col"
            style="background-image: radial-gradient(circle at 72% 28%, rgba(107, 36, 43, 0.07), transparent 55%);"
        >
            <header class="w-full max-w-6xl mx-auto px-4 sm:px-6 pt-[calc(1rem+env(safe-area-inset-top))] pb-4 flex items-center justify-between gap-3">
                <div class="flex items-center gap-2.5">
                    <div class="w-8 h-8 rounded-xl bg-[#6B242B] text-white flex items-center justify-center font-mono text-xs font-semibold">
                        "VF"
                    </div>
                    <div>
                        <div class="text-sm font-semibold text-[#1D191A] leading-tight">
                            {move || texts(ctx.lang.get()).gateway_brand}
                        </div>
                        <div class="text-[11px] text-[#6E6567] leading-tight">
                            {move || texts(ctx.lang.get()).brand_name}
                        </div>
                    </div>
                </div>

                <div class="flex items-center gap-3">
                    <div class="hidden sm:flex items-center gap-2 px-3 py-1.5 rounded-xl border border-[#EAE3E1] bg-white text-xs text-[#6E6567]">
                        <span>{move || texts(ctx.lang.get()).auth_ip_label}</span>
                        <span class="font-mono tabular-nums text-[#1D191A] font-medium">
                            {move || {
                                let info = ctx.current_ip.get();
                                format!("{} · {}", info.ip, info.country_code)
                            }}
                        </span>
                    </div>

                    <div class="inline-flex rounded-xl border border-[#EAE3E1] bg-white p-0.5 text-xs font-medium">
                        <button
                            type="button"
                            class=move || {
                                if ctx.lang.get() == Lang::Ru {
                                    "min-h-[44px] min-w-[44px] px-3 py-1 rounded-lg bg-[#6B242B] text-white touch-manipulation"
                                } else {
                                    "min-h-[44px] min-w-[44px] px-3 py-1 rounded-lg text-[#6E6567] hover:text-[#1D191A] touch-manipulation"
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
                                    "min-h-[44px] min-w-[44px] px-3 py-1 rounded-lg bg-[#6B242B] text-white touch-manipulation"
                                } else {
                                    "min-h-[44px] min-w-[44px] px-3 py-1 rounded-lg text-[#6E6567] hover:text-[#1D191A] touch-manipulation"
                                }
                            }
                            on:click=move |_| ctx.set_lang(Lang::En)
                        >
                            "EN"
                        </button>
                    </div>
                </div>
            </header>

            <main class="flex-1 flex items-center justify-center px-4 py-8">
                <div class="w-full max-w-4xl space-y-8">
                    <div class="text-center space-y-3">
                        <span class="inline-flex items-center px-3 py-1 rounded-full bg-[#F7EFF0] border border-[#E5CFD1] text-xs font-semibold text-[#6B242B]">
                            {move || texts(ctx.lang.get()).gateway_badge}
                        </span>
                        <h1 class="text-2xl sm:text-3xl font-bold text-[#1D191A] tracking-tight">
                            {move || texts(ctx.lang.get()).gateway_title}
                        </h1>
                        <p class="text-sm sm:text-base text-[#6E6567] max-w-2xl mx-auto">
                            {move || texts(ctx.lang.get()).gateway_subtitle}
                        </p>
                    </div>

                    <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                        <div class="bg-white border border-[#EAE3E1] rounded-2xl p-5 sm:p-6 flex flex-col justify-between gap-6">
                            <div class="space-y-4">
                                <div>
                                    <span class="font-mono text-[11px] font-semibold uppercase tracking-wider text-[#6B242B]">
                                        {move || texts(ctx.lang.get()).nav_role_buyer}
                                    </span>
                                    <h2 class="mt-1 text-xl font-bold text-[#1D191A]">
                                        {move || texts(ctx.lang.get()).gateway_buyer_title}
                                    </h2>
                                    <p class="mt-2 text-sm text-[#6E6567] leading-relaxed">
                                        {move || texts(ctx.lang.get()).gateway_buyer_desc}
                                    </p>
                                </div>

                                <ul class="space-y-2 text-xs text-[#1D191A]">
                                    <li class="flex items-start gap-2">
                                        <span class="font-mono text-[#6B242B] font-semibold">"01"</span>
                                        <span>{move || texts(ctx.lang.get()).gateway_buyer_b1}</span>
                                    </li>
                                    <li class="flex items-start gap-2">
                                        <span class="font-mono text-[#6B242B] font-semibold">"02"</span>
                                        <span>{move || texts(ctx.lang.get()).gateway_buyer_b2}</span>
                                    </li>
                                    <li class="flex items-start gap-2">
                                        <span class="font-mono text-[#6B242B] font-semibold">"03"</span>
                                        <span>{move || texts(ctx.lang.get()).gateway_buyer_b3}</span>
                                    </li>
                                </ul>
                            </div>

                            <button
                                type="button"
                                class="w-full py-3.5 px-4 min-h-[44px] touch-manipulation rounded-xl bg-[#6B242B] hover:bg-[#561C22] text-sm font-semibold text-white transition-colors"
                                on:click=move |_| ctx.select_role(UserRole::Buyer)
                            >
                                {move || texts(ctx.lang.get()).gateway_buyer_cta}
                            </button>
                        </div>

                        <div class="bg-white border border-[#EAE3E1] rounded-2xl p-5 sm:p-6 flex flex-col justify-between gap-6">
                            <div class="space-y-4">
                                <div>
                                    <span class="font-mono text-[11px] font-semibold uppercase tracking-wider text-[#6B242B]">
                                        {move || texts(ctx.lang.get()).nav_role_seller}
                                    </span>
                                    <h2 class="mt-1 text-xl font-bold text-[#1D191A]">
                                        {move || texts(ctx.lang.get()).gateway_seller_title}
                                    </h2>
                                    <p class="mt-2 text-sm text-[#6E6567] leading-relaxed">
                                        {move || texts(ctx.lang.get()).gateway_seller_desc}
                                    </p>
                                </div>

                                <ul class="space-y-2 text-xs text-[#1D191A]">
                                    <li class="flex items-start gap-2">
                                        <span class="font-mono text-[#6B242B] font-semibold">"01"</span>
                                        <span>{move || texts(ctx.lang.get()).gateway_seller_b1}</span>
                                    </li>
                                    <li class="flex items-start gap-2">
                                        <span class="font-mono text-[#6B242B] font-semibold">"02"</span>
                                        <span>{move || texts(ctx.lang.get()).gateway_seller_b2}</span>
                                    </li>
                                    <li class="flex items-start gap-2">
                                        <span class="font-mono text-[#6B242B] font-semibold">"03"</span>
                                        <span>{move || texts(ctx.lang.get()).gateway_seller_b3}</span>
                                    </li>
                                </ul>
                            </div>

                            <button
                                type="button"
                                class="w-full py-3.5 px-4 min-h-[44px] touch-manipulation rounded-xl border border-[#EAE3E1] bg-white hover:bg-[#FAF8F7] text-sm font-semibold text-[#1D191A] transition-colors"
                                on:click=move |_| ctx.select_role(UserRole::Seller)
                            >
                                {move || texts(ctx.lang.get()).gateway_seller_cta}
                            </button>
                        </div>
                    </div>
                </div>
            </main>
        </div>
    }
}
