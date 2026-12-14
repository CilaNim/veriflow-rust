use gloo_storage::{LocalStorage, Storage};
use leptos::*;
use uuid::Uuid;

use crate::api;
use crate::components::{
    ActivityView, AuthView, ConsentModal, DashboardView, SettingsView, Sidebar, SimulatorView,
    TransactionDrawer,
};
use crate::i18n::Lang;
use crate::types::{AuthResponse, CreateActivityRequest, NetworkIpResponse, TransactionRecord};

const STORAGE_LANG_KEY: &str = "veriflow_lang";
const STORAGE_SESSION_KEY: &str = "veriflow_session";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AppPage {
    Dashboard,
    Simulator,
    Activity,
    Settings,
}

impl AppPage {
    pub fn as_module_key(self) -> &'static str {
        match self {
            AppPage::Dashboard => "dashboard",
            AppPage::Simulator => "simulator",
            AppPage::Activity => "activity",
            AppPage::Settings => "settings",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SessionConsent {
    Unset,
    Enabled,
    Disabled,
}

#[derive(Clone, Copy)]
pub struct AppContext {
    pub lang: RwSignal<Lang>,
    pub session: RwSignal<Option<AuthResponse>>,
    pub active_page: RwSignal<AppPage>,
    pub consent: RwSignal<SessionConsent>,
    pub session_id: RwSignal<String>,
    pub current_ip: RwSignal<NetworkIpResponse>,
    pub selected_tx: RwSignal<Option<TransactionRecord>>,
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

    pub fn set_session(&self, auth: Option<AuthResponse>) {
        match &auth {
            Some(resp) => {
                let _ = LocalStorage::set(STORAGE_SESSION_KEY, resp);
            }
            None => {
                LocalStorage::delete(STORAGE_SESSION_KEY);
                self.selected_tx.set(None);
            }
        }
        self.session.set(auth);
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
        self.selected_tx.set(None);
        self.consent.set(SessionConsent::Unset);
        self.active_page.set(AppPage::Dashboard);
        self.session_id.set(Uuid::new_v4().to_string());
    }
}

fn load_initial_lang() -> Lang {
    match LocalStorage::get::<String>(STORAGE_LANG_KEY).as_deref() {
        Ok("en") => Lang::En,
        _ => Lang::Ru,
    }
}

fn load_initial_session() -> Option<AuthResponse> {
    LocalStorage::get::<AuthResponse>(STORAGE_SESSION_KEY).ok()
}

#[component]
pub fn App() -> impl IntoView {
    let ctx = AppContext {
        lang: create_rw_signal(load_initial_lang()),
        session: create_rw_signal(load_initial_session()),
        active_page: create_rw_signal(AppPage::Dashboard),
        consent: create_rw_signal(SessionConsent::Unset),
        session_id: create_rw_signal(Uuid::new_v4().to_string()),
        current_ip: create_rw_signal(NetworkIpResponse::default()),
        selected_tx: create_rw_signal(None),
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
        if let Some(auth) = ctx.session.get_untracked() {
            let token = auth.id_token.clone();
            spawn_local(async move {
                if api::get_me(&token).await.is_err() {
                    ctx.logout();
                }
            });
        }
    });

    view! {
        <div class="min-h-screen bg-[#F9FAFB] text-gray-900">
            <Show
                when=move || ctx.session.get().is_some()
                fallback=move || view! { <AuthView /> }
            >
                <div class="flex min-h-screen">
                    <Sidebar />
                    <main class="flex-1 min-w-0 p-6 lg:p-8 overflow-y-auto">
                        {move || match ctx.active_page.get() {
                            AppPage::Dashboard => view! { <DashboardView /> }.into_view(),
                            AppPage::Simulator => view! { <SimulatorView /> }.into_view(),
                            AppPage::Activity => view! { <ActivityView /> }.into_view(),
                            AppPage::Settings => view! { <SettingsView /> }.into_view(),
                        }}
                    </main>
                </div>

                <Show when=move || ctx.consent.get() == SessionConsent::Unset>
                    <ConsentModal />
                </Show>

                <TransactionDrawer />
            </Show>
        </div>
    }
}
