use leptos::*;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Blob, BlobPropertyBag, HtmlAnchorElement, Url};

use crate::app::AppContext;
use crate::i18n::verdict_label;

#[wasm_bindgen(inline_js = "export function vf_single_str_array(s) { return [s]; }")]
extern "C" {
    fn vf_single_str_array(s: &str) -> JsValue;
}

#[component]
pub fn StatusBadge(#[prop(into)] status: MaybeSignal<String>) -> impl IntoView {
    let ctx = use_context::<AppContext>().expect("AppContext must be provided");

    view! {
        {move || {
            let raw = status.get();
            let upper = raw.to_uppercase();
            let classes = match upper.as_str() {
                "APPROVE" => "inline-flex items-center px-2 py-0.5 rounded text-xs font-medium bg-[#F0FDF4] text-[#15803D] border border-[#BBF7D0]",
                "REVIEW" => "inline-flex items-center px-2 py-0.5 rounded text-xs font-medium bg-[#FFFBEB] text-[#B45309] border border-[#FDE68A]",
                "BLOCK" => "inline-flex items-center px-2 py-0.5 rounded text-xs font-medium bg-[#FEF2F2] text-[#B91C1C] border border-[#FECACA]",
                _ => "inline-flex items-center px-2 py-0.5 rounded text-xs font-medium bg-gray-100 text-gray-700 border border-gray-200",
            };
            let label = verdict_label(ctx.lang.get(), &upper);
            view! {
                <span class=classes>{label}</span>
            }
        }}
    }
}

#[component]
pub fn RiskBar(#[prop(into)] score: MaybeSignal<f64>) -> impl IntoView {
    view! {
        {move || {
            let s = score.get().clamp(0.0, 100.0);
            let bar_color = if s >= 70.0 {
                "bg-[#B91C1C]"
            } else if s >= 35.0 {
                "bg-[#B45309]"
            } else {
                "bg-[#15803D]"
            };
            let width_style = format!("width: {:.1}%;", s);
            view! {
                <div class="flex items-center gap-2">
                    <div class="w-16 h-1.5 bg-gray-200 rounded-full overflow-hidden shrink-0">
                        <div class=format!("h-full rounded-full {bar_color}") style=width_style></div>
                    </div>
                    <span class="font-mono tabular-nums text-xs font-medium text-gray-800 w-9 text-right">
                        {format!("{:.1}", s)}
                    </span>
                </div>
            }
        }}
    }
}

#[component]
pub fn KpiCard(
    #[prop(into)] label: MaybeSignal<String>,
    #[prop(into)] value: MaybeSignal<String>,
    #[prop(optional, into)] subtext: Option<MaybeSignal<String>>,
) -> impl IntoView {
    view! {
        <div class="bg-white border border-[#E5E7EB] rounded-lg p-4">
            <div class="text-xs font-medium text-gray-500 uppercase tracking-wide">
                {move || label.get()}
            </div>
            <div class="mt-1.5 text-2xl font-semibold text-gray-900 font-mono tabular-nums">
                {move || value.get()}
            </div>
            {move || {
                subtext.as_ref().map(|sub| {
                    let text = sub.get();
                    view! {
                        <div class="mt-1 text-xs text-gray-500 font-mono tabular-nums">{text}</div>
                    }
                })
            }}
        </div>
    }
}

pub fn download_csv_file(filename: &str, csv: &str) -> Result<(), String> {
    let window = web_sys::window().ok_or_else(|| "Missing browser window".to_string())?;
    let document = window
        .document()
        .ok_or_else(|| "Missing browser document".to_string())?;

    let bag = BlobPropertyBag::new();
    bag.set_type("text/csv;charset=utf-8;");

    let parts = vf_single_str_array(csv);
    let blob = Blob::new_with_str_sequence_and_options(&parts, &bag)
        .map_err(|_| "Failed to create CSV Blob".to_string())?;
    let url = Url::create_object_url_with_blob(&blob)
        .map_err(|_| "Failed to create object URL".to_string())?;

    let elem = document
        .create_element("a")
        .map_err(|_| "Failed to create anchor element".to_string())?;
    let anchor: HtmlAnchorElement = elem
        .dyn_into::<HtmlAnchorElement>()
        .map_err(|_| "Failed to cast anchor element".to_string())?;

    anchor.set_href(&url);
    anchor.set_download(filename);
    let _ = anchor.set_attribute("style", "display: none;");

    if let Some(body) = document.body() {
        let _ = body.append_child(&anchor);
        anchor.click();
        let _ = body.remove_child(&anchor);
    } else {
        anchor.click();
    }

    let _ = Url::revoke_object_url(&url);
    Ok(())
}
