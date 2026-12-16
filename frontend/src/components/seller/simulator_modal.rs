use leptos::*;

use crate::api;
use crate::app::AppContext;
use crate::i18n::{category_label, texts, Lang};
use crate::types::AnalyzeTransactionRequest;

#[component]
pub fn SellerSimulatorModal() -> impl IntoView {
    let ctx = use_context::<AppContext>().expect("AppContext must be provided");

    let order_number = create_rw_signal("#10490".to_string());
    let amount = create_rw_signal("12900".to_string());
    let currency = create_rw_signal("KGS".to_string());
    let category = create_rw_signal("electronics".to_string());
    let email = create_rw_signal("akyl@mail.com".to_string());
    let delivery_city = create_rw_signal("г. Бишкек".to_string());
    let items_count = create_rw_signal("3".to_string());
    let card_bin = create_rw_signal("424242".to_string());
    let card_last4 = create_rw_signal("4242".to_string());
    let card_country = create_rw_signal("KG".to_string());
    let ip_address = create_rw_signal("185.220.101.14".to_string());
    let ip_country = create_rw_signal("KZ".to_string());
    let device_id = create_rw_signal("dev_mob_882".to_string());
    let account_age_days = create_rw_signal("5".to_string());
    let transaction_hour = create_rw_signal("3".to_string());
    let simulated_velocity = create_rw_signal("3".to_string());
    let is_new_device = create_rw_signal(true);

    let submitting = create_rw_signal(false);
    let error_msg = create_rw_signal(Option::<String>::None);

    let apply_preset = move |preset: &str| {
        error_msg.set(None);
        match preset {
            "legit" => {
                order_number.set("#10491".to_string());
                amount.set("3200".to_string());
                currency.set("KGS".to_string());
                category.set("retail".to_string());
                email.set("meerim.s@gmail.com".to_string());
                delivery_city.set("г. Бишкек".to_string());
                items_count.set("1".to_string());
                card_country.set("KG".to_string());
                ip_address.set("194.152.38.14".to_string());
                ip_country.set("KG".to_string());
                account_age_days.set("320".to_string());
                transaction_hour.set("14".to_string());
                simulated_velocity.set("0".to_string());
                is_new_device.set(false);
            }
            "geo" => {
                order_number.set("#10492".to_string());
                amount.set("12900".to_string());
                currency.set("KGS".to_string());
                category.set("electronics".to_string());
                email.set("akyl@mail.com".to_string());
                delivery_city.set("г. Бишкек".to_string());
                items_count.set("3".to_string());
                card_country.set("KG".to_string());
                ip_address.set("185.220.101.14".to_string());
                ip_country.set("KZ".to_string());
                account_age_days.set("5".to_string());
                transaction_hour.set("3".to_string());
                simulated_velocity.set("3".to_string());
                is_new_device.set(true);
            }
            "velocity" => {
                order_number.set("#10493".to_string());
                amount.set("240.00".to_string());
                currency.set("USD".to_string());
                category.set("digital_goods".to_string());
                email.set("cardtest88@mailinator.com".to_string());
                delivery_city.set("г. Ош".to_string());
                items_count.set("2".to_string());
                card_country.set("GB".to_string());
                ip_address.set("91.198.174.192".to_string());
                ip_country.set("NL".to_string());
                account_age_days.set("2".to_string());
                transaction_hour.set("11".to_string());
                simulated_velocity.set("5".to_string());
                is_new_device.set(true);
            }
            "crypto" => {
                order_number.set("#10494".to_string());
                amount.set("2450.00".to_string());
                currency.set("USD".to_string());
                category.set("crypto_exchange".to_string());
                email.set("fastdrop@tempmail.com".to_string());
                delivery_city.set("г. Бишкек".to_string());
                items_count.set("1".to_string());
                card_country.set("US".to_string());
                ip_address.set("45.134.26.78".to_string());
                ip_country.set("RU".to_string());
                account_age_days.set("1".to_string());
                transaction_hour.set("3".to_string());
                simulated_velocity.set("2".to_string());
                is_new_device.set(true);
            }
            _ => {}
        }
    };

    let on_submit = move |ev: ev::SubmitEvent| {
        ev.prevent_default();
        if submitting.get_untracked() {
            return;
        }
        let Some(auth) = ctx.session.get_untracked() else {
            return;
        };

        let parsed_amount = amount.get_untracked().trim().parse::<f64>().unwrap_or(0.0);
        if parsed_amount <= 0.0 {
            let lang = ctx.lang.get_untracked();
            error_msg.set(Some(match lang {
                Lang::Ru => "Сумма заказа должна быть больше 0.".to_string(),
                Lang::En => "Order amount must be greater than 0.".to_string(),
            }));
            return;
        }

        let failed = simulated_velocity.get_untracked().trim().parse::<u32>().unwrap_or(0);
        let req = AnalyzeTransactionRequest {
            amount: parsed_amount,
            currency: currency.get_untracked().trim().to_uppercase(),
            card_bin: card_bin.get_untracked().trim().to_string(),
            card_last4: card_last4.get_untracked().trim().to_string(),
            card_country: card_country.get_untracked().trim().to_uppercase(),
            ip_address: ip_address.get_untracked().trim().to_string(),
            ip_country: ip_country.get_untracked().trim().to_uppercase(),
            device_id: device_id.get_untracked().trim().to_string(),
            is_new_device: is_new_device.get_untracked(),
            user_email: email.get_untracked().trim().to_string(),
            account_age_days: account_age_days.get_untracked().trim().parse::<i32>().unwrap_or(0),
            merchant_category: category.get_untracked(),
            merchant_name: "Мой магазин".to_string(),
            transaction_hour: transaction_hour
                .get_untracked()
                .trim()
                .parse::<u8>()
                .ok()
                .map(|h| h.min(23)),
            simulated_velocity_10m: Some(failed),
            order_number: order_number.get_untracked().trim().to_string(),
            items_count: items_count.get_untracked().trim().parse::<u32>().unwrap_or(1).max(1),
            delivery_city: delivery_city.get_untracked().trim().to_string(),
            payment_method: "Банковская карта".to_string(),
            failed_attempts: failed,
        };

        submitting.set(true);
        error_msg.set(None);

        let token = auth.id_token;
        spawn_local(async move {
            let res = api::analyze_transaction(&token, &req).await;
            submitting.set(false);
            match res {
                Ok(tx) => {
                    ctx.log_event(
                        "seller_simulator",
                        "analyze_transaction",
                        format!("Scored {} -> {} ({:.1})", tx.id, tx.final_status, tx.risk_score),
                    );
                    ctx.show_seller_sim.set(false);
                    ctx.trigger_refresh();
                    ctx.open_manual_review(tx);
                }
                Err(err) => error_msg.set(Some(err)),
            }
        });
    };

    let categories = ["electronics", "retail", "digital_goods", "crypto_exchange", "saas", "travel"];
    let currencies = ["KGS", "USD", "EUR", "KZT", "RUB"];

    view! {
        <div
            class="fixed inset-0 z-50 bg-[#1D191A]/40 flex items-end sm:items-center justify-center sm:p-4"
            on:click=move |_| ctx.show_seller_sim.set(false)
        >
            <div
                class="w-full sm:max-w-2xl max-h-[90dvh] overflow-y-auto bg-white border border-[#EAE3E1] rounded-t-2xl sm:rounded-2xl p-5 pb-[calc(1.25rem+env(safe-area-inset-bottom))] sm:p-6 space-y-4"
                on:click=move |ev| ev.stop_propagation()
            >
                <div class="flex items-center justify-between gap-3">
                    <div>
                        <h2 class="text-base font-bold text-[#1D191A]">
                            {move || texts(ctx.lang.get()).sim_title}
                        </h2>
                        <p class="text-xs text-[#6E6567]">
                            {move || texts(ctx.lang.get()).sim_subtitle}
                        </p>
                    </div>
                    <button
                        type="button"
                        class="min-h-[44px] min-w-[44px] px-3 py-1.5 rounded-xl border border-[#EAE3E1] text-xs font-medium touch-manipulation shrink-0"
                        on:click=move |_| ctx.show_seller_sim.set(false)
                    >
                        {move || texts(ctx.lang.get()).close}
                    </button>
                </div>

                <div class="flex flex-wrap gap-1.5">
                    <button
                        type="button"
                        class="min-h-[44px] sm:min-h-[36px] px-3 py-1.5 rounded-lg border border-[#EAE3E1] bg-[#FAF8F7] hover:bg-[#F7EFF0] text-xs touch-manipulation"
                        on:click=move |_| apply_preset("legit")
                    >
                        {move || texts(ctx.lang.get()).sim_preset_legit}
                    </button>
                    <button
                        type="button"
                        class="min-h-[44px] sm:min-h-[36px] px-3 py-1.5 rounded-lg border border-[#EAE3E1] bg-[#FAF8F7] hover:bg-[#F7EFF0] text-xs touch-manipulation"
                        on:click=move |_| apply_preset("geo")
                    >
                        {move || texts(ctx.lang.get()).sim_preset_geo}
                    </button>
                    <button
                        type="button"
                        class="min-h-[44px] sm:min-h-[36px] px-3 py-1.5 rounded-lg border border-[#EAE3E1] bg-[#FAF8F7] hover:bg-[#F7EFF0] text-xs touch-manipulation"
                        on:click=move |_| apply_preset("velocity")
                    >
                        {move || texts(ctx.lang.get()).sim_preset_velocity}
                    </button>
                    <button
                        type="button"
                        class="min-h-[44px] sm:min-h-[36px] px-3 py-1.5 rounded-lg border border-[#EAE3E1] bg-[#FAF8F7] hover:bg-[#F7EFF0] text-xs touch-manipulation"
                        on:click=move |_| apply_preset("crypto")
                    >
                        {move || texts(ctx.lang.get()).sim_preset_crypto}
                    </button>
                </div>

                <form class="space-y-3" on:submit=on_submit>
                    <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
                        <div>
                            <label class="block text-xs font-medium text-[#1D191A] mb-1">
                                {move || texts(ctx.lang.get()).sim_amount}
                            </label>
                            <input
                                type="number"
                                inputmode="decimal"
                                step="0.01"
                                min="0.01"
                                class="w-full h-11 px-3 py-1.5 text-base md:text-sm font-mono bg-white border border-[#EAE3E1] rounded-xl"
                                prop:value=move || amount.get()
                                on:input=move |ev| amount.set(event_target_value(&ev))
                            />
                        </div>
                        <div>
                            <label class="block text-xs font-medium text-[#1D191A] mb-1">
                                {move || texts(ctx.lang.get()).sim_currency}
                            </label>
                            <select
                                class="w-full h-11 px-3 py-1.5 text-base md:text-sm font-mono bg-white border border-[#EAE3E1] rounded-xl"
                                prop:value=move || currency.get()
                                on:change=move |ev| currency.set(event_target_value(&ev))
                            >
                                {currencies.into_iter().map(|c| view! { <option value=c>{c}</option> }).collect_view()}
                            </select>
                        </div>
                        <div>
                            <label class="block text-xs font-medium text-[#1D191A] mb-1">
                                {move || texts(ctx.lang.get()).sim_category}
                            </label>
                            <select
                                class="w-full h-11 px-3 py-1.5 text-base md:text-sm bg-white border border-[#EAE3E1] rounded-xl"
                                prop:value=move || category.get()
                                on:change=move |ev| category.set(event_target_value(&ev))
                            >
                                {categories
                                    .into_iter()
                                    .map(|c| view! { <option value=c>{move || category_label(ctx.lang.get(), c)}</option> })
                                    .collect_view()}
                            </select>
                        </div>
                    </div>

                    <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
                        <div>
                            <label class="block text-xs font-medium text-[#1D191A] mb-1">
                                {move || texts(ctx.lang.get()).sim_email}
                            </label>
                            <input
                                type="email"
                                inputmode="email"
                                autocomplete="email"
                                autocapitalize="none"
                                autocorrect="off"
                                class="w-full h-11 px-3 py-1.5 text-base md:text-sm bg-white border border-[#EAE3E1] rounded-xl"
                                prop:value=move || email.get()
                                on:input=move |ev| email.set(event_target_value(&ev))
                            />
                        </div>
                        <div>
                            <label class="block text-xs font-medium text-[#1D191A] mb-1">
                                {move || texts(ctx.lang.get()).sim_ip_address}
                            </label>
                            <input
                                type="text"
                                autocapitalize="none"
                                autocorrect="off"
                                class="w-full h-11 px-3 py-1.5 text-base md:text-sm font-mono bg-white border border-[#EAE3E1] rounded-xl"
                                prop:value=move || ip_address.get()
                                on:input=move |ev| ip_address.set(event_target_value(&ev))
                            />
                        </div>
                        <div class="flex items-end">
                            <button
                                type="button"
                                class="w-full min-h-[44px] h-11 px-3 rounded-xl border border-[#EAE3E1] bg-[#FAF8F7] text-xs font-medium touch-manipulation"
                                on:click=move |_| {
                                    let info = ctx.current_ip.get_untracked();
                                    ip_address.set(info.ip);
                                    ip_country.set(info.country_code);
                                }
                            >
                                {move || texts(ctx.lang.get()).sim_use_my_ip}
                            </button>
                        </div>
                    </div>

                    <div class="grid grid-cols-2 sm:grid-cols-4 gap-3">
                        <div>
                            <label class="block text-xs font-medium text-[#1D191A] mb-1">
                                {move || texts(ctx.lang.get()).sim_card_country}
                            </label>
                            <input
                                type="text"
                                maxlength="4"
                                class="w-full h-11 px-3 py-1.5 text-base md:text-sm font-mono uppercase bg-white border border-[#EAE3E1] rounded-xl"
                                prop:value=move || card_country.get()
                                on:input=move |ev| card_country.set(event_target_value(&ev))
                            />
                        </div>
                        <div>
                            <label class="block text-xs font-medium text-[#1D191A] mb-1">
                                {move || texts(ctx.lang.get()).sim_ip_country}
                            </label>
                            <input
                                type="text"
                                maxlength="4"
                                class="w-full h-11 px-3 py-1.5 text-base md:text-sm font-mono uppercase bg-white border border-[#EAE3E1] rounded-xl"
                                prop:value=move || ip_country.get()
                                on:input=move |ev| ip_country.set(event_target_value(&ev))
                            />
                        </div>
                        <div>
                            <label class="block text-xs font-medium text-[#1D191A] mb-1">
                                {move || texts(ctx.lang.get()).drawer_velocity}
                            </label>
                            <input
                                type="number"
                                inputmode="decimal"
                                class="w-full h-11 px-3 py-1.5 text-base md:text-sm font-mono bg-white border border-[#EAE3E1] rounded-xl"
                                prop:value=move || simulated_velocity.get()
                                on:input=move |ev| simulated_velocity.set(event_target_value(&ev))
                            />
                        </div>
                        <div>
                            <label class="block text-xs font-medium text-[#1D191A] mb-1">
                                {move || texts(ctx.lang.get()).sim_hour}
                            </label>
                            <input
                                type="number"
                                inputmode="decimal"
                                min="0"
                                max="23"
                                class="w-full h-11 px-3 py-1.5 text-base md:text-sm font-mono bg-white border border-[#EAE3E1] rounded-xl"
                                prop:value=move || transaction_hour.get()
                                on:input=move |ev| transaction_hour.set(event_target_value(&ev))
                            />
                        </div>
                    </div>

                    <label class="inline-flex items-center gap-2.5 min-h-[44px] text-xs text-[#1D191A] cursor-pointer touch-manipulation">
                        <input
                            type="checkbox"
                            class="w-5 h-5"
                            prop:checked=move || is_new_device.get()
                            on:change=move |ev| is_new_device.set(event_target_checked(&ev))
                        />
                        <span>{move || texts(ctx.lang.get()).sim_new_device}</span>
                    </label>

                    {move || {
                        error_msg.get().map(|err| view! {
                            <div class="px-3 py-2 rounded-xl bg-[#FBECEB] border border-[#F2C4C2] text-xs text-[#B92D2D]">
                                {err}
                            </div>
                        })
                    }}

                    <button
                        type="submit"
                        disabled=move || submitting.get()
                        class="w-full min-h-[44px] py-3 px-4 rounded-xl bg-[#6B242B] hover:bg-[#561C22] text-sm font-semibold text-white disabled:opacity-60 touch-manipulation"
                    >
                        {move || {
                            let t = texts(ctx.lang.get());
                            if submitting.get() { t.sim_submitting } else { t.sim_submit }
                        }}
                    </button>
                </form>
            </div>
        </div>
    }
}
