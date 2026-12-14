use std::net::SocketAddr;

use axum::{
    extract::{ConnectInfo, Extension, State},
    http::HeaderMap,
    Json,
};

use crate::{models::NetworkIpResponse, services::ip_service, AppState};

pub async fn get_ip(
    State(state): State<AppState>,
    headers: HeaderMap,
    peer_addr: Option<Extension<ConnectInfo<SocketAddr>>>,
) -> Json<NetworkIpResponse> {
    let addr = peer_addr.map(|Extension(ConnectInfo(a))| a);
    let info = ip_service::resolve_client_ip(&headers, addr, &state.http, &state.ip_cache).await;
    Json(info)
}
