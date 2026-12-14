use leptos::*;

use crate::app::{AppContext, SessionConsent};
use crate::i18n::texts;

#[component]
pub fn ConsentModal() -> impl IntoView {
    let ctx = use_context::<AppContext>().expect("AppContext must be provided");

    view! {
        <div class="fixed inset-0 z-50 bg-gray-900/40 flex items-center justify-center p-4">
            <div class="w-full max-w-md bg-white border border-[#E5E7EB] rounded-lg p-6">
                <div class="flex items-start justify-between gap-3">
                    <h2 class="text-base font-semibold text-gray-900">
                        {move || texts(ctx.lang.get()).consent_title}
                    </h2>
                    <span class="px-2 py-0.5 rounded border border-[#E5E7EB] bg-[#F9FAFB] text-[11px] font-mono text-gray-600">
                        {move || ctx.current_ip.get().ip}
                    </span>
                </div>

                <p class="mt-3 text-sm text-gray-600 leading-relaxed">
                    {move || texts(ctx.lang.get()).consent_body}
                </p>

                <p class="mt-2 text-xs text-gray-500">
                    {move || texts(ctx.lang.get()).consent_note}
                </p>

                <div class="mt-6 flex flex-col sm:flex-row gap-2.5">
                    <button
                        type="button"
                        class="flex-1 py-2 px-4 rounded-md text-sm font-medium bg-[#111827] text-white hover:bg-gray-800 transition-colors"
                        on:click=move |_| ctx.set_consent(SessionConsent::Enabled)
                    >
                        {move || texts(ctx.lang.get()).consent_enable}
                    </button>
                    <button
                        type="button"
                        class="flex-1 py-2 px-4 rounded-md text-sm font-medium bg-white border border-[#E5E7EB] text-gray-700 hover:bg-gray-50 transition-colors"
                        on:click=move |_| ctx.set_consent(SessionConsent::Disabled)
                    >
                        {move || texts(ctx.lang.get()).consent_disable}
                    </button>
                </div>
            </div>
        </div>
    }
}
