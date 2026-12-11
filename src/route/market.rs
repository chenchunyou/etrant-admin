use axum::Json;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Query, State};
use axum::response::IntoResponse;
use axum::routing::get;
use serde::Deserialize;
use tokio::sync::broadcast::error::RecvError;

use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::market::{KlineBar, KlineHub, MarketHub};
use crate::result::ApiResponse;

pub fn api() -> axum::Router<AppState> {
    axum::Router::new()
        .route("/ws/market", get(ws_market))
        .route("/market/klines", get(klines))
        .route("/ws/kline", get(ws_kline))
}

/// 公开的标记价格推送，不校验登录。
async fn ws_market(ws: WebSocketUpgrade, State(state): State<AppState>) -> impl IntoResponse {
    let hub = state.market.clone();
    ws.on_upgrade(move |socket| handle_socket(socket, hub))
}

async fn handle_socket(mut socket: WebSocket, hub: MarketHub) {
    let mut rx = hub.subscribe();
    loop {
        tokio::select! {
            incoming = socket.recv() => {
                match incoming {
                    Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
                    _ => {}
                }
            }
            message = rx.recv() => {
                match message {
                    Ok(payload) => {
                        if socket.send(Message::Text(payload.to_string().into())).await.is_err() {
                            break;
                        }
                    }
                    Err(RecvError::Lagged(_)) => continue,
                    Err(RecvError::Closed) => break,
                }
            }
        }
    }
}

#[derive(Deserialize)]
struct KlineQuery {
    symbol: String,
    interval: String,
    #[serde(default, rename = "endTime")]
    end_time: Option<i64>,
    #[serde(default)]
    limit: Option<u32>,
}

/// 公开的历史 K 线，不校验登录。
async fn klines(
    State(state): State<AppState>,
    Query(query): Query<KlineQuery>,
) -> AppResult<Json<ApiResponse<Vec<KlineBar>>>> {
    let bars = state
        .kline
        .history(&query.symbol, &query.interval, query.end_time, query.limit)
        .await
        .map_err(AppError::BadRequest)?;
    Ok(Json(ApiResponse::ok(bars)))
}

#[derive(Deserialize)]
struct KlineSub {
    op: String,
    symbol: Option<String>,
    interval: Option<String>,
}

/// 公开的实时 K 线。客户端发送 `{"op":"sub","symbol","interval"}`。
async fn ws_kline(ws: WebSocketUpgrade, State(state): State<AppState>) -> impl IntoResponse {
    let hub = state.kline.clone();
    ws.on_upgrade(move |socket| handle_kline(socket, hub))
}

async fn handle_kline(mut socket: WebSocket, hub: KlineHub) {
    let mut rx = hub.subscribe();
    let mut current: Option<(&'static str, &'static str)> = None;
    loop {
        tokio::select! {
            incoming = socket.recv() => {
                match incoming {
                    Some(Ok(Message::Text(text))) => {
                        if let Some(next) = apply_sub(&hub, &text, current) {
                            current = next;
                        }
                    }
                    Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
                    _ => {}
                }
            }
            message = rx.recv() => {
                match message {
                    Ok(payload) => {
                        if !matches_sub(&payload, current) {
                            continue;
                        }
                        if socket.send(Message::Text(payload.to_string().into())).await.is_err() {
                            break;
                        }
                    }
                    Err(RecvError::Lagged(_)) => continue,
                    Err(RecvError::Closed) => break,
                }
            }
        }
    }
    if let Some((symbol, interval)) = current {
        hub.unwatch(symbol, interval);
    }
}

fn apply_sub(
    hub: &KlineHub,
    text: &str,
    current: Option<(&'static str, &'static str)>,
) -> Option<Option<(&'static str, &'static str)>> {
    let Ok(message) = serde_json::from_str::<KlineSub>(text) else {
        return None;
    };
    if message.op == "unsub" {
        if let Some((symbol, interval)) = current {
            hub.unwatch(symbol, interval);
        }
        return Some(None);
    }
    if message.op != "sub" {
        return None;
    }
    let (Some(symbol), Some(interval)) = (
        message
            .symbol
            .as_deref()
            .and_then(crate::market::symbol::canonical_symbol),
        message
            .interval
            .as_deref()
            .and_then(crate::market::symbol::canonical_interval),
    ) else {
        return None;
    };
    if current == Some((symbol, interval)) {
        return None;
    }
    if let Some((old_symbol, old_interval)) = current {
        hub.unwatch(old_symbol, old_interval);
    }
    hub.watch(symbol, interval);
    Some(Some((symbol, interval)))
}

fn matches_sub(payload: &str, current: Option<(&'static str, &'static str)>) -> bool {
    let Some((symbol, interval)) = current else {
        return false;
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(payload) else {
        return false;
    };
    value.get("type").and_then(|item| item.as_str()) == Some("kline")
        && value.get("symbol").and_then(|item| item.as_str()) == Some(symbol)
        && value.get("interval").and_then(|item| item.as_str()) == Some(interval)
}
