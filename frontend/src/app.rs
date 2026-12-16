use gloo_storage::{LocalStorage, SessionStorage, Storage};
use leptos::*;
use uuid::Uuid;

use crate::api;
use crate::components::{
    ActivityView, AuthView, BuyerBlogView, BuyerHistoryView, BuyerHomeView, BuyerNavbar,
    BuyerResultView, ConsentModal, IpVerifyView, RoleGatewayView, SecurityView,
    SellerIntegrationsView, SellerLayout, SellerManualReviewView, SellerOverviewView,
    SellerRulesView, SellerTransactionsView, TransactionDrawer,
};
use crate::i18n::Lang;
use crate::types::{
    AuthResponse, BuyerCheckRecord, CreateActivityRequest, NetworkIpResponse, TransactionRecord,
    UpdateRoleRequest,
};

const STORAGE_LANG_KEY: &str = "veriflow_lang";
const STORAGE_SESSION_KEY: &str = "veriflow_session";
const STORAGE_VISIT_ROLE_KEY: &str = "veriflow_visit_role";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UserRole {
    Buyer,
    Seller,
}

impl UserRole {
    pub fn as_str(self) -> &'static str {
        match self {
            UserRole::Buyer => "buyer",
            UserRole::Seller => "seller",
        }
    }

    pub fn from_str(raw: &str) -> Self {
        match raw.trim().to_lowercase().as_str() {
            "seller" => UserRole::Seller,
            _ => UserRole::Buyer,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AppPage {
    BuyerHome,
    BuyerResult,
    BuyerHistory,
    BuyerBlog,
    SellerOverview,
    SellerTransactions,
    SellerManualReview,
    SellerRules,
    SellerAnalytics,
    SellerIntegrations,
    SellerSettings,
    Activity,
    Security,
}

impl AppPage {
    pub fn as_module_key(self) -> &'static str {
        match self {
            AppPage::BuyerHome => "buyer_home",
            AppPage::BuyerResult => "buyer_result",
            AppPage::BuyerHistory => "buyer_history",
            AppPage::BuyerBlog => "buyer_blog",
            AppPage::SellerOverview => "seller_overview",
            AppPage::SellerTransactions => "seller_transactions",
            AppPage::SellerManualReview => "seller_manual_review",
            AppPage::SellerRules => "seller_rules",
            AppPage::SellerAnalytics => "seller_analytics",
            AppPage::SellerIntegrations => "seller_integrations",
            AppPage::SellerSettings => "seller_settings",
            AppPage::Activity => "activity",
            AppPage::Security => "security",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SessionConsent {
    Unset,
    Enabled,
    Disabled,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PendingIpChallenge {
    pub challenge_id: String,
    pub masked_email: String,
    pub detected_ip: String,
    pub detected_country: String,
    pub demo_hint_code: Option<String>,
    pub email: String,
}

#[derive(Clone, Copy)]
pub struct AppContext {
    pub lang: RwSignal<Lang>,
    pub role_selected: RwSignal<Option<UserRole>>,
    pub session: RwSignal<Option<AuthResponse>>,
    pub pending_ip_challenge: RwSignal<Option<PendingIpChallenge>>,
    pub active_page: RwSignal<AppPage>,
    pub consent: RwSignal<SessionConsent>,
    pub session_id: RwSignal<String>,
    pub current_ip: RwSignal<NetworkIpResponse>,
    pub selected_buyer_check: RwSignal<Option<BuyerCheckRecord>>,
    pub selected_tx: RwSignal<Option<TransactionRecord>>,
    pub selected_manual_tx: RwSignal<Option<TransactionRecord>>,
    pub show_seller_sim: RwSignal<bool>,
    pub shared_target_url: RwSignal<Option<String>>,
    pub refresh_tick: RwSignal<u64>,
}

impl AppContext {
    pub fn set_lang(&self, lang: Lang) {
        self.lang.set(lang);
        let code = match lang {
            Lang::Ru => "ru",
            Lang::En => "en",
        };
        let _ = LocalStorage::set(STORAGE_LANG_KEY, code);
    }

    pub fn select_role(&self, role: UserRole) {
        self.role_selected.set(Some(role));
        let role_str = role.as_str();
        let _ = SessionStorage::set(STORAGE_VISIT_ROLE_KEY, role_str);
        self.active_page.set(match role {
            UserRole::Buyer => AppPage::BuyerHome,
            UserRole::Seller => AppPage::SellerOverview,
        });
        self.selected_tx.set(None);
        self.selected_manual_tx.set(None);
        self.show_seller_sim.set(false);

        if let Some(mut auth) = self.session.get_untracked() {
            auth.user.preferred_role = role_str.to_string();
            let _ = LocalStorage::set(STORAGE_SESSION_KEY, &auth);
            self.session.set(Some(auth.clone()));
            let token = auth.id_token;
            let req = UpdateRoleRequest {
                preferred_role: role_str.to_string(),
            };
            spawn_local(async move {
                let _ = api::update_role(&token, &req).await;
            });
            self.log_event(
                role_str,
                "switch_role",
                format!("Switched active role to {role_str}"),
            );
        }
    }

    pub fn clear_role(&self) {
        SessionStorage::delete(STORAGE_VISIT_ROLE_KEY);
        self.role_selected.set(None);
        self.selected_tx.set(None);
        self.selected_manual_tx.set(None);
        self.show_seller_sim.set(false);
    }

    pub fn open_manual_review(&self, tx: TransactionRecord) {
        self.selected_tx.set(None);
        self.selected_manual_tx.set(Some(tx));
        self.navigate(AppPage::SellerManualReview);
    }

    pub fn set_session(&self, auth: Option<AuthResponse>) {
        match &auth {
            Some(resp) => {
                let _ = LocalStorage::set(STORAGE_SESSION_KEY, resp);
                self.pending_ip_challenge.set(None);
            }
            None => {
                LocalStorage::delete(STORAGE_SESSION_KEY);
                self.selected_tx.set(None);
                self.selected_manual_tx.set(None);
                self.selected_buyer_check.set(None);
                self.show_seller_sim.set(false);
            }
        }
        self.session.set(auth);
    }

    pub fn set_pending_challenge(&self, challenge: Option<PendingIpChallenge>) {
        self.pending_ip_challenge.set(challenge);
    }

    pub fn set_consent(&self, consent: SessionConsent) {
        self.consent.set(consent);
        if consent == SessionConsent::Enabled {
            self.log_event("auth", "consent_enabled", "Session activity logging enabled");
        }
    }

    pub fn navigate(&self, page: AppPage) {
        self.active_page.set(page);
        self.log_event(
            page.as_module_key(),
            "navigate",
            format!("Opened {} module", page.as_module_key()),
        );
    }

    pub fn log_event(&self, module: &str, action: &str, details: impl Into<String>) {
        if self.consent.get_untracked() != SessionConsent::Enabled {
            return;
        }
        let Some(auth) = self.session.get_untracked() else {
            return;
        };
        let req = CreateActivityRequest {
            session_id: self.session_id.get_untracked(),
            module: module.to_string(),
            action: action.to_string(),
            details: details.into(),
        };
        let token = auth.id_token;
        spawn_local(async move {
            let _ = api::post_activity(&token, &req).await;
        });
    }

    pub fn trigger_refresh(&self) {
        self.refresh_tick.update(|tick| *tick = tick.wrapping_add(1));
    }

    pub fn logout(&self) {
        LocalStorage::delete(STORAGE_SESSION_KEY);
        self.session.set(None);
        self.pending_ip_challenge.set(None);
        self.selected_tx.set(None);
        self.selected_manual_tx.set(None);
        self.selected_buyer_check.set(None);
        self.show_seller_sim.set(false);
        self.consent.set(SessionConsent::Unset);
        let default_page = match self.role_selected.get_untracked() {
            Some(UserRole::Seller) => AppPage::SellerOverview,
            _ => AppPage::BuyerHome,
        };
        self.active_page.set(default_page);
        self.session_id.set(Uuid::new_v4().to_string());
    }
}

fn load_initial_lang() -> Lang {
    match LocalStorage::get::<String>(STORAGE_LANG_KEY).as_deref() {
        Ok("en") => Lang::En,
        _ => Lang::Ru,
    }
}

fn load_initial_visit_role() -> Option<UserRole> {
    match SessionStorage::get::<String>(STORAGE_VISIT_ROLE_KEY).as_deref() {
        Ok("buyer") => Some(UserRole::Buyer),
        Ok("seller") => Some(UserRole::Seller),
        _ => None,
    }
}

fn load_initial_session() -> Option<AuthResponse> {
    LocalStorage::get::<AuthResponse>(STORAGE_SESSION_KEY).ok()
}

fn clean_token(raw: &str) -> &str {
    raw.trim_matches(|c: char| matches!(c, ',' | '.' | ';' | ')' | ']' | '"' | '\'' | '<' | '>'))
}

fn extract_target_from_text(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }

    for token in trimmed.split_whitespace() {
        let candidate = clean_token(token);
        let lower = candidate.to_ascii_lowercase();
        if lower.starts_with("http://") || lower.starts_with("https://") {
            return Some(candidate.to_string());
        }
    }

    for token in trimmed.split_whitespace() {
        let candidate = clean_token(token);
        if candidate.starts_with('@') && candidate.len() > 1 {
            return Some(candidate.to_string());
        }
        if let Some((left, right)) = candidate.split_once('.') {
            if !left.is_empty()
                && !right.is_empty()
                && left.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
                && right.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
            {
                return Some(candidate.to_string());
            }
        }
    }

    Some(trimmed.to_string())
}

fn extract_shared_target_url() -> Option<String> {
    let window = web_sys::window()?;
    let search = window.location().search().ok()?;
    if search.trim().is_empty() {
        return None;
    }
    let params = web_sys::UrlSearchParams::new_with_str(&search).ok()?;
    if let Some(url) = params.get("url") {
        let trimmed = url.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    if let Some(text) = params.get("text") {
        if let Some(extracted) = extract_target_from_text(&text) {
            return Some(extracted);
        }
    }
    None
}

#[component]
pub fn App() -> impl IntoView {
    let shared_target = extract_shared_target_url();
    let mut initial_role = load_initial_visit_role();
    if shared_target.is_some() {
        initial_role = Some(UserRole::Buyer);
        let _ = SessionStorage::set(STORAGE_VISIT_ROLE_KEY, UserRole::Buyer.as_str());
    }
    let initial_page = if shared_target.is_some() {
        AppPage::BuyerHome
    } else {
        match initial_role {
            Some(UserRole::Seller) => AppPage::SellerOverview,
            _ => AppPage::BuyerHome,
        }
    };

    let ctx = AppContext {
        lang: create_rw_signal(load_initial_lang()),
        role_selected: create_rw_signal(initial_role),
        session: create_rw_signal(load_initial_session()),
        pending_ip_challenge: create_rw_signal(None),
        active_page: create_rw_signal(initial_page),
        consent: create_rw_signal(SessionConsent::Unset),
        session_id: create_rw_signal(Uuid::new_v4().to_string()),
        current_ip: create_rw_signal(NetworkIpResponse::default()),
        selected_buyer_check: create_rw_signal(None),
        selected_tx: create_rw_signal(None),
        selected_manual_tx: create_rw_signal(None),
        show_seller_sim: create_rw_signal(false),
        shared_target_url: create_rw_signal(shared_target),
        refresh_tick: create_rw_signal(0),
    };

    provide_context(ctx);

    create_effect(move |_| {
        let current_ip = ctx.current_ip;
        spawn_local(async move {
            if let Ok(ip_info) = api::get_network_ip().await {
                current_ip.set(ip_info);
            }
        });
    });

    create_effect(move |_| {
        if let Some(mut auth) = ctx.session.get_untracked() {
            let token = auth.id_token.clone();
            spawn_local(async move {
                match api::get_me(&token).await {
                    Ok(fresh_profile) => {
                        auth.user = fresh_profile;
                        let _ = LocalStorage::set(STORAGE_SESSION_KEY, &auth);
                        ctx.session.set(Some(auth));
                    }
                    Err(_) => {
                        ctx.logout();
                    }
                }
            });
        }
    });

    view! {
        <div class="min-h-[100dvh] overflow-x-hidden bg-[#FAF8F7] text-[#1D191A]">
            <Show
                when=move || ctx.role_selected.get().is_some()
                fallback=move || view! { <RoleGatewayView /> }
            >
                <Show
                    when=move || ctx.session.get().is_some()
                    fallback=move || view! {
                        <Show
                            when=move || ctx.pending_ip_challenge.get().is_some()
                            fallback=move || view! { <AuthView /> }
                        >
                            <IpVerifyView />
                        </Show>
                    }
                >
                    {move || match ctx.role_selected.get() {
                        Some(UserRole::Seller) => view! {
                            <SellerLayout>
                                {move || match ctx.active_page.get() {
                                    AppPage::SellerOverview => view! { <SellerOverviewView /> }.into_view(),
                                    AppPage::SellerTransactions => view! { <SellerTransactionsView /> }.into_view(),
                                    AppPage::SellerManualReview => view! { <SellerManualReviewView /> }.into_view(),
                                    AppPage::SellerRules => view! { <SellerRulesView /> }.into_view(),
                                    AppPage::SellerIntegrations => view! { <SellerIntegrationsView /> }.into_view(),
                                    AppPage::SellerAnalytics | AppPage::Activity => view! { <ActivityView /> }.into_view(),
                                    AppPage::SellerSettings | AppPage::Security => view! { <SecurityView /> }.into_view(),
                                    _ => view! { <SellerOverviewView /> }.into_view(),
                                }}
                            </SellerLayout>
                        }.into_view(),
                        _ => view! {
                            <div class="min-h-[100dvh] flex flex-col">
                                <BuyerNavbar />
                                <main class="flex-1 w-full max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-6 pb-24 md:pb-8">
                                    {move || match ctx.active_page.get() {
                                        AppPage::BuyerHome => view! { <BuyerHomeView /> }.into_view(),
                                        AppPage::BuyerResult => view! { <BuyerResultView /> }.into_view(),
                                        AppPage::BuyerHistory => view! { <BuyerHistoryView /> }.into_view(),
                                        AppPage::BuyerBlog => view! { <BuyerBlogView /> }.into_view(),
                                        AppPage::Activity => view! { <ActivityView /> }.into_view(),
                                        AppPage::Security => view! { <SecurityView /> }.into_view(),
                                        _ => view! { <BuyerHomeView /> }.into_view(),
                                    }}
                                </main>
                            </div>
                        }.into_view(),
                    }}

                    <Show when=move || ctx.consent.get() == SessionConsent::Unset>
                        <ConsentModal />
                    </Show>

                    <TransactionDrawer />
                </Show>
            </Show>
        </div>
    }
}
