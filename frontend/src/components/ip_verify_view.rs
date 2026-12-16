use leptos::*;

use crate::api;
use crate::app::AppContext;
use crate::i18n::{texts, Lang};
use crate::types::VerifyIpRequest;

#[component]
pub fn IpVerifyView() -> impl IntoView {
    let ctx = use_context::<AppContext>().expect("AppContext must be provided");

    let code = create_rw_signal(String::new());
    let loading = create_rw_signal(false);
    let error_msg = create_rw_signal(Option::<String>::None);

    let on_submit = move |ev: ev::SubmitEvent| {
        ev.prevent_default();
        if loading.get_untracked() {
            return;
        }
        let Some(challenge) = ctx.pending_ip_challenge.get_untracked() else {
            return;
        };
        let code_val = code.get_untracked().trim().to_string();
        if code_val.len() != 6 {
            let lang = ctx.lang.get_untracked();
            error_msg.set(Some(match lang {
                Lang::Ru => "Введите 6-значный код подтверждения.".to_string(),
                Lang::En => "Please enter the 6-digit verification code.".to_string(),
            }));
            return;
        }

        loading.set(true);
        error_msg.set(None);

        spawn_local(async move {
            let res = api::verify_ip(&VerifyIpRequest {
                challenge_id: challenge.challenge_id,
                code: code_val,
            })
            .await;
            loading.set(false);
            match res {
                Ok(auth) => {
                    ctx.set_session(Some(auth));
                }
                Err(err) => {
                    error_msg.set(Some(err));
                }
            }
        });
    };

    view! {
        <div class="min-h-[100dvh] bg-[#FAF8F7] flex items-center justify-center px-4 py-6 sm:py-10">
            <div class="w-full max-w-md mx-auto bg-white border border-[#EAE3E1] rounded-2xl p-5 sm:p-8 space-y-5">
                {move || {
                    let t = texts(ctx.lang.get());
                    let Some(challenge) = ctx.pending_ip_challenge.get() else {
                        return view! { <div></div> }.into_view();
                    };

                    view! {
                        <div class="space-y-2">
                            <span class="inline-flex items-center px-2.5 py-0.5 rounded-full bg-[#FDF5E7] border border-[#F3D9AD] text-[11px] font-semibold text-[#B56A10]">
                                {t.ip_verify_badge}
                            </span>
                            <h1 class="text-lg font-bold text-[#1D191A]">
                                {t.ip_verify_title}
                            </h1>
                            <p class="text-xs text-[#6E6567] leading-relaxed">
                                {t.ip_verify_subtitle}
                            </p>
                        </div>

                        <div class="p-3.5 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7] space-y-2 text-xs">
                            <div class="flex items-center justify-between gap-2">
                                <span class="text-[#6E6567] shrink-0">{t.ip_verify_email_label}</span>
                                <span class="font-mono font-medium text-[#1D191A] break-all text-right">{challenge.masked_email}</span>
                            </div>
                            <div class="flex items-center justify-between gap-2">
                                <span class="text-[#6E6567] shrink-0">{t.ip_verify_ip_label}</span>
                                <span class="font-mono tabular-nums font-medium text-[#B56A10] break-all text-right">
                                    {format!("{} ({})", challenge.detected_ip, challenge.detected_country)}
                                </span>
                            </div>
                        </div>

                        {challenge.demo_hint_code.map(|hint| view! {
                            <div class="p-3 rounded-xl border border-[#EAE3E1] bg-[#F7EFF0] flex items-center justify-between gap-2 text-xs">
                                <span class="text-[#6B242B] font-medium">{t.ip_verify_hint_label}</span>
                                <span class="font-mono tabular-nums font-bold text-[#6B242B] tracking-widest">
                                    {hint}
                                </span>
                            </div>
                        })}

                        <form class="space-y-4" on:submit=on_submit>
                            <div>
                                <label class="block text-xs font-medium text-[#1D191A] mb-1">
                                    {t.ip_verify_code_label}
                                </label>
                                <input
                                    type="text"
                                    inputmode="numeric"
                                    pattern="[0-9]*"
                                    autocomplete="one-time-code"
                                    maxlength="6"
                                    required
                                    class="w-full h-12 px-3 py-2 text-center font-mono tabular-nums text-base md:text-sm tracking-widest bg-white border border-[#EAE3E1] rounded-xl focus:outline-none focus:border-[#6B242B]"
                                    placeholder=t.ip_verify_code_placeholder
                                    prop:value=move || code.get()
                                    on:input=move |ev| code.set(event_target_value(&ev))
                                />
                            </div>

                            {move || {
                                error_msg.get().map(|err| view! {
                                    <div class="px-3 py-2 rounded-xl bg-[#FBECEB] border border-[#F2C4C2] text-xs text-[#B92D2D]">
                                        {err}
                                    </div>
                                })
                            }}

                            <button
                                type="submit"
                                disabled=move || loading.get()
                                class="w-full min-h-[44px] py-3 px-4 rounded-xl bg-[#6B242B] hover:bg-[#561C22] text-sm font-semibold text-white disabled:opacity-60 transition-colors touch-manipulation"
                            >
                                {move || {
                                    let cur_t = texts(ctx.lang.get());
                                    if loading.get() { cur_t.ip_verify_submitting } else { cur_t.ip_verify_submit }
                                }}
                            </button>

                            <button
                                type="button"
                                class="w-full min-h-[44px] py-2.5 px-4 rounded-xl border border-[#EAE3E1] bg-white hover:bg-[#FAF8F7] text-xs font-medium text-[#6E6567] touch-manipulation"
                                on:click=move |_| ctx.set_pending_challenge(None)
                            >
                                {t.ip_verify_back}
                            </button>
                        </form>
                    }.into_view()
                }}
            </div>
        </div>
    }
}
