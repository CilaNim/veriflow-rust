use leptos::*;

use crate::api;
use crate::app::{AppContext, AppPage, UserRole};
use crate::i18n::{platform_label, texts, Lang};
use crate::types::AnalyzeBuyerCheckRequest;

#[component]
pub fn BuyerHomeView() -> impl IntoView {
    let ctx = use_context::<AppContext>().expect("AppContext must be provided");

    let target_input = create_rw_signal("shop.bags.kg".to_string());
    let platform = create_rw_signal("instagram".to_string());
    let platform_explicit = create_rw_signal(false);
    let show_details = create_rw_signal(false);
    let use_deal_overrides = create_rw_signal(false);

    let seller_price = create_rw_signal("4500".to_string());
    let market_price = create_rw_signal("4800".to_string());
    let currency = create_rw_signal("KGS".to_string());
    let account_age_days = create_rw_signal("410".to_string());
    let review_count = create_rw_signal("148".to_string());
    let rating = create_rw_signal("4.9".to_string());
    let contact_email = create_rw_signal("hello@bags.kg".to_string());
    let requires_full_prepayment = create_rw_signal(false);
    let refuses_pickup = create_rw_signal(false);
    let uses_personal_card_transfer = create_rw_signal(false);
    let stock_photos_suspected = create_rw_signal(false);

    let submitting = create_rw_signal(false);
    let error_msg = create_rw_signal(Option::<String>::None);

    let apply_preset = move |preset: &str| {
        error_msg.set(None);
        show_details.set(true);
        use_deal_overrides.set(true);
        platform_explicit.set(true);
        match preset {
            "safe" => {
                target_input.set("shop.bags.kg".to_string());
                platform.set("instagram".to_string());
                seller_price.set("4500".to_string());
                market_price.set("4800".to_string());
                currency.set("KGS".to_string());
                account_age_days.set("410".to_string());
                review_count.set("148".to_string());
                rating.set("4.9".to_string());
                contact_email.set("hello@bags.kg".to_string());
                requires_full_prepayment.set(false);
                refuses_pickup.set(false);
                uses_personal_card_transfer.set(false);
                stock_photos_suspected.set(false);
            }
            "iphone" => {
                target_input.set("http://apple-iphone-sale.xyz".to_string());
                platform.set("website".to_string());
                seller_price.set("340".to_string());
                market_price.set("1150".to_string());
                currency.set("USD".to_string());
                account_age_days.set("6".to_string());
                review_count.set("1".to_string());
                rating.set("2.8".to_string());
                contact_email.set("promo@tempmail.com".to_string());
                requires_full_prepayment.set(true);
                refuses_pickup.set(true);
                uses_personal_card_transfer.set(true);
                stock_photos_suspected.set(true);
            }
            "insta" => {
                target_input.set("@trend_drop_bishkek".to_string());
                platform.set("instagram".to_string());
                seller_price.set("95".to_string());
                market_price.set("185".to_string());
                currency.set("USD".to_string());
                account_age_days.set("19".to_string());
                review_count.set("3".to_string());
                rating.set("3.5".to_string());
                contact_email.set("drop.shop@gmail.com".to_string());
                requires_full_prepayment.set(true);
                refuses_pickup.set(true);
                uses_personal_card_transfer.set(true);
                stock_photos_suspected.set(true);
            }
            "crypto" => {
                target_input.set("https://xn--bit-exch-91a.top".to_string());
                platform.set("telegram".to_string());
                seller_price.set("2100".to_string());
                market_price.set("2500".to_string());
                currency.set("USD".to_string());
                account_age_days.set("4".to_string());
                review_count.set("0".to_string());
                rating.set("0.0".to_string());
                contact_email.set("desk@guerrillamail.com".to_string());
                requires_full_prepayment.set(true);
                refuses_pickup.set(true);
                uses_personal_card_transfer.set(true);
                stock_photos_suspected.set(false);
            }
            _ => {}
        }
    };

    let run_check = move || {
        if submitting.get_untracked() {
            return;
        }
        let target = target_input.get_untracked().trim().to_string();
        if target.is_empty() {
            let lang = ctx.lang.get_untracked();
            error_msg.set(Some(match lang {
                Lang::Ru => "Укажите ссылку на магазин или @ник продавца.".to_string(),
                Lang::En => "Please enter a store URL or seller @handle.".to_string(),
            }));
            return;
        }
        let Some(auth) = ctx.session.get_untracked() else {
            return;
        };

        let req = if use_deal_overrides.get_untracked() {
            let s_price = seller_price.get_untracked().trim().parse::<f64>().ok().filter(|v| *v > 0.0);
            let m_price = market_price.get_untracked().trim().parse::<f64>().ok().filter(|v| *v > 0.0);
            let email_val = contact_email.get_untracked().trim().to_string();
            AnalyzeBuyerCheckRequest {
                target_input: target,
                platform: platform_explicit.get_untracked().then(|| platform.get_untracked()),
                seller_price: s_price,
                market_price: m_price,
                currency: Some(currency.get_untracked()),
                account_age_days: account_age_days.get_untracked().trim().parse::<i32>().ok(),
                review_count: review_count.get_untracked().trim().parse::<u32>().ok(),
                rating: rating.get_untracked().trim().parse::<f64>().ok().map(|r| r.clamp(0.0, 5.0)),
                requires_full_prepayment: Some(requires_full_prepayment.get_untracked()),
                refuses_pickup: Some(refuses_pickup.get_untracked()),
                uses_personal_card_transfer: Some(uses_personal_card_transfer.get_untracked()),
                stock_photos_suspected: Some(stock_photos_suspected.get_untracked()),
                contact_email: (!email_val.is_empty()).then_some(email_val),
            }
        } else {
            AnalyzeBuyerCheckRequest {
                target_input: target,
                platform: platform_explicit.get_untracked().then(|| platform.get_untracked()),
                ..Default::default()
            }
        };

        submitting.set(true);
        error_msg.set(None);

        let token = auth.id_token;
        spawn_local(async move {
            let res = api::analyze_buyer_check(&token, &req).await;
            submitting.set(false);
            match res {
                Ok(record) => {
                    ctx.log_event(
                        "buyer_home",
                        "analyze_seller",
                        format!(
                            "Checked {} -> {} (trust {})",
                            record.normalized_seller, record.verdict, record.trust_score
                        ),
                    );
                    ctx.selected_buyer_check.set(Some(record));
                    ctx.trigger_refresh();
                    ctx.navigate(AppPage::BuyerResult);
                }
                Err(err) => error_msg.set(Some(err)),
            }
        });
    };

    let on_submit = move |ev: ev::SubmitEvent| {
        ev.prevent_default();
        run_check();
    };

    create_effect(move |_| {
        if let Some(shared) = ctx.shared_target_url.get() {
            let trimmed = shared.trim().to_string();
            ctx.shared_target_url.set(None);
            if !trimmed.is_empty() {
                target_input.set(trimmed);
                use_deal_overrides.set(false);
                platform_explicit.set(false);
                run_check();
            }
        }
    });

    let platforms = ["instagram", "telegram", "wildberries", "ozon", "lalafo", "website"];
    let currencies = ["KGS", "USD", "KZT", "RUB", "EUR"];

    view! {
        <div class="space-y-8 pb-24 md:pb-10">
            <section class="grid grid-cols-1 lg:grid-cols-12 gap-6 items-center">
                <div class="lg:col-span-5 space-y-4">
                    <span class="inline-flex items-center px-3 py-1 rounded-full bg-[#F7EFF0] border border-[#E5CFD1] text-xs font-semibold text-[#6B242B]">
                        {move || texts(ctx.lang.get()).bh_hero_badge}
                    </span>

                    <h1 class="text-3xl sm:text-[44px] font-bold text-[#1D191A] leading-tight tracking-tight">
                        <span>{move || texts(ctx.lang.get()).bh_hero_title_pre}</span>
                        <span class="text-[#6B242B]">{move || texts(ctx.lang.get()).bh_hero_title_accent}</span>
                    </h1>

                    <p class="text-sm text-[#6E6567] leading-relaxed">
                        {move || texts(ctx.lang.get()).bh_hero_subtitle}
                    </p>

                    <form class="space-y-3" on:submit=on_submit>
                        <div class="flex flex-col sm:flex-row gap-2 bg-white border border-[#EAE3E1] rounded-2xl p-1.5">
                            <input
                                type="url"
                                inputmode="url"
                                autocapitalize="none"
                                autocorrect="off"
                                class="w-full h-12 px-3 py-2 text-base md:text-sm font-mono bg-transparent focus:outline-none"
                                placeholder=move || texts(ctx.lang.get()).bh_input_placeholder
                                prop:value=move || target_input.get()
                                on:input=move |ev| {
                                    target_input.set(event_target_value(&ev));
                                    use_deal_overrides.set(false);
                                    platform_explicit.set(false);
                                }
                            />
                            <button
                                type="submit"
                                disabled=move || submitting.get()
                                class="w-full sm:w-auto h-12 min-h-[44px] px-5 py-2.5 rounded-xl bg-[#6B242B] hover:bg-[#561C22] text-sm font-semibold text-white disabled:opacity-60 shrink-0 touch-manipulation"
                            >
                                {move || {
                                    let t = texts(ctx.lang.get());
                                    if submitting.get() { t.bh_checking_btn } else { t.bh_check_btn }
                                }}
                            </button>
                        </div>

                        <div class="space-y-1.5">
                            <div class="text-[11px] font-medium text-[#6E6567]">
                                {move || texts(ctx.lang.get()).bh_platforms_label}
                            </div>
                            <div class="flex flex-wrap gap-1.5">
                                {platforms
                                    .into_iter()
                                    .map(|p| {
                                        view! {
                                            <button
                                                type="button"
                                                class=move || {
                                                    if platform.get() == p {
                                                        "min-h-[44px] sm:min-h-[36px] px-3.5 py-1.5 rounded-full text-xs font-semibold bg-[#F7EFF0] border border-[#6B242B] text-[#6B242B] touch-manipulation"
                                                    } else {
                                                        "min-h-[44px] sm:min-h-[36px] px-3.5 py-1.5 rounded-full text-xs font-medium bg-white border border-[#EAE3E1] text-[#1D191A] touch-manipulation"
                                                    }
                                                }
                                                on:click=move |_| {
                                                    platform.set(p.to_string());
                                                    platform_explicit.set(true);
                                                }
                                            >
                                                {move || platform_label(ctx.lang.get(), p)}
                                            </button>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        </div>

                        <div class="flex flex-wrap items-center justify-between gap-2 pt-1">
                            <div class="flex flex-wrap gap-1.5">
                                <button
                                    type="button"
                                    class="min-h-[44px] sm:min-h-[36px] px-3 py-1.5 rounded-lg border border-[#EAE3E1] bg-white hover:bg-[#F7EFF0] text-[11px] font-medium text-[#1D191A] touch-manipulation"
                                    on:click=move |_| apply_preset("safe")
                                >
                                    {move || texts(ctx.lang.get()).bh_preset_safe}
                                </button>
                                <button
                                    type="button"
                                    class="min-h-[44px] sm:min-h-[36px] px-3 py-1.5 rounded-lg border border-[#EAE3E1] bg-white hover:bg-[#F7EFF0] text-[11px] font-medium text-[#1D191A] touch-manipulation"
                                    on:click=move |_| apply_preset("iphone")
                                >
                                    {move || texts(ctx.lang.get()).bh_preset_iphone}
                                </button>
                                <button
                                    type="button"
                                    class="min-h-[44px] sm:min-h-[36px] px-3 py-1.5 rounded-lg border border-[#EAE3E1] bg-white hover:bg-[#F7EFF0] text-[11px] font-medium text-[#1D191A] touch-manipulation"
                                    on:click=move |_| apply_preset("insta")
                                >
                                    {move || texts(ctx.lang.get()).bh_preset_insta}
                                </button>
                                <button
                                    type="button"
                                    class="min-h-[44px] sm:min-h-[36px] px-3 py-1.5 rounded-lg border border-[#EAE3E1] bg-white hover:bg-[#F7EFF0] text-[11px] font-medium text-[#1D191A] touch-manipulation"
                                    on:click=move |_| apply_preset("crypto")
                                >
                                    {move || texts(ctx.lang.get()).bh_preset_crypto}
                                </button>
                            </div>

                            <button
                                type="button"
                                class="min-h-[44px] sm:min-h-[36px] px-3 py-1.5 rounded-lg border border-[#EAE3E1] bg-white text-[11px] font-medium text-[#6E6567] touch-manipulation"
                                on:click=move |_| show_details.update(|v| *v = !*v)
                            >
                                {move || {
                                    let t = texts(ctx.lang.get());
                                    if show_details.get() { t.bh_hide_details } else { t.bh_toggle_details }
                                }}
                            </button>
                        </div>

                        <Show when=move || show_details.get()>
                            <div class="bg-white border border-[#EAE3E1] rounded-2xl p-4 space-y-3">
                                <div class="grid grid-cols-1 sm:grid-cols-3 gap-2.5">
                                    <div>
                                        <label class="block text-[11px] text-[#6E6567] mb-1">
                                            {move || texts(ctx.lang.get()).bh_seller_price_label}
                                        </label>
                                        <input
                                            type="number"
                                            inputmode="decimal"
                                            step="0.01"
                                            class="w-full h-11 px-2.5 py-1.5 text-base md:text-sm font-mono bg-white border border-[#EAE3E1] rounded-xl"
                                            prop:value=move || seller_price.get()
                                            on:input=move |ev| {
                                                seller_price.set(event_target_value(&ev));
                                                use_deal_overrides.set(true);
                                            }
                                        />
                                    </div>
                                    <div>
                                        <label class="block text-[11px] text-[#6E6567] mb-1">
                                            {move || texts(ctx.lang.get()).bh_market_price_label}
                                        </label>
                                        <input
                                            type="number"
                                            inputmode="decimal"
                                            step="0.01"
                                            class="w-full h-11 px-2.5 py-1.5 text-base md:text-sm font-mono bg-white border border-[#EAE3E1] rounded-xl"
                                            prop:value=move || market_price.get()
                                            on:input=move |ev| {
                                                market_price.set(event_target_value(&ev));
                                                use_deal_overrides.set(true);
                                            }
                                        />
                                    </div>
                                    <div>
                                        <label class="block text-[11px] text-[#6E6567] mb-1">
                                            {move || texts(ctx.lang.get()).bh_currency_label}
                                        </label>
                                        <select
                                            class="w-full h-11 px-2.5 py-1.5 text-base md:text-sm font-mono bg-white border border-[#EAE3E1] rounded-xl"
                                            prop:value=move || currency.get()
                                            on:change=move |ev| {
                                                currency.set(event_target_value(&ev));
                                                use_deal_overrides.set(true);
                                            }
                                        >
                                            {currencies.into_iter().map(|c| view! { <option value=c>{c}</option> }).collect_view()}
                                        </select>
                                    </div>
                                </div>

                                <div class="grid grid-cols-1 sm:grid-cols-3 gap-2.5">
                                    <div>
                                        <label class="block text-[11px] text-[#6E6567] mb-1">
                                            {move || texts(ctx.lang.get()).bh_account_age_label}
                                        </label>
                                        <input
                                            type="number"
                                            inputmode="decimal"
                                            class="w-full h-11 px-2.5 py-1.5 text-base md:text-sm font-mono bg-white border border-[#EAE3E1] rounded-xl"
                                            prop:value=move || account_age_days.get()
                                            on:input=move |ev| {
                                                account_age_days.set(event_target_value(&ev));
                                                use_deal_overrides.set(true);
                                            }
                                        />
                                    </div>
                                    <div>
                                        <label class="block text-[11px] text-[#6E6567] mb-1">
                                            {move || texts(ctx.lang.get()).bh_reviews_label}
                                        </label>
                                        <input
                                            type="number"
                                            inputmode="decimal"
                                            class="w-full h-11 px-2.5 py-1.5 text-base md:text-sm font-mono bg-white border border-[#EAE3E1] rounded-xl"
                                            prop:value=move || review_count.get()
                                            on:input=move |ev| {
                                                review_count.set(event_target_value(&ev));
                                                use_deal_overrides.set(true);
                                            }
                                        />
                                    </div>
                                    <div>
                                        <label class="block text-[11px] text-[#6E6567] mb-1">
                                            {move || texts(ctx.lang.get()).bh_rating_label}
                                        </label>
                                        <input
                                            type="number"
                                            inputmode="decimal"
                                            step="0.1"
                                            class="w-full h-11 px-2.5 py-1.5 text-base md:text-sm font-mono bg-white border border-[#EAE3E1] rounded-xl"
                                            prop:value=move || rating.get()
                                            on:input=move |ev| {
                                                rating.set(event_target_value(&ev));
                                                use_deal_overrides.set(true);
                                            }
                                        />
                                    </div>
                                </div>

                                <div>
                                    <label class="block text-[11px] text-[#6E6567] mb-1">
                                        {move || texts(ctx.lang.get()).bh_contact_email_label}
                                    </label>
                                    <input
                                        type="email"
                                        inputmode="email"
                                        autocapitalize="none"
                                        autocorrect="off"
                                        class="w-full h-11 px-2.5 py-1.5 text-base md:text-sm bg-white border border-[#EAE3E1] rounded-xl"
                                        prop:value=move || contact_email.get()
                                        on:input=move |ev| {
                                            contact_email.set(event_target_value(&ev));
                                            use_deal_overrides.set(true);
                                        }
                                    />
                                </div>

                                <div class="grid grid-cols-1 sm:grid-cols-2 gap-2 text-xs text-[#1D191A]">
                                    <label class="flex items-center gap-2.5 min-h-[44px] cursor-pointer touch-manipulation">
                                        <input
                                            type="checkbox"
                                            class="w-5 h-5"
                                            prop:checked=move || requires_full_prepayment.get()
                                            on:change=move |ev| {
                                                requires_full_prepayment.set(event_target_checked(&ev));
                                                use_deal_overrides.set(true);
                                            }
                                        />
                                        <span>{move || texts(ctx.lang.get()).bh_flag_prepayment}</span>
                                    </label>
                                    <label class="flex items-center gap-2.5 min-h-[44px] cursor-pointer touch-manipulation">
                                        <input
                                            type="checkbox"
                                            class="w-5 h-5"
                                            prop:checked=move || refuses_pickup.get()
                                            on:change=move |ev| {
                                                refuses_pickup.set(event_target_checked(&ev));
                                                use_deal_overrides.set(true);
                                            }
                                        />
                                        <span>{move || texts(ctx.lang.get()).bh_flag_no_pickup}</span>
                                    </label>
                                    <label class="flex items-center gap-2.5 min-h-[44px] cursor-pointer touch-manipulation">
                                        <input
                                            type="checkbox"
                                            class="w-5 h-5"
                                            prop:checked=move || uses_personal_card_transfer.get()
                                            on:change=move |ev| {
                                                uses_personal_card_transfer.set(event_target_checked(&ev));
                                                use_deal_overrides.set(true);
                                            }
                                        />
                                        <span>{move || texts(ctx.lang.get()).bh_flag_personal_card}</span>
                                    </label>
                                    <label class="flex items-center gap-2.5 min-h-[44px] cursor-pointer touch-manipulation">
                                        <input
                                            type="checkbox"
                                            class="w-5 h-5"
                                            prop:checked=move || stock_photos_suspected.get()
                                            on:change=move |ev| {
                                                stock_photos_suspected.set(event_target_checked(&ev));
                                                use_deal_overrides.set(true);
                                            }
                                        />
                                        <span>{move || texts(ctx.lang.get()).bh_flag_stock_photos}</span>
                                    </label>
                                </div>
                            </div>
                        </Show>

                        {move || {
                            error_msg.get().map(|err| view! {
                                <div class="px-3 py-2 rounded-xl bg-[#FBECEB] border border-[#F2C4C2] text-xs text-[#B92D2D]">
                                    {err}
                                </div>
                            })
                        }}
                    </form>
                </div>

                <div class="lg:col-span-4 flex items-center justify-center">
                    <div
                        class="w-full max-w-[280px] aspect-square mx-auto rounded-full flex items-center justify-center"
                        style="background: radial-gradient(circle, #EED9D8 0%, #FAF8F7 72%);"
                    >
                        <div class="relative w-52 bg-white border border-[#EAE3E1] rounded-2xl p-3" style="transform: rotate(-3deg);">
                            <div class="flex gap-1.5 mb-2">
                                <span class="w-2 h-2 rounded-full bg-[#E2D8D5]"></span>
                                <span class="w-2 h-2 rounded-full bg-[#E2D8D5]"></span>
                                <span class="w-2 h-2 rounded-full bg-[#E2D8D5]"></span>
                            </div>
                            <div class="h-28 rounded-xl bg-[#FBF4F3] flex items-center justify-center">
                                <svg class="w-16 h-16" viewBox="0 0 64 64" fill="none">
                                    <path d="M22 22V17C22 11.5 26.5 7 32 7C37.5 7 42 11.5 42 17V22" stroke="#6B242B" stroke-width="3.5" stroke-linecap="round" />
                                    <rect x="12" y="22" width="40" height="32" rx="8" fill="#8D3D43" stroke="#6B242B" stroke-width="2.5" />
                                    <path d="M12 31C20 35 44 35 52 31" stroke="#FAF8F7" stroke-width="2" stroke-linecap="round" />
                                    <circle cx="32" cy="34" r="3" fill="#FAF8F7" />
                                </svg>
                            </div>
                            <div class="absolute -right-3 -bottom-3 w-11 h-11 rounded-xl bg-[#6B242B] border-2 border-white flex items-center justify-center text-white">
                                <svg class="w-5 h-5" viewBox="0 0 24 24" fill="none">
                                    <path d="M12 2.5L4.5 5.8V11.8C4.5 16.5 7.7 20.6 12 22C16.3 20.6 19.5 16.5 19.5 11.8V5.8L12 2.5Z" stroke="currentColor" stroke-width="2" stroke-linejoin="round" />
                                    <path d="M8.8 12.2L11 14.4L15.4 9.8" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" />
                                </svg>
                            </div>
                        </div>
                    </div>
                </div>

                <aside class="lg:col-span-3 bg-white border border-[#EAE3E1] rounded-2xl p-4 space-y-2.5">
                    <h2 class="text-sm font-bold text-[#1D191A]">
                        {move || texts(ctx.lang.get()).bh_how_title}
                    </h2>
                    <div class="p-3 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7]">
                        <div class="font-mono text-[11px] font-bold text-[#6B242B]">"01"</div>
                        <div class="text-xs font-semibold text-[#1D191A]">{move || texts(ctx.lang.get()).bh_how1_title}</div>
                        <div class="text-[11px] text-[#6E6567]">{move || texts(ctx.lang.get()).bh_how1_desc}</div>
                    </div>
                    <div class="text-center font-mono text-xs text-[#6B242B] font-bold">"↓"</div>
                    <div class="p-3 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7]">
                        <div class="font-mono text-[11px] font-bold text-[#6B242B]">"02"</div>
                        <div class="text-xs font-semibold text-[#1D191A]">{move || texts(ctx.lang.get()).bh_how2_title}</div>
                        <div class="text-[11px] text-[#6E6567]">{move || texts(ctx.lang.get()).bh_how2_desc}</div>
                    </div>
                    <div class="text-center font-mono text-xs text-[#6B242B] font-bold">"↓"</div>
                    <div class="p-3 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7]">
                        <div class="font-mono text-[11px] font-bold text-[#6B242B]">"03"</div>
                        <div class="text-xs font-semibold text-[#1D191A]">{move || texts(ctx.lang.get()).bh_how3_title}</div>
                        <div class="text-[11px] text-[#6E6567]">{move || texts(ctx.lang.get()).bh_how3_desc}</div>
                    </div>
                </aside>
            </section>

            <section class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
                <div class="bg-white border border-[#EAE3E1] rounded-2xl p-5">
                    <div class="text-sm font-semibold text-[#1D191A]">{move || texts(ctx.lang.get()).bh_adv1_title}</div>
                    <p class="mt-1 text-xs text-[#6E6567]">{move || texts(ctx.lang.get()).bh_adv1_desc}</p>
                </div>
                <div class="bg-white border border-[#EAE3E1] rounded-2xl p-5">
                    <div class="text-sm font-semibold text-[#1D191A]">{move || texts(ctx.lang.get()).bh_adv2_title}</div>
                    <p class="mt-1 text-xs text-[#6E6567]">{move || texts(ctx.lang.get()).bh_adv2_desc}</p>
                </div>
                <div class="bg-white border border-[#EAE3E1] rounded-2xl p-5">
                    <div class="text-sm font-semibold text-[#1D191A]">{move || texts(ctx.lang.get()).bh_adv3_title}</div>
                    <p class="mt-1 text-xs text-[#6E6567]">{move || texts(ctx.lang.get()).bh_adv3_desc}</p>
                </div>
                <div class="bg-white border border-[#EAE3E1] rounded-2xl p-5">
                    <div class="text-sm font-semibold text-[#1D191A]">{move || texts(ctx.lang.get()).bh_adv4_title}</div>
                    <p class="mt-1 text-xs text-[#6E6567]">{move || texts(ctx.lang.get()).bh_adv4_desc}</p>
                </div>
            </section>

            <section class="grid grid-cols-1 lg:grid-cols-12 gap-5">
                <div class="lg:col-span-8 bg-white border border-[#EAE3E1] rounded-2xl p-6 space-y-4">
                    <div class="flex items-start justify-between gap-3">
                        <div>
                            <div class="text-xs font-semibold uppercase tracking-wider text-[#6E6567]">
                                {move || texts(ctx.lang.get()).bh_example_title}
                            </div>
                            <div class="mt-1 font-mono text-base font-bold text-[#1D191A]">"shop.bags.kg"</div>
                        </div>
                        <span class="px-3 py-1 rounded-full bg-[#EDF7F0] border border-[#C6E6CF] text-xs font-semibold text-[#216E39]">
                            {move || texts(ctx.lang.get()).bh_example_risk_low}
                        </span>
                    </div>

                    <div class="flex items-center gap-4">
                        <div class="font-mono tabular-nums">
                            <span class="text-3xl font-bold text-[#1D191A]">"82"</span>
                            <span class="text-sm text-[#6E6567]">"/100"</span>
                        </div>
                        <div class="flex-1 h-2 bg-[#EAE3E1] rounded-full overflow-hidden">
                            <div class="h-full bg-[#216E39] rounded-full" style="width: 82%;"></div>
                        </div>
                    </div>

                    <button
                        type="button"
                        class="min-h-[44px] w-full sm:w-auto px-4 py-2.5 rounded-xl border border-[#EAE3E1] bg-white hover:bg-[#FAF8F7] text-xs font-semibold text-[#1D191A] touch-manipulation"
                        on:click=move |_| {
                            apply_preset("safe");
                            run_check();
                        }
                    >
                        {move || texts(ctx.lang.get()).bh_check_btn}
                    </button>
                </div>

                <div class="lg:col-span-4 bg-[#FBF4F3] border border-[#EAE3E1] rounded-2xl p-6 flex flex-col justify-between gap-4">
                    <div class="space-y-2">
                        <h3 class="text-base font-bold text-[#1D191A]">
                            {move || texts(ctx.lang.get()).bh_tips_card_title}
                        </h3>
                        <p class="text-xs text-[#6E6567] leading-relaxed">
                            {move || texts(ctx.lang.get()).bh_tips_card_desc}
                        </p>
                    </div>
                    <button
                        type="button"
                        class="min-h-[44px] w-full sm:w-auto px-4 py-2.5 rounded-xl bg-[#6B242B] hover:bg-[#561C22] text-xs font-semibold text-white self-start touch-manipulation"
                        on:click=move |_| ctx.navigate(AppPage::BuyerBlog)
                    >
                        {move || texts(ctx.lang.get()).bh_tips_card_cta}
                    </button>
                </div>
            </section>

            <section
                class="rounded-2xl p-5 sm:p-7 text-white flex flex-col md:flex-row md:items-center md:justify-between gap-5"
                style="background: linear-gradient(135deg, #5A1920 0%, #7D2B33 100%);"
            >
                <div class="flex items-start gap-4">
                    <div class="w-11 h-11 rounded-xl bg-white/15 flex items-center justify-center shrink-0">
                        <svg class="w-5 h-5" viewBox="0 0 24 24" fill="none">
                            <path d="M3 18L4.5 7L9.5 11.5L12 5L14.5 11.5L19.5 7L21 18H3Z" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round" />
                        </svg>
                    </div>
                    <div class="space-y-2">
                        <h2 class="text-lg font-bold">{move || texts(ctx.lang.get()).bh_pro_title}</h2>
                        <ul class="flex flex-wrap gap-x-6 gap-y-1 text-xs text-[#F9EFEF]">
                            <li>{move || format!("✓ {}", texts(ctx.lang.get()).bh_pro_b1)}</li>
                            <li>{move || format!("✓ {}", texts(ctx.lang.get()).bh_pro_b2)}</li>
                            <li>{move || format!("✓ {}", texts(ctx.lang.get()).bh_pro_b3)}</li>
                        </ul>
                    </div>
                </div>

                <button
                    type="button"
                    class="min-h-[44px] w-full md:w-auto px-5 py-2.5 rounded-xl bg-[#FAF8F7] text-[#5A1920] text-xs font-bold shrink-0 touch-manipulation"
                    on:click=move |_| ctx.select_role(UserRole::Seller)
                >
                    {move || texts(ctx.lang.get()).bh_pro_cta}
                </button>
            </section>
        </div>
    }
}
