mod api;
mod app;
mod components;
mod i18n;
mod types;

fn main() {
    leptos::mount_to_body(app::App);
}
