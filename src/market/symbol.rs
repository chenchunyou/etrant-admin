/// 市值前 20 里、币安有 U 本位永续的合约，另加单独订阅的 PIEVERSE。稳定币没有可看的行情，已跳过。
pub const SYMBOLS: [&str; 21] = [
    "BTCUSDT", "ETHUSDT", "BNBUSDT", "XRPUSDT", "SOLUSDT", "TRXUSDT", "HYPEUSDT", "ZECUSDT",
    "DOGEUSDT", "XMRUSDT", "LINKUSDT", "ADAUSDT", "XLMUSDT", "BCHUSDT", "NEARUSDT", "LTCUSDT",
    "UNIUSDT", "CCUSDT", "AVAXUSDT", "SUIUSDT", "PIEVERSEUSDT",
];

/// 图表开放的周期，都是币安 U 本位支持的成交价 K 线。
pub const INTERVALS: [&str; 6] = ["1m", "5m", "15m", "1h", "4h", "1d"];

pub fn canonical_symbol(symbol: &str) -> Option<&'static str> {
    SYMBOLS.into_iter().find(|item| *item == symbol)
}

pub fn canonical_interval(interval: &str) -> Option<&'static str> {
    INTERVALS.into_iter().find(|item| *item == interval)
}

pub fn kline_stream(symbol: &str, interval: &str) -> String {
    format!("{}@kline_{interval}", symbol.to_ascii_lowercase())
}
