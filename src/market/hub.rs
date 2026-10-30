use std::sync::Arc;

use tokio::sync::broadcast;

/// 标记价格广播。没有订阅者时发送会失败，调用方忽略即可。
#[derive(Clone)]
pub struct MarketHub {
    tx: broadcast::Sender<Arc<str>>,
}

impl MarketHub {
    pub fn new() -> Self {
        let (tx, _) = broadcast::channel(256);
        Self { tx }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Arc<str>> {
        self.tx.subscribe()
    }

    pub fn publish(&self, payload: impl AsRef<str>) {
        let _ = self.tx.send(Arc::from(payload.as_ref()));
    }

    /// 后台任务：连接币安并持续推送标记价格。断线后自行重连，不阻塞进程启动。
    pub fn spawn_feed(&self, proxy_url: Option<String>) {
        let hub = self.clone();
        tokio::spawn(async move {
            super::feed::run(hub, proxy_url).await;
        });
    }
}
