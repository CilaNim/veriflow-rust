use leptos::*;

use crate::api;
use crate::app::{AppContext, AppPage};
use crate::i18n::{platform_label, texts, Lang};
use crate::types::AnalyzeBuyerCheckRequest;

#[component]
pub fn BuyerHomeView() -> impl IntoView {
    let ctx = use_context::<AppContext>().expect("AppContext must be provided");

    let target_input = create_rw_signal(String::new());
    let platform = create_rw_signal("instagram".to_string());
    let show_details = create_rw_signal(false);
    let seller_price = create_rw_signal("420.00".to_string());
    let market_price = create_rw_signal("1100.00".to_string());
    let currency = create_rw_signal("USD".to_string());
    let account_age_days = create_rw_signal("12".to_string());
    let review_count = create_rw_signal("2".to_string());
    let rating = create_rw_signal("3.1".to_string());
    let contact_email = create_rw_signal(String::new());
    let requires_full_prepayment = create_rw_signal(true);
    let refuses_pickup = create_rw_signal(true);
    let uses_personal_card_transfer = create_rw_signal(true);
    let stock_photos_suspected = create_rw_signal(false);

    let submitting = create_rw_signal(false);
    let error_msg = create_rw_signal(Option::<String>::None);

    let apply_preset = move |preset: &str| {
        error_msg.set(None);
        show_details.set(true);
        match preset {
            "safe" => {
                target_input.set("https://www.ozon.ru/seller/official-tech".to_string());
                platform.set("ozon".to_string());
                seller_price.set("980.00".to_string());
                market_price.set("1020.00".to_string());
                currency.set("USD".to_string());
                account_age_days.set("940".to_string());
                review_count.set("412".to_string());
                rating.set("4.9".to_string());
                contact_email.set("support@ozon.ru".to_string());
                requires_full_prepayment.set(false);
                refuses_pickup.set(false);
                uses_personal_card_transfer.set(false);
                stock_photos_suspected.set(false);
            }
            "iphone" => {
                target_input.set("http://apple-iphone-sale.xyz".to_string());
                platform.set("website".to_string());
                seller_price.set("340.00".to_string());
                market_price.set("1150.00".to_string());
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
                seller_price.set("95.00".to_string());
                market_price.set("185.00".to_string());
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
                seller_price.set("2100.00".to_string());
                market_price.set("2500.00".to_string());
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

    let on_submit = move |ev: ev::SubmitEvent| {
        ev.prevent_default();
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

        let s_price = seller_price
            .get_untracked()
            .trim()
            .parse::<f64>()
            .unwrap_or(100.0)
            .max(0.01);
        let m_price = market_price
            .get_untracked()
            .trim()
            .parse::<f64>()
            .unwrap_or(s_price)
            .max(0.01);

        let req = AnalyzeBuyerCheckRequest {
            target_input: target,
            platform: platform.get_untracked(),
            seller_price: s_price,
            market_price: m_price,
            currency: currency.get_untracked(),
            account_age_days: account_age_days
                .get_untracked()
                .trim()
                .parse::<i32>()
                .unwrap_or(30),
            review_count: review_count
                .get_untracked()
                .trim()
                .parse::<u32>()
                .unwrap_or(0),
            rating: rating
                .get_untracked()
                .trim()
                .parse::<f64>()
                .unwrap_or(4.0)
                .clamp(0.0, 5.0),
            requires_full_prepayment: requires_full_prepayment.get_untracked(),
            refuses_pickup: refuses_pickup.get_untracked(),
            uses_personal_card_transfer: uses_personal_card_transfer.get_untracked(),
            stock_photos_suspected: stock_photos_suspected.get_untracked(),
            contact_email: contact_email.get_untracked().trim().to_string(),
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

    let platforms = ["instagram", "telegram", "wildberries", "ozon", "lalafo", "website"];
    let currencies = ["USD", "KGS", "KZT", "RUB", "EUR"];

    view! {
        <div class="space-y-8">
            <section
                class="bg-white border border-[#EAE3E1] rounded-2xl p-6 sm:p-8"
                style="background-image: radial-gradient(circle at 72% 28%, rgba(107, 36, 43, 0.07), transparent 55%);"
            >
                <div class="max-w-3xl space-y-4">
                    <span class="inline-flex items-center px-3 py-1 rounded-full bg-[#F7EFF0] border border-[#E5CFD1] text-xs font-semibold text-[#6B242B]">
                        {move || texts(ctx.lang.get()).bh_hero_badge}
                    </span>
                    <h1 class="text-2xl sm:text-3xl font-bold text-[#1D191A] tracking-tight">
                        {move || texts(ctx.lang.get()).bh_hero_title}
                    </h1>
                    <p class="text-sm sm:text-base text-[#6E6567] leading-relaxed">
                        {move || texts(ctx.lang.get()).bh_hero_subtitle}
                    </p>
                </div>

                <form class="mt-6 space-y-4" on:submit=on_submit>
                    <div class="flex flex-col sm:flex-row gap-3">
                        <input
                            type="text"
                            class="flex-1 px-4 py-3 text-sm font-mono bg-white border border-[#EAE3E1] rounded-xl focus:outline-none focus:border-[#6B242B]"
                            placeholder=move || texts(ctx.lang.get()).bh_input_placeholder
                            prop:value=move || target_input.get()
                            on:input=move |ev| target_input.set(event_target_value(&ev))
                        />
                        <button
                            type="submit"
                            disabled=move || submitting.get()
                            class="px-6 py-3 rounded-xl bg-[#6B242B] hover:bg-[#561C22] text-sm font-semibold text-white disabled:opacity-60 transition-colors shrink-0"
                        >
                            {move || {
                                let t = texts(ctx.lang.get());
                                if submitting.get() { t.bh_checking_btn } else { t.bh_check_btn }
                            }}
                        </button>
                    </div>

                    <div class="flex flex-wrap items-center gap-2">
                        {platforms
                            .into_iter()
                            .map(|p| {
                                view! {
                                    <button
                                        type="button"
                                        class=move || {
                                            if platform.get() == p {
                                                "px-3 py-1 rounded-full text-xs font-semibold bg-[#6B242B] text-white"
                                            } else {
                                                "px-3 py-1 rounded-full text-xs font-medium bg-white border border-[#EAE3E1] text-[#6E6567] hover:text-[#1D191A]"
                                            }
                                        }
                                        on:click=move |_| platform.set(p.to_string())
                                    >
                                        {move || platform_label(ctx.lang.get(), p)}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>

                    <div class="pt-1 flex flex-wrap items-center justify-between gap-3">
                        <div class="flex flex-wrap items-center gap-2">
                            <span class="text-[11px] font-semibold uppercase tracking-wider text-[#6E6567]">
                                {move || texts(ctx.lang.get()).bh_presets_label}
                            </span>
                            <button
                                type="button"
                                class="px-2.5 py-1 rounded-lg border border-[#EAE3E1] bg-[#FAF8F7] hover:bg-[#F7EFF0] text-xs text-[#1D191A]"
                                on:click=move |_| apply_preset("safe")
                            >
                                {move || texts(ctx.lang.get()).bh_preset_safe}
                            </button>
                            <button
                                type="button"
                                class="px-2.5 py-1 rounded-lg border border-[#EAE3E1] bg-[#FAF8F7] hover:bg-[#F7EFF0] text-xs text-[#1D191A]"
                                on:click=move |_| apply_preset("iphone")
                            >
                                {move || texts(ctx.lang.get()).bh_preset_iphone}
                            </button>
                            <button
                                type="button"
                                class="px-2.5 py-1 rounded-lg border border-[#EAE3E1] bg-[#FAF8F7] hover:bg-[#F7EFF0] text-xs text-[#1D191A]"
                                on:click=move |_| apply_preset("insta")
                            >
                                {move || texts(ctx.lang.get()).bh_preset_insta}
                            </button>
                            <button
                                type="button"
                                class="px-2.5 py-1 rounded-lg border border-[#EAE3E1] bg-[#FAF8F7] hover:bg-[#F7EFF0] text-xs text-[#1D191A]"
                                on:click=move |_| apply_preset("crypto")
                            >
                                {move || texts(ctx.lang.get()).bh_preset_crypto}
                            </button>
                        </div>

                        <button
                            type="button"
                            class="px-3 py-1 rounded-xl border border-[#EAE3E1] bg-white hover:bg-[#FAF8F7] text-xs font-medium text-[#1D191A]"
                            on:click=move |_| show_details.update(|v| *v = !*v)
                        >
                            {move || {
                                let t = texts(ctx.lang.get());
                                if show_details.get() { t.bh_hide_details } else { t.bh_toggle_details }
                            }}
                        </button>
                    </div>

                    <Show when=move || show_details.get()>
                        <div class="pt-4 border-t border-[#EAE3E1] space-y-4">
                            <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
                                <div>
                                    <label class="block text-xs font-medium text-[#6E6567] mb-1">
                                        {move || texts(ctx.lang.get()).bh_seller_price_label}
                                    </label>
                                    <input
                                        type="number"
                                        step="0.01"
                                        min="0.01"
                                        class="w-full px-3 py-2 text-sm font-mono tabular-nums bg-white border border-[#EAE3E1] rounded-xl focus:outline-none focus:border-[#6B242B]"
                                        prop:value=move || seller_price.get()
                                        on:input=move |ev| seller_price.set(event_target_value(&ev))
                                    />
                                </div>
                                <div>
                                    <label class="block text-xs font-medium text-[#6E6567] mb-1">
                                        {move || texts(ctx.lang.get()).bh_market_price_label}
                                    </label>
                                    <input
                                        type="number"
                                        step="0.01"
                                        min="0.01"
                                        class="w-full px-3 py-2 text-sm font-mono tabular-nums bg-white border border-[#EAE3E1] rounded-xl focus:outline-none focus:border-[#6B242B]"
                                        prop:value=move || market_price.get()
                                        on:input=move |ev| market_price.set(event_target_value(&ev))
                                    />
                                </div>
                                <div>
                                    <label class="block text-xs font-medium text-[#6E6567] mb-1">
                                        {move || texts(ctx.lang.get()).bh_currency_label}
                                    </label>
                                    <select
                                        class="w-full px-3 py-2 text-sm font-mono bg-white border border-[#EAE3E1] rounded-xl focus:outline-none focus:border-[#6B242B]"
                                        prop:value=move || currency.get()
                                        on:change=move |ev| currency.set(event_target_value(&ev))
                                    >
                                        {currencies
                                            .into_iter()
                                            .map(|c| view! { <option value=c>{c}</option> })
                                            .collect_view()}
                                    </select>
                                </div>
                            </div>

                            <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
                                <div>
                                    <label class="block text-xs font-medium text-[#6E6567] mb-1">
                                        {move || texts(ctx.lang.get()).bh_account_age_label}
                                    </label>
                                    <input
                                        type="number"
                                        min="0"
                                        class="w-full px-3 py-2 text-sm font-mono tabular-nums bg-white border border-[#EAE3E1] rounded-xl focus:outline-none focus:border-[#6B242B]"
                                        prop:value=move || account_age_days.get()
                                        on:input=move |ev| account_age_days.set(event_target_value(&ev))
                                    />
                                </div>
                                <div>
                                    <label class="block text-xs font-medium text-[#6E6567] mb-1">
                                        {move || texts(ctx.lang.get()).bh_reviews_label}
                                    </label>
                                    <input
                                        type="number"
                                        min="0"
                                        class="w-full px-3 py-2 text-sm font-mono tabular-nums bg-white border border-[#EAE3E1] rounded-xl focus:outline-none focus:border-[#6B242B]"
                                        prop:value=move || review_count.get()
                                        on:input=move |ev| review_count.set(event_target_value(&ev))
                                    />
                                </div>
                                <div>
                                    <label class="block text-xs font-medium text-[#6E6567] mb-1">
                                        {move || texts(ctx.lang.get()).bh_rating_label}
                                    </label>
                                    <input
                                        type="number"
                                        step="0.1"
                                        min="0"
                                        max="5"
                                        class="w-full px-3 py-2 text-sm font-mono tabular-nums bg-white border border-[#EAE3E1] rounded-xl focus:outline-none focus:border-[#6B242B]"
                                        prop:value=move || rating.get()
                                        on:input=move |ev| rating.set(event_target_value(&ev))
                                    />
                                </div>
                            </div>

                            <div>
                                <label class="block text-xs font-medium text-[#6E6567] mb-1">
                                    {move || texts(ctx.lang.get()).bh_contact_email_label}
                                </label>
                                <input
                                    type="text"
                                    class="w-full px-3 py-2 text-sm bg-white border border-[#EAE3E1] rounded-xl focus:outline-none focus:border-[#6B242B]"
                                    prop:value=move || contact_email.get()
                                    on:input=move |ev| contact_email.set(event_target_value(&ev))
                                />
                            </div>

                            <div class="grid grid-cols-1 sm:grid-cols-2 gap-3 text-xs text-[#1D191A]">
                                <label class="flex items-center gap-2 cursor-pointer">
                                    <input
                                        type="checkbox"
                                        prop:checked=move || requires_full_prepayment.get()
                                        on:change=move |ev| requires_full_prepayment.set(event_target_checked(&ev))
                                    />
                                    <span>{move || texts(ctx.lang.get()).bh_flag_prepayment}</span>
                                </label>
                                <label class="flex items-center gap-2 cursor-pointer">
                                    <input
                                        type="checkbox"
                                        prop:checked=move || refuses_pickup.get()
                                        on:change=move |ev| refuses_pickup.set(event_target_checked(&ev))
                                    />
                                    <span>{move || texts(ctx.lang.get()).bh_flag_no_pickup}</span>
                                </label>
                                <label class="flex items-center gap-2 cursor-pointer">
                                    <input
                                        type="checkbox"
                                        prop:checked=move || uses_personal_card_transfer.get()
                                        on:change=move |ev| uses_personal_card_transfer.set(event_target_checked(&ev))
                                    />
                                    <span>{move || texts(ctx.lang.get()).bh_flag_personal_card}</span>
                                </label>
                                <label class="flex items-center gap-2 cursor-pointer">
                                    <input
                                        type="checkbox"
                                        prop:checked=move || stock_photos_suspected.get()
                                        on:change=move |ev| stock_photos_suspected.set(event_target_checked(&ev))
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
            </section>

            <section class="grid grid-cols-1 sm:grid-cols-2 gap-4">
                <div class="bg-white border border-[#EAE3E1] rounded-2xl p-5">
                    <div class="text-2xl font-bold text-[#6B242B] font-mono tabular-nums">
                        {move || texts(ctx.lang.get()).bh_metric_checks_val}
                    </div>
                    <div class="mt-1 text-xs text-[#6E6567]">
                        {move || texts(ctx.lang.get()).bh_metric_checks_label}
                    </div>
                </div>
                <div class="bg-white border border-[#EAE3E1] rounded-2xl p-5">
                    <div class="text-2xl font-bold text-[#6B242B] font-mono tabular-nums">
                        {move || texts(ctx.lang.get()).bh_metric_accuracy_val}
                    </div>
                    <div class="mt-1 text-xs text-[#6E6567]">
                        {move || texts(ctx.lang.get()).bh_metric_accuracy_label}
                    </div>
                </div>
            </section>

            <section class="space-y-3">
                <h2 class="text-base font-bold text-[#1D191A]">
                    {move || texts(ctx.lang.get()).bh_adv_title}
                </h2>
                <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
                    <div class="bg-white border border-[#EAE3E1] rounded-2xl p-5">
                        <div class="text-sm font-semibold text-[#1D191A]">
                            {move || texts(ctx.lang.get()).bh_adv1_title}
                        </div>
                        <p class="mt-1.5 text-xs text-[#6E6567] leading-relaxed">
                            {move || texts(ctx.lang.get()).bh_adv1_desc}
                        </p>
                    </div>
                    <div class="bg-white border border-[#EAE3E1] rounded-2xl p-5">
                        <div class="text-sm font-semibold text-[#1D191A]">
                            {move || texts(ctx.lang.get()).bh_adv2_title}
                        </div>
                        <p class="mt-1.5 text-xs text-[#6E6567] leading-relaxed">
                            {move || texts(ctx.lang.get()).bh_adv2_desc}
                        </p>
                    </div>
                    <div class="bg-white border border-[#EAE3E1] rounded-2xl p-5">
                        <div class="text-sm font-semibold text-[#1D191A]">
                            {move || texts(ctx.lang.get()).bh_adv3_title}
                        </div>
                        <p class="mt-1.5 text-xs text-[#6E6567] leading-relaxed">
                            {move || texts(ctx.lang.get()).bh_adv3_desc}
                        </p>
                    </div>
                    <div class="bg-white border border-[#EAE3E1] rounded-2xl p-5">
                        <div class="text-sm font-semibold text-[#1D191A]">
                            {move || texts(ctx.lang.get()).bh_adv4_title}
                        </div>
                        <p class="mt-1.5 text-xs text-[#6E6567] leading-relaxed">
                            {move || texts(ctx.lang.get()).bh_adv4_desc}
                        </p>
                    </div>
                </div>
            </section>

            <section class="bg-white border border-[#EAE3E1] rounded-2xl p-6 space-y-4">
                <h2 class="text-base font-bold text-[#1D191A]">
                    {move || texts(ctx.lang.get()).bh_how_title}
                </h2>
                <div class="grid grid-cols-1 md:grid-cols-3 gap-4">
                    <div class="p-4 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7]">
                        <div class="font-mono text-xs font-bold text-[#6B242B]">"01"</div>
                        <div class="mt-1 text-sm font-semibold text-[#1D191A]">
                            {move || texts(ctx.lang.get()).bh_how1_title}
                        </div>
                        <p class="mt-1 text-xs text-[#6E6567]">
                            {move || texts(ctx.lang.get()).bh_how1_desc}
                        </p>
                    </div>
                    <div class="p-4 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7]">
                        <div class="font-mono text-xs font-bold text-[#6B242B]">"02"</div>
                        <div class="mt-1 text-sm font-semibold text-[#1D191A]">
                            {move || texts(ctx.lang.get()).bh_how2_title}
                        </div>
                        <p class="mt-1 text-xs text-[#6E6567]">
                            {move || texts(ctx.lang.get()).bh_how2_desc}
                        </p>
                    </div>
                    <div class="p-4 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7]">
                        <div class="font-mono text-xs font-bold text-[#6B242B]">"03"</div>
                        <div class="mt-1 text-sm font-semibold text-[#1D191A]">
                            {move || texts(ctx.lang.get()).bh_how3_title}
                        </div>
                        <p class="mt-1 text-xs text-[#6E6567]">
                            {move || texts(ctx.lang.get()).bh_how3_desc}
                        </p>
                    </div>
                </div>
            </section>

            <section class="bg-white border border-[#EAE3E1] rounded-2xl p-6">
                <h2 class="text-base font-bold text-[#1D191A]">
                    {move || texts(ctx.lang.get()).bh_safety_title}
                </h2>
                <p class="mt-1.5 text-sm text-[#6E6567] leading-relaxed">
                    {move || texts(ctx.lang.get()).bh_safety_body}
                </p>
            </section>
        </div>
    }
}
