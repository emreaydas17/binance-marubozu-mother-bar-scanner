use reqwest::Client;
use std::error::Error;
use std::time::Duration;

// --- AYARLAR ---
const TIMEFRAME: &str = "15m"; // Zaman dilimi
const LOOKBACK_CANDLES: usize = 4; // Geriye dönük bakılacak mum sayısı
const BASE_URL: &str = "https://fapi.binance.com"; // Binance Futures URL

// Sadece kullandığımız Candle yapısı kalıyor
struct Candle {
    open: f64,
    high: f64,
    low: f64,
    close: f64,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let client = Client::new();

    // Taranacak coin listesi
    let symbols = vec![
        "BTCUSDT",
        "ETHUSDT",
        "SUIUSDT",
        "SOLUSDT",
        "AAVEUSDT",
        "AVAXUSDT",
        "1000PEPEUSDT",
        "WIFUSDT",
        "TRUMPUSDT",
        "DOGEUSDT",
        "XRPUSDT",
        "BNBUSDT",
        "LINKUSDT",
        "NEARUSDT",
        "ENAUSDT",
    ];

    println!(
        "--- Tarama Başlıyor: {} Timeframe, Son {} Mum ---",
        TIMEFRAME, LOOKBACK_CANDLES
    );

    for symbol in symbols {
        if let Err(e) = check_symbol(&client, symbol).await {
            println!("Hata ({}): {}", symbol, e);
        }
        // Hızlı istek atıp ban yememek için kısa bekleme
        tokio::time::sleep(Duration::from_millis(100)).await;
    }

    println!("--- Tarama Tamamlandı ---");
    Ok(())
}

async fn check_symbol(client: &Client, symbol: &str) -> Result<(), Box<dyn Error>> {
    let limit = LOOKBACK_CANDLES + 5;
    let url = format!(
        "{}/fapi/v1/klines?symbol={}&interval={}&limit={}",
        BASE_URL, symbol, TIMEFRAME, limit
    );

    let resp = client.get(&url).send().await?;

    if !resp.status().is_success() {
        return Err(format!("API Hatası: {}", resp.status()).into());
    }

    let raw_data: Vec<serde_json::Value> = resp.json().await?;

    let mut candles: Vec<Candle> = Vec::new();
    for item in raw_data {
        // Binance verisi [time, open, high, low, close...] dizisi olarak gelir
        let open = item[1].as_str().unwrap_or("0").parse::<f64>()?;
        let high = item[2].as_str().unwrap_or("0").parse::<f64>()?;
        let low = item[3].as_str().unwrap_or("0").parse::<f64>()?;
        let close = item[4].as_str().unwrap_or("0").parse::<f64>()?;

        candles.push(Candle {
            open,
            high,
            low,
            close,
        });
    }

    if !candles.is_empty() {
        candles.pop(); // Devam eden son mumu çıkar
    }

    candles.reverse(); // En güncel mum [0] olacak şekilde ters çevir

    for i in 0..LOOKBACK_CANDLES {
        if i + 1 >= candles.len() {
            break;
        }

        let child = &candles[i];
        let mother = &candles[i + 1];

        // 1. Bullish Marubozu Mother Bar
        // (Açılış = En Düşük) ve (Kapanış > Açılış)
        let is_bull_marubozu =
            (mother.open - mother.low).abs() < (mother.open * 0.0001) && mother.close > mother.open;
        let is_inside_bar = mother.high > child.high && mother.low < child.low;

        if is_bull_marubozu && is_inside_bar {
            print_signal(symbol, "BULLISH Marubozu Mom", i);
        }

        // 2. Bearish Marubozu Mother Bar
        // (Açılış = En Yüksek) ve (Kapanış < Açılış)
        let is_bear_marubozu = (mother.open - mother.high).abs() < (mother.open * 0.0001)
            && mother.close < mother.open;

        if is_bear_marubozu && is_inside_bar {
            print_signal(symbol, "BEARISH Marubozu Mom", i);
        }
    }

    Ok(())
}

fn print_signal(symbol: &str, pattern: &str, bars_ago_index: usize) {
    let count = bars_ago_index + 1;
    println!(
        "BULUNDU! -> [{}] {} | {} | Durum: {} mum önce",
        symbol, pattern, TIMEFRAME, count
    );
}
