use leptos::*;

use crate::app::{AppContext, UserRole};
use crate::i18n::texts;

#[component]
pub fn BuyerBlogView() -> impl IntoView {
    let ctx = use_context::<AppContext>().expect("AppContext must be provided");

    view! {
        <div class="space-y-6 pb-24 md:pb-10">
            <div>
                <h1 class="text-xl font-bold text-[#1D191A]">
                    {move || texts(ctx.lang.get()).bblog_title}
                </h1>
                <p class="mt-0.5 text-sm text-[#6E6567]">
                    {move || texts(ctx.lang.get()).bblog_subtitle}
                </p>
            </div>

            <div class="grid grid-cols-1 lg:grid-cols-3 gap-5">
                <article class="bg-white border border-[#EAE3E1] rounded-2xl p-6 space-y-3">
                    <span class="inline-block px-2.5 py-0.5 rounded-lg bg-[#F7EFF0] text-[#6B242B] text-[11px] font-semibold">
                        {move || texts(ctx.lang.get()).bblog_art1_tag}
                    </span>
                    <h2 class="text-base font-bold text-[#1D191A] leading-snug">
                        {move || texts(ctx.lang.get()).bblog_art1_title}
                    </h2>
                    <p class="text-xs font-medium text-[#6E6567]">
                        {move || texts(ctx.lang.get()).bblog_art1_summary}
                    </p>
                    <p class="text-xs text-[#1D191A] leading-relaxed pt-2 border-t border-[#EAE3E1]">
                        {move || texts(ctx.lang.get()).bblog_art1_body}
                    </p>
                </article>

                <article class="bg-white border border-[#EAE3E1] rounded-2xl p-6 space-y-3">
                    <span class="inline-block px-2.5 py-0.5 rounded-lg bg-[#F7EFF0] text-[#6B242B] text-[11px] font-semibold">
                        {move || texts(ctx.lang.get()).bblog_art2_tag}
                    </span>
                    <h2 class="text-base font-bold text-[#1D191A] leading-snug">
                        {move || texts(ctx.lang.get()).bblog_art2_title}
                    </h2>
                    <p class="text-xs font-medium text-[#6E6567]">
                        {move || texts(ctx.lang.get()).bblog_art2_summary}
                    </p>
                    <p class="text-xs text-[#1D191A] leading-relaxed pt-2 border-t border-[#EAE3E1]">
                        {move || texts(ctx.lang.get()).bblog_art2_body}
                    </p>
                </article>

                <article class="bg-white border border-[#EAE3E1] rounded-2xl p-6 space-y-3">
                    <span class="inline-block px-2.5 py-0.5 rounded-lg bg-[#F7EFF0] text-[#6B242B] text-[11px] font-semibold">
                        {move || texts(ctx.lang.get()).bblog_art3_tag}
                    </span>
                    <h2 class="text-base font-bold text-[#1D191A] leading-snug">
                        {move || texts(ctx.lang.get()).bblog_art3_title}
                    </h2>
                    <p class="text-xs font-medium text-[#6E6567]">
                        {move || texts(ctx.lang.get()).bblog_art3_summary}
                    </p>
                    <p class="text-xs text-[#1D191A] leading-relaxed pt-2 border-t border-[#EAE3E1]">
                        {move || texts(ctx.lang.get()).bblog_art3_body}
                    </p>
                </article>
            </div>

            <div class="bg-white border border-[#EAE3E1] rounded-2xl p-6 flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
                <div>
                    <h2 class="text-base font-bold text-[#1D191A]">
                        {move || texts(ctx.lang.get()).bblog_pro_title}
                    </h2>
                    <p class="mt-1 text-xs text-[#6E6567]">
                        {move || texts(ctx.lang.get()).bblog_pro_body}
                    </p>
                </div>
                <button
                    type="button"
                    class="min-h-[44px] w-full sm:w-auto px-5 py-2.5 rounded-xl bg-[#6B242B] hover:bg-[#561C22] text-xs font-semibold text-white shrink-0 touch-manipulation"
                    on:click=move |_| ctx.select_role(UserRole::Seller)
                >
                    {move || texts(ctx.lang.get()).bblog_pro_cta}
                </button>
            </div>
        </div>
    }
}
