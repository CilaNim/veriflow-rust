use leptos::*;

use crate::api;
use crate::app::AppContext;
use crate::components::ui::{RiskBar, StatusBadge};
use crate::i18n::{category_label, texts, Lang};
use crate::types::{AnalyzeTransactionRequest, TransactionRecord};

#[component]
pub fn SimulatorView() -> impl IntoView {
    let ctx = use_context::<AppContext>().expect("AppContext must be provided");

    let amount = create_rw_signal("129.90".to_string());
    let currency = create_rw_signal("USD".to_string());
    let category = create_rw_signal("retail".to_string());
    let merchant_name = create_rw_signal("Nordic Apparel Store".to_string());
    let email = create_rw_signal("claire.bennett@gmail.com".to_string());
    let card_bin = create_rw_signal("424242".to_string());
    let card_last4 = create_rw_signal("4242".to_string());
    let card_country = create_rw_signal("US".to_string());
    let ip_address = create_rw_signal("172.58.12.44".to_string());
    let ip_country = create_rw_signal("US".to_string());
    let device_id = create_rw_signal("dev_ios_991".to_string());
    let account_age_days = create_rw_signal("420".to_string());
    let transaction_hour = create_rw_signal("14".to_string());
    let simulated_velocity = create_rw_signal("0".to_string());
    let is_new_device = create_rw_signal(false);

    let submitting = create_rw_signal(false);
    let error_msg = create_rw_signal(Option::<String>::None);
    let result = create_rw_signal(Option::<TransactionRecord>::None);

    let apply_preset = move |preset: &str| {
        error_msg.set(None);
        match preset {
            "legit" => {
                amount.set("84.50".to_string());
                currency.set("USD".to_string());
                category.set("retail".to_string());
                merchant_name.set("Nordic Apparel Store".to_string());
                email.set("claire.bennett@gmail.com".to_string());
                card_bin.set("424242".to_string());
                card_last4.set("4242".to_string());
                card_country.set("US".to_string());
                ip_address.set("172.58.12.44".to_string());
                ip_country.set("US".to_string());
                device_id.set("dev_ios_991".to_string());
                account_age_days.set("420".to_string());
                transaction_hour.set("14".to_string());
                simulated_velocity.set("0".to_string());
                is_new_device.set(false);
            }
            "geo" => {
                amount.set("620.00".to_string());
                currency.set("USD".to_string());
                category.set("electronics".to_string());
                merchant_name.set("TechHub Outlet".to_string());
                email.set("m.kuznetsov@yandex.ru".to_string());
                card_bin.set("552100".to_string());
                card_last4.set("1882".to_string());
                card_country.set("KZ".to_string());
                ip_address.set("185.220.101.14".to_string());
                ip_country.set("DE".to_string());
                device_id.set("dev_lin_tor02".to_string());
                account_age_days.set("45".to_string());
                transaction_hour.set("16".to_string());
                simulated_velocity.set("1".to_string());
                is_new_device.set(true);
            }
            "velocity" => {
                amount.set("240.00".to_string());
                currency.set("USD".to_string());
                category.set("digital_goods".to_string());
                merchant_name.set("SteamKeys Market".to_string());
                email.set("cardtest88@mailinator.com".to_string());
                card_bin.set("411111".to_string());
                card_last4.set("9012".to_string());
                card_country.set("GB".to_string());
                ip_address.set("91.198.174.192".to_string());
                ip_country.set("NL".to_string());
                device_id.set("dev_vm_77".to_string());
                account_age_days.set("2".to_string());
                transaction_hour.set("11".to_string());
                simulated_velocity.set("5".to_string());
                is_new_device.set(true);
            }
            "crypto" => {
                amount.set("2450.00".to_string());
                currency.set("USD".to_string());
                category.set("crypto_exchange".to_string());
                merchant_name.set("BitGate Exchange".to_string());
                email.set("fastdrop@tempmail.com".to_string());
                card_bin.set("540123".to_string());
                card_last4.set("3301".to_string());
                card_country.set("US".to_string());
                ip_address.set("45.134.26.78".to_string());
                ip_country.set("RU".to_string());
                device_id.set("dev_anon_404".to_string());
                account_age_days.set("1".to_string());
                transaction_hour.set("3".to_string());
                simulated_velocity.set("2".to_string());
                is_new_device.set(true);
            }
            _ => {}
        }
        ctx.log_event("simulator", "select_preset", format!("Preset: {preset}"));
    };

    let on_use_my_ip = move |_| {
        let info = ctx.current_ip.get_untracked();
        ip_address.set(info.ip.clone());
        ip_country.set(info.country_code.clone());
        ctx.log_event("simulator", "use_my_ip", format!("{} ({})", info.ip, info.country_code));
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
                Lang::Ru => "Сумма транзакции должна быть больше 0.".to_string(),
                Lang::En => "Transaction amount must be greater than 0.".to_string(),
            }));
            return;
        }

        let parsed_age = account_age_days
            .get_untracked()
            .trim()
            .parse::<i32>()
            .unwrap_or(0);
        let parsed_hour = transaction_hour
            .get_untracked()
            .trim()
            .parse::<u8>()
            .ok()
            .map(|h| h.min(23));
        let parsed_velocity = simulated_velocity
            .get_untracked()
            .trim()
            .parse::<u32>()
            .ok();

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
            account_age_days: parsed_age,
            merchant_category: category.get_untracked(),
            merchant_name: merchant_name.get_untracked().trim().to_string(),
            transaction_hour: parsed_hour,
            simulated_velocity_10m: parsed_velocity,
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
                        "simulator",
                        "analyze_transaction",
                        format!("Scored {} -> {} ({:.1})", tx.id, tx.final_status, tx.risk_score),
                    );
                    result.set(Some(tx));
                    ctx.trigger_refresh();
                }
                Err(err) => {
                    error_msg.set(Some(err));
                }
            }
        });
    };

    let categories = [
        "retail",
        "saas",
        "travel",
        "food_delivery",
        "crypto_exchange",
        "digital_goods",
        "electronics",
        "gaming",
    ];
    let currencies = ["USD", "EUR", "GBP", "KZT", "RUB", "KGS"];

    view! {
        <div class="max-w-7xl mx-auto space-y-6">
            <div>
                <h1 class="text-xl font-semibold text-gray-900">
                    {move || texts(ctx.lang.get()).sim_title}
                </h1>
                <p class="mt-0.5 text-sm text-gray-500">
                    {move || texts(ctx.lang.get()).sim_subtitle}
                </p>
            </div>

            <div class="grid grid-cols-1 lg:grid-cols-12 gap-6 items-start">
                <div class="lg:col-span-7 bg-white border border-[#E5E7EB] rounded-lg p-5 space-y-5">
                    <div>
                        <div class="text-xs font-medium text-gray-500 uppercase tracking-wide mb-2">
                            {move || texts(ctx.lang.get()).sim_presets_label}
                        </div>
                        <div class="grid grid-cols-1 sm:grid-cols-2 gap-2">
                            <button
                                type="button"
                                class="text-left px-3 py-2 rounded-md border border-[#E5E7EB] bg-[#F9FAFB] hover:bg-gray-100 text-xs font-medium text-gray-800 transition-colors"
                                on:click=move |_| apply_preset("legit")
                            >
                                {move || texts(ctx.lang.get()).sim_preset_legit}
                            </button>
                            <button
                                type="button"
                                class="text-left px-3 py-2 rounded-md border border-[#E5E7EB] bg-[#F9FAFB] hover:bg-gray-100 text-xs font-medium text-gray-800 transition-colors"
                                on:click=move |_| apply_preset("geo")
                            >
                                {move || texts(ctx.lang.get()).sim_preset_geo}
                            </button>
                            <button
                                type="button"
                                class="text-left px-3 py-2 rounded-md border border-[#E5E7EB] bg-[#F9FAFB] hover:bg-gray-100 text-xs font-medium text-gray-800 transition-colors"
                                on:click=move |_| apply_preset("velocity")
                            >
                                {move || texts(ctx.lang.get()).sim_preset_velocity}
                            </button>
                            <button
                                type="button"
                                class="text-left px-3 py-2 rounded-md border border-[#E5E7EB] bg-[#F9FAFB] hover:bg-gray-100 text-xs font-medium text-gray-800 transition-colors"
                                on:click=move |_| apply_preset("crypto")
                            >
                                {move || texts(ctx.lang.get()).sim_preset_crypto}
                            </button>
                        </div>
                    </div>

                    <form class="space-y-4 border-t border-[#E5E7EB] pt-4" on:submit=on_submit>
                        <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
                            <div>
                                <label class="block text-xs font-medium text-gray-700 mb-1">
                                    {move || texts(ctx.lang.get()).sim_amount}
                                </label>
                                <input
                                    type="number"
                                    step="0.01"
                                    min="0.01"
                                    required
                                    class="w-full px-3 py-1.5 text-sm font-mono tabular-nums bg-white border border-[#E5E7EB] rounded-md focus:outline-none focus:border-gray-900"
                                    prop:value=move || amount.get()
                                    on:input=move |ev| amount.set(event_target_value(&ev))
                                />
                            </div>

                            <div>
                                <label class="block text-xs font-medium text-gray-700 mb-1">
                                    {move || texts(ctx.lang.get()).sim_currency}
                                </label>
                                <select
                                    class="w-full px-3 py-1.5 text-sm font-mono bg-white border border-[#E5E7EB] rounded-md focus:outline-none focus:border-gray-900"
                                    prop:value=move || currency.get()
                                    on:change=move |ev| currency.set(event_target_value(&ev))
                                >
                                    {currencies
                                        .into_iter()
                                        .map(|cur| view! { <option value=cur>{cur}</option> })
                                        .collect_view()}
                                </select>
                            </div>

                            <div>
                                <label class="block text-xs font-medium text-gray-700 mb-1">
                                    {move || texts(ctx.lang.get()).sim_category}
                                </label>
                                <select
                                    class="w-full px-3 py-1.5 text-sm bg-white border border-[#E5E7EB] rounded-md focus:outline-none focus:border-gray-900"
                                    prop:value=move || category.get()
                                    on:change=move |ev| category.set(event_target_value(&ev))
                                >
                                    {categories
                                        .into_iter()
                                        .map(|cat| {
                                            view! {
                                                <option value=cat>
                                                    {move || category_label(ctx.lang.get(), cat)}
                                                </option>
                                            }
                                        })
                                        .collect_view()}
                                </select>
                            </div>
                        </div>

                        <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                            <div>
                                <label class="block text-xs font-medium text-gray-700 mb-1">
                                    {move || texts(ctx.lang.get()).sim_email}
                                </label>
                                <input
                                    type="email"
                                    required
                                    class="w-full px-3 py-1.5 text-sm bg-white border border-[#E5E7EB] rounded-md focus:outline-none focus:border-gray-900"
                                    prop:value=move || email.get()
                                    on:input=move |ev| email.set(event_target_value(&ev))
                                />
                            </div>
                            <div>
                                <label class="block text-xs font-medium text-gray-700 mb-1">
                                    {move || texts(ctx.lang.get()).sim_device_id}
                                </label>
                                <input
                                    type="text"
                                    required
                                    class="w-full px-3 py-1.5 text-sm font-mono bg-white border border-[#E5E7EB] rounded-md focus:outline-none focus:border-gray-900"
                                    prop:value=move || device_id.get()
                                    on:input=move |ev| device_id.set(event_target_value(&ev))
                                />
                            </div>
                        </div>

                        <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
                            <div>
                                <label class="block text-xs font-medium text-gray-700 mb-1">
                                    {move || texts(ctx.lang.get()).sim_card_bin}
                                </label>
                                <input
                                    type="text"
                                    maxlength="6"
                                    required
                                    class="w-full px-3 py-1.5 text-sm font-mono tabular-nums bg-white border border-[#E5E7EB] rounded-md focus:outline-none focus:border-gray-900"
                                    prop:value=move || card_bin.get()
                                    on:input=move |ev| card_bin.set(event_target_value(&ev))
                                />
                            </div>
                            <div>
                                <label class="block text-xs font-medium text-gray-700 mb-1">
                                    {move || texts(ctx.lang.get()).sim_card_last4}
                                </label>
                                <input
                                    type="text"
                                    maxlength="4"
                                    required
                                    class="w-full px-3 py-1.5 text-sm font-mono tabular-nums bg-white border border-[#E5E7EB] rounded-md focus:outline-none focus:border-gray-900"
                                    prop:value=move || card_last4.get()
                                    on:input=move |ev| card_last4.set(event_target_value(&ev))
                                />
                            </div>
                            <div>
                                <label class="block text-xs font-medium text-gray-700 mb-1">
                                    {move || texts(ctx.lang.get()).sim_card_country}
                                </label>
                                <input
                                    type="text"
                                    maxlength="4"
                                    required
                                    class="w-full px-3 py-1.5 text-sm font-mono uppercase bg-white border border-[#E5E7EB] rounded-md focus:outline-none focus:border-gray-900"
                                    prop:value=move || card_country.get()
                                    on:input=move |ev| card_country.set(event_target_value(&ev))
                                />
                            </div>
                        </div>

                        <div class="grid grid-cols-1 sm:grid-cols-3 gap-3 items-end">
                            <div>
                                <label class="block text-xs font-medium text-gray-700 mb-1">
                                    {move || texts(ctx.lang.get()).sim_ip_address}
                                </label>
                                <input
                                    type="text"
                                    required
                                    class="w-full px-3 py-1.5 text-sm font-mono tabular-nums bg-white border border-[#E5E7EB] rounded-md focus:outline-none focus:border-gray-900"
                                    prop:value=move || ip_address.get()
                                    on:input=move |ev| ip_address.set(event_target_value(&ev))
                                />
                            </div>
                            <div>
                                <label class="block text-xs font-medium text-gray-700 mb-1">
                                    {move || texts(ctx.lang.get()).sim_ip_country}
                                </label>
                                <input
                                    type="text"
                                    maxlength="8"
                                    required
                                    class="w-full px-3 py-1.5 text-sm font-mono uppercase bg-white border border-[#E5E7EB] rounded-md focus:outline-none focus:border-gray-900"
                                    prop:value=move || ip_country.get()
                                    on:input=move |ev| ip_country.set(event_target_value(&ev))
                                />
                            </div>
                            <div>
                                <button
                                    type="button"
                                    class="w-full py-1.5 px-3 rounded-md border border-[#E5E7EB] bg-[#F9FAFB] hover:bg-gray-100 text-xs font-medium text-gray-800 transition-colors"
                                    on:click=on_use_my_ip
                                >
                                    {move || texts(ctx.lang.get()).sim_use_my_ip}
                                </button>
                            </div>
                        </div>

                        <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
                            <div>
                                <label class="block text-xs font-medium text-gray-700 mb-1">
                                    {move || texts(ctx.lang.get()).sim_account_age}
                                </label>
                                <input
                                    type="number"
                                    min="0"
                                    class="w-full px-3 py-1.5 text-sm font-mono tabular-nums bg-white border border-[#E5E7EB] rounded-md focus:outline-none focus:border-gray-900"
                                    prop:value=move || account_age_days.get()
                                    on:input=move |ev| account_age_days.set(event_target_value(&ev))
                                />
                            </div>
                            <div>
                                <label class="block text-xs font-medium text-gray-700 mb-1">
                                    {move || texts(ctx.lang.get()).sim_hour}
                                </label>
                                <input
                                    type="number"
                                    min="0"
                                    max="23"
                                    class="w-full px-3 py-1.5 text-sm font-mono tabular-nums bg-white border border-[#E5E7EB] rounded-md focus:outline-none focus:border-gray-900"
                                    prop:value=move || transaction_hour.get()
                                    on:input=move |ev| transaction_hour.set(event_target_value(&ev))
                                />
                            </div>
                            <div>
                                <label class="block text-xs font-medium text-gray-700 mb-1">
                                    {move || texts(ctx.lang.get()).drawer_velocity}
                                </label>
                                <input
                                    type="number"
                                    min="0"
                                    max="50"
                                    class="w-full px-3 py-1.5 text-sm font-mono tabular-nums bg-white border border-[#E5E7EB] rounded-md focus:outline-none focus:border-gray-900"
                                    prop:value=move || simulated_velocity.get()
                                    on:input=move |ev| simulated_velocity.set(event_target_value(&ev))
                                />
                            </div>
                        </div>

                        <label class="inline-flex items-center gap-2 text-xs font-medium text-gray-700 cursor-pointer">
                            <input
                                type="checkbox"
                                class="rounded border-gray-300 text-gray-900 focus:ring-0"
                                prop:checked=move || is_new_device.get()
                                on:change=move |ev| is_new_device.set(event_target_checked(&ev))
                            />
                            <span>{move || texts(ctx.lang.get()).sim_new_device}</span>
                        </label>

                        {move || {
                            error_msg.get().map(|err| view! {
                                <div class="px-3 py-2 rounded-md bg-[#FEF2F2] border border-[#FECACA] text-xs text-[#B91C1C]">
                                    {err}
                                </div>
                            })
                        }}

                        <button
                            type="submit"
                            disabled=move || submitting.get()
                            class="w-full py-2 px-4 rounded-md bg-gray-900 hover:bg-gray-800 text-sm font-medium text-white disabled:opacity-60 transition-colors"
                        >
                            {move || {
                                let t = texts(ctx.lang.get());
                                if submitting.get() { t.sim_submitting } else { t.sim_submit }
                            }}
                        </button>
                    </form>
                </div>

                <div class="lg:col-span-5 bg-white border border-[#E5E7EB] rounded-lg p-5 space-y-4">
                    <h2 class="text-sm font-semibold text-gray-900">
                        {move || texts(ctx.lang.get()).sim_result_title}
                    </h2>

                    {move || {
                        let lang = ctx.lang.get();
                        let t = texts(lang);
                        let Some(tx) = result.get() else {
                            return view! {
                                <div class="py-12 px-4 text-center border border-dashed border-[#E5E7EB] rounded-md bg-[#F9FAFB] text-xs text-gray-500">
                                    {t.sim_result_empty}
                                </div>
                            }.into_view();
                        };

                        let mut sorted_reasons = tx.reasons.clone();
                        sorted_reasons.sort_by(|a, b| {
                            b.impact
                                .partial_cmp(&a.impact)
                                .unwrap_or(std::cmp::Ordering::Equal)
                        });

                        view! {
                            <div class="space-y-4">
                                <div class="p-4 rounded-md border border-[#E5E7EB] bg-[#F9FAFB] flex items-center justify-between gap-3">
                                    <div>
                                        <div class="font-mono tabular-nums text-xs text-gray-500">
                                            {tx.id.clone()}
                                        </div>
                                        <div class="mt-1 flex items-center gap-2">
                                            <StatusBadge status=tx.final_status.clone() />
                                            <span class="font-mono tabular-nums text-xs text-gray-600">
                                                {format!("{:.2} {}", tx.amount, tx.currency)}
                                            </span>
                                        </div>
                                    </div>
                                    <RiskBar score=tx.risk_score />
                                </div>

                                <div class="grid grid-cols-2 gap-3">
                                    <div class="p-3 rounded-md border border-[#E5E7EB]">
                                        <div class="text-[11px] text-gray-500">{t.drawer_ml_score}</div>
                                        <div class="mt-1 font-mono tabular-nums text-base font-semibold text-gray-900">
                                            {format!("{:.1}", tx.ml_score)}
                                        </div>
                                    </div>
                                    <div class="p-3 rounded-md border border-[#E5E7EB]">
                                        <div class="text-[11px] text-gray-500">{t.drawer_rule_score}</div>
                                        <div class="mt-1 font-mono tabular-nums text-base font-semibold text-gray-900">
                                            {format!("{:.1}", tx.rule_score)}
                                        </div>
                                    </div>
                                    <div class="p-3 rounded-md border border-[#E5E7EB]">
                                        <div class="text-[11px] text-gray-500">{t.drawer_final_score}</div>
                                        <div class="mt-1 font-mono tabular-nums text-base font-semibold text-gray-900">
                                            {format!("{:.1}", tx.risk_score)}
                                        </div>
                                    </div>
                                    <div class="p-3 rounded-md border border-[#E5E7EB]">
                                        <div class="text-[11px] text-gray-500">{t.drawer_latency}</div>
                                        <div class="mt-1 font-mono tabular-nums text-base font-semibold text-gray-900">
                                            {format!("{:.2} ms", tx.latency_ms)}
                                        </div>
                                    </div>
                                </div>

                                <div>
                                    <div class="text-xs font-semibold text-gray-900 uppercase tracking-wide mb-2">
                                        {t.drawer_reasons_title}
                                    </div>
                                    {if sorted_reasons.is_empty() {
                                        view! {
                                            <div class="p-3 rounded-md border border-[#E5E7EB] bg-[#F9FAFB] text-xs text-gray-500">
                                                {t.drawer_no_reasons}
                                            </div>
                                        }.into_view()
                                    } else {
                                        view! {
                                            <div class="space-y-2">
                                                {sorted_reasons
                                                    .into_iter()
                                                    .map(|r| {
                                                        let title = if lang == Lang::Ru { r.title_ru } else { r.title_en };
                                                        let desc = if lang == Lang::Ru { r.description_ru } else { r.description_en };
                                                        let badge_cls = if r.source.to_uppercase() == "ML" {
                                                            "px-1.5 py-0.5 rounded bg-gray-900 text-white font-mono text-[10px] font-semibold"
                                                        } else {
                                                            "px-1.5 py-0.5 rounded bg-[#F9FAFB] text-gray-700 border border-[#E5E7EB] font-mono text-[10px] font-semibold"
                                                        };
                                                        view! {
                                                            <div class="p-3 rounded-md border border-[#E5E7EB] bg-white">
                                                                <div class="flex items-center justify-between gap-2">
                                                                    <div class="flex items-center gap-2 min-w-0">
                                                                        <span class=badge_cls>{r.source}</span>
                                                                        <span class="text-xs font-semibold text-gray-900 truncate">
                                                                            {title}
                                                                        </span>
                                                                    </div>
                                                                    <span class="font-mono tabular-nums text-xs font-semibold text-gray-900 shrink-0">
                                                                        {format!("+{:.1}", r.impact)}
                                                                    </span>
                                                                </div>
                                                                <p class="mt-1 text-xs text-gray-600 leading-relaxed">
                                                                    {desc}
                                                                </p>
                                                            </div>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </div>
                                        }.into_view()
                                    }}
                                </div>
                            </div>
                        }.into_view()
                    }}
                </div>
            </div>
        </div>
    }
}
