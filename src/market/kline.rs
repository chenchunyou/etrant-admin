use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use futures_util::StreamExt;
use nautilus_binance::common::enums::{BinanceEnvironment, BinanceProductType};
use nautilus_binance::futures::http::client::BinanceRawFuturesHttpClient;
use nautilus_binance::futures::http::models::BinanceFuturesKline;
use nautilus_binance::futures::http::query::BinanceKlinesParams;
use nautilus_binance::futures::websocket::BinanceFuturesWebSocketClient;
use nautilus_binance::futures::websocket::streams::messages::BinanceFuturesWsStreamsMessage;
use nautilus_network::websocket::TransportBackend;
use serde::Serialize;
use tokio::sync::{broadcast, mpsc};

use super::symbol::{canonical_interval, canonical_symbol, kline_stream};

const DEFAULT_LIMIT: u32 = 500;
const MAX_LIMIT: u32 = 1500;

#[derive(Clone, Serialize)]
pub struct KlineBar {
    pub timestamp: i64,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: f64,
}

enum Cmd {
    Add(String),
    Remove(String),
}

/// 成交价 K 线：历史走 nautilus HTTP 客户端，实时按需订阅。
#[derive(Clone)]
pub struct KlineHub {
    http: BinanceRawFuturesHttpClient,
    cmd_tx: mpsc::UnboundedSender<Cmd>,
    tx: broadcast::Sender<Arc<str>>,
}

impl KlineHub {
    pub fn start(proxy_url: Option<String>) -> anyhow::Result<Self> {
        let http = BinanceRawFuturesHttpClient::new(
            BinanceProductType::UsdM,
            BinanceEnvironment::Live,
            None,
            None,
            None,
            None,
            Some(30),
            proxy_url.clone(),
        )
        .map_err(|error| anyhow::anyhow!("创建币安合约 HTTP 客户端失败: {error}"))?;
        let (cmd_tx, cmd_rx) = mpsc::unbounded_channel();
        let (tx, _) = broadcast::channel(256);
        let hub = Self {
            http,
            cmd_tx,
            tx: tx.clone(),
        };
        tokio::spawn(async move {
            run(tx, cmd_rx, proxy_url).await;
        });
        Ok(hub)
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Arc<str>> {
        self.tx.subscribe()
    }

    pub fn watch(&self, symbol: &str, interval: &str) {
        let _ = self.cmd_tx.send(Cmd::Add(kline_stream(symbol, interval)));
    }

    pub fn unwatch(&self, symbol: &str, interval: &str) {
        let _ = self
            .cmd_tx
            .send(Cmd::Remove(kline_stream(symbol, interval)));
    }

    pub async fn history(
        &self,
        symbol: &str,
        interval: &str,
        end_time: Option<i64>,
        limit: Option<u32>,
    ) -> Result<Vec<KlineBar>, String> {
        let symbol = canonical_symbol(symbol).ok_or_else(|| "不支持的合约".to_string())?;
        let interval = canonical_interval(interval).ok_or_else(|| "不支持的周期".to_string())?;
        let limit = limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
        let params = BinanceKlinesParams {
            symbol: symbol.to_string(),
            interval: interval.to_string(),
            start_time: None,
            end_time,
            limit: Some(limit),
        };
        let klines = self.http.klines(&params).await.map_err(|error| {
            tracing::error!(%error, symbol, interval, "获取K线失败");
            let text = error.to_string();
            if text.contains("restricted location") {
                "币安拒绝了历史K线，当前网络位置受限".to_string()
            } else {
                "获取K线失败".to_string()
            }
        })?;
        Ok(klines.into_iter().filter_map(bar_from_rest).collect())
    }
}

async fn run(
    tx: broadcast::Sender<Arc<str>>,
    mut cmds: mpsc::UnboundedReceiver<Cmd>,
    proxy_url: Option<String>,
) {
    let mut counts: HashMap<String, usize> = HashMap::new();
    loop {
        if let Err(error) = session(&tx, &mut cmds, &mut counts, proxy_url.as_deref()).await {
            tracing::error!(%error, "K线订阅中断，即将重连");
        } else {
            tracing::warn!("K线流结束，即将重连");
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
}

async fn session(
    tx: &broadcast::Sender<Arc<str>>,
    cmds: &mut mpsc::UnboundedReceiver<Cmd>,
    counts: &mut HashMap<String, usize>,
    proxy_url: Option<&str>,
) -> anyhow::Result<()> {
    let mut client = BinanceFuturesWebSocketClient::new(
        BinanceProductType::UsdM,
        BinanceEnvironment::Live,
        None,
        None,
        None,
        Some(60),
        TransportBackend::default(),
    )
    .map_err(|error| anyhow::anyhow!("创建币安K线客户端失败: {error}"))?
    .with_proxy(proxy_url.map(str::to_string));

    client
        .connect()
        .await
        .map_err(|error| anyhow::anyhow!("连接币安K线失败: {error}"))?;

    let active: Vec<String> = counts.keys().cloned().collect();
    if !active.is_empty() {
        client
            .subscribe(active)
            .await
            .map_err(|error| anyhow::anyhow!("订阅K线失败: {error}"))?;
    }
    tracing::info!(streams = counts.len(), "K线连接已就绪");

    let mut messages = std::pin::pin!(client.stream());
    loop {
        tokio::select! {
            biased;
            cmd = cmds.recv() => {
                match cmd {
                    Some(Cmd::Add(stream)) => add_stream(&client, counts, stream).await?,
                    Some(Cmd::Remove(stream)) => remove_stream(&client, counts, stream).await,
                    None => return Ok(()),
                }
            }
            message = messages.next() => {
                match message {
                    Some(BinanceFuturesWsStreamsMessage::Kline(update)) => {
                        publish_kline(tx, &update);
                    }
                    Some(BinanceFuturesWsStreamsMessage::Reconnected) => {
                        let streams: Vec<String> = counts.keys().cloned().collect();
                        if !streams.is_empty() {
                            tracing::info!(count = streams.len(), "币安K线已重连，重新订阅");
                            client.subscribe(streams).await.map_err(|error| anyhow::anyhow!("重订阅K线失败: {error}"))?;
                        }
                    }
                    Some(BinanceFuturesWsStreamsMessage::Error(error)) => {
                        tracing::warn!(code = error.code, message = %error.msg, "币安K线错误");
                    }
                    None => return Ok(()),
                    _ => {}
                }
            }
        }
    }
}

async fn add_stream(
    client: &BinanceFuturesWebSocketClient,
    counts: &mut HashMap<String, usize>,
    stream: String,
) -> anyhow::Result<()> {
    let count = counts.entry(stream.clone()).or_insert(0);
    *count += 1;
    if *count != 1 {
        return Ok(());
    }
    client
        .subscribe(vec![stream])
        .await
        .map_err(|error| anyhow::anyhow!("订阅K线失败: {error}"))
}

async fn remove_stream(
    client: &BinanceFuturesWebSocketClient,
    counts: &mut HashMap<String, usize>,
    stream: String,
) {
    let Some(count) = counts.get_mut(&stream) else {
        return;
    };
    *count = count.saturating_sub(1);
    if *count > 0 {
        return;
    }
    counts.remove(&stream);
    if let Err(error) = client.unsubscribe(vec![stream]).await {
        tracing::warn!(%error, "退订K线失败");
    }
}

fn publish_kline(
    tx: &broadcast::Sender<Arc<str>>,
    update: &nautilus_binance::futures::websocket::streams::messages::BinanceFuturesKlineMsg,
) {
    let Some(symbol) = canonical_symbol(update.symbol.as_str()) else {
        return;
    };
    let interval = update.kline.interval.as_str();
    if canonical_interval(interval).is_none() {
        return;
    }
    let Some(bar) = bar_from_parts(
        update.kline.start_time,
        &update.kline.open,
        &update.kline.high,
        &update.kline.low,
        &update.kline.close,
        &update.kline.volume,
    ) else {
        return;
    };
    let _ = tx.send(Arc::from(
        serde_json::json!({
            "type": "kline",
            "symbol": symbol,
            "interval": interval,
            "timestamp": bar.timestamp,
            "open": bar.open,
            "high": bar.high,
            "low": bar.low,
            "close": bar.close,
            "volume": bar.volume,
        })
        .to_string(),
    ));
}

fn bar_from_rest(kline: BinanceFuturesKline) -> Option<KlineBar> {
    bar_from_parts(
        kline.open_time,
        &kline.open,
        &kline.high,
        &kline.low,
        &kline.close,
        &kline.volume,
    )
}

fn bar_from_parts(
    timestamp: i64,
    open: &str,
    high: &str,
    low: &str,
    close: &str,
    volume: &str,
) -> Option<KlineBar> {
    Some(KlineBar {
        timestamp,
        open: finite(open)?,
        high: finite(high)?,
        low: finite(low)?,
        close: finite(close)?,
        volume: finite(volume)?,
    })
}

fn finite(value: &str) -> Option<f64> {
    let number = value.parse::<f64>().ok()?;
    number.is_finite().then_some(number)
}
