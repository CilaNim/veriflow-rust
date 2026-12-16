use leptos::*;

use crate::app::{AppContext, SessionConsent};
use crate::i18n::texts;

#[component]
pub fn ConsentModal() -> impl IntoView {
    let ctx = use_context::<AppContext>().expect("AppContext must be provided");

    view! {
        <div class="fixed inset-0 z-50 bg-[#1D191A]/40 flex items-end sm:items-center justify-center sm:p-4">
            <div class="w-full sm:max-w-md bg-white border border-[#EAE3E1] rounded-t-2xl sm:rounded-2xl p-5 pb-[calc(1.25rem+env(safe-area-inset-bottom))] sm:p-6">
                <div class="flex items-start justify-between gap-3">
                    <h2 class="text-base font-bold text-[#1D191A]">
                        {move || texts(ctx.lang.get()).consent_title}
                    </h2>
                    <span class="px-2.5 py-0.5 rounded-lg border border-[#EAE3E1] bg-[#FAF8F7] text-[11px] font-mono tabular-nums text-[#6E6567] break-all shrink-0">
                        {move || ctx.current_ip.get().ip}
                    </span>
                </div>

                <p class="mt-3 text-sm text-[#1D191A] leading-relaxed">
                    {move || texts(ctx.lang.get()).consent_body}
                </p>

                <p class="mt-2 text-xs text-[#6E6567]">
                    {move || texts(ctx.lang.get()).consent_note}
                </p>

                <div class="mt-6 flex flex-col gap-2.5">
                    <button
                        type="button"
                        class="w-full min-h-[44px] py-3 px-4 rounded-xl text-sm font-semibold bg-[#6B242B] text-white hover:bg-[#561C22] transition-colors touch-manipulation"
                        on:click=move |_| ctx.set_consent(SessionConsent::Enabled)
                    >
                        {move || texts(ctx.lang.get()).consent_enable}
                    </button>
                    <button
                        type="button"
                        class="w-full min-h-[44px] py-3 px-4 rounded-xl text-sm font-medium bg-white border border-[#EAE3E1] text-[#1D191A] hover:bg-[#FAF8F7] transition-colors touch-manipulation"
                        on:click=move |_| ctx.set_consent(SessionConsent::Disabled)
                    >
                        {move || texts(ctx.lang.get()).consent_disable}
                    </button>
                </div>
            </div>
        </div>
    }
}
