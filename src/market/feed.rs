use std::collections::HashMap;
use std::time::Duration;

use anyhow::Context;
use futures_util::StreamExt;
use nautilus_binance::common::enums::{BinanceEnvironment, BinanceProductType};
use nautilus_binance::futures::websocket::BinanceFuturesWebSocketClient;
use nautilus_binance::futures::websocket::streams::messages::BinanceFuturesWsStreamsMessage;
use nautilus_network::websocket::TransportBackend;

use super::hub::MarketHub;

/// 市值前 20 里、币安有 U 本位永续的合约。稳定币没有可看的标记价格，已跳过。
const SYMBOLS: [&str; 20] = [
    "BTCUSDT", "ETHUSDT", "BNBUSDT", "XRPUSDT", "SOLUSDT", "TRXUSDT", "HYPEUSDT", "ZECUSDT",
    "DOGEUSDT", "XMRUSDT", "LINKUSDT", "ADAUSDT", "XLMUSDT", "BCHUSDT", "NEARUSDT", "LTCUSDT",
    "UNIUSDT", "CCUSDT", "AVAXUSDT", "SUIUSDT",
];

#[derive(Default)]
struct Quote {
    mark: Option<String>,
    /// 24 小时涨跌幅，单位是百分比，例如 `"1.23"`、`"-0.45"`
    change: Option<String>,
    ts: i64,
}

pub async fn run(hub: MarketHub, proxy_url: Option<String>) {
    loop {
        if let Err(error) = session(&hub, proxy_url.as_deref()).await {
            tracing::error!(%error, "标记价格订阅中断，即将重连");
        } else {
            tracing::warn!("标记价格流结束，即将重连");
        }
        hub.publish(r#"{"type":"status","connected":false}"#);
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
}

async fn session(hub: &MarketHub, proxy_url: Option<&str>) -> anyhow::Result<()> {
    let mut client = BinanceFuturesWebSocketClient::new(
        BinanceProductType::UsdM,
        BinanceEnvironment::Live,
        None,
        None,
        None,
        Some(60),
        TransportBackend::default(),
    )
    .context("创建币安合约行情客户端失败")?
    .with_proxy(proxy_url.map(str::to_string));

    client
        .connect()
        .await
        .map_err(|error| anyhow::anyhow!("连接币安合约行情失败: {error}"))?;

    let mut messages = std::pin::pin!(client.stream());
    subscribe(&client).await?;
    hub.publish(r#"{"type":"status","connected":true}"#);
    tracing::info!(
        count = SYMBOLS.len(),
        "已订阅市值前 20 的 U 本位永续标记价格与 24 小时涨跌幅"
    );

    let mut quotes: HashMap<&str, Quote> = HashMap::new();
    while let Some(message) = messages.next().await {
        match message {
            BinanceFuturesWsStreamsMessage::MarkPrice(update) => {
                let Some(symbol) = tracked_symbol(update.symbol.as_str()) else {
                    continue;
                };
                let quote = quotes.entry(symbol).or_default();
                quote.mark = Some(update.mark_price);
                quote.ts = update.event_time;
                publish_quote(hub, symbol, quote);
            }
            BinanceFuturesWsStreamsMessage::Ticker(update) => {
                let Some(symbol) = tracked_symbol(update.symbol.as_str()) else {
                    continue;
                };
                let quote = quotes.entry(symbol).or_default();
                quote.change = Some(update.price_change_percent);
                if quote.ts == 0 {
                    quote.ts = update.event_time;
                }
                publish_quote(hub, symbol, quote);
            }
            BinanceFuturesWsStreamsMessage::Reconnected => {
                tracing::info!("币安行情已重连，重新订阅标记价格");
                subscribe(&client).await?;
                hub.publish(r#"{"type":"status","connected":true}"#);
            }
            BinanceFuturesWsStreamsMessage::Error(error) => {
                tracing::warn!(code = error.code, message = %error.msg, "币安行情错误");
            }
            _ => {}
        }
    }

    Ok(())
}

async fn subscribe(client: &BinanceFuturesWebSocketClient) -> anyhow::Result<()> {
    let streams = SYMBOLS
        .into_iter()
        .flat_map(|symbol| {
            let name = symbol.to_ascii_lowercase();
            [format!("{name}@markPrice@1s"), format!("{name}@ticker")]
        })
        .collect();
    client
        .subscribe(streams)
        .await
        .map_err(|error| anyhow::anyhow!("订阅标记价格失败: {error}"))
}

fn tracked_symbol(symbol: &str) -> Option<&'static str> {
    SYMBOLS.into_iter().find(|item| *item == symbol)
}

fn publish_quote(hub: &MarketHub, symbol: &str, quote: &Quote) {
    let Some(mark) = quote.mark.as_deref() else {
        return;
    };
    hub.publish(
        serde_json::json!({
            "type": "mark",
            "symbol": symbol,
            "mark": mark,
            "change": quote.change,
            "ts": quote.ts,
        })
        .to_string(),
    );
}
