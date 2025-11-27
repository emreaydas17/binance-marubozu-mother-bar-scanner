# 📊 Binance Futures Marubozu Mother Bar Scanner

![Rust](https://img.shields.io/badge/built_with-Rust-dca282.svg)
![Binance](https://img.shields.io/badge/API-Binance_Futures-FCD535.svg)
![License](https://img.shields.io/badge/license-MIT-blue.svg)

A high-performance, asynchronous CLI tool written in **Rust** that scans Binance Perpetual Futures markets for the **"Marubozu Mother Bar"** price action pattern.

---

## 🇺🇸 English

### 🚀 Features

- **Real-time Scanning:** Fetches market data for multiple pairs concurrently.
- **Customizable:** Easily configure timeframes (e.g., 15m, 1h) and lookback periods via the source code.
- **Price Action Logic:** Detects specific "Inside Bar" formations following a momentum candle (Marubozu).

### 🧠 The Strategy: Marubozu Mother Bar

The tool looks for a specific 2-candle formation that often indicates a pause in a strong trend before a potential continuation or breakout.

1.  **Mother Bar (Leg 1):** A "Marubozu Open" candle.
    * **Bullish:** Open ≈ Low (Strong buying pressure from the start).
    * **Bearish:** Open ≈ High (Strong selling pressure from the start).
2.  **Child Bar (Leg 2):** An "Inside Bar".
    * The High and Low of this candle are completely contained within the High and Low of the Mother Bar.

## 🇹🇷 Türkçe

Binance Vadeli İşlemler (Futures) piyasasında "Marubozu Mother Bar" fiyat hareketini tarayan, Rust ile yazılmış yüksek performanslı bir komut satırı aracıdır.

### 🚀 Özellikler

- **Eş Zamanlı Tarama:** Birden fazla parite için piyasa verilerini eş zamanlı olarak getirir.
- **Özelleştirilebilir:** Kaynak kodu aracılığıyla zaman dilimlerini (örneğin 15 dk, 1 saat) ve geriye dönük periyotları kolayca yapılandırın.
- **Price Action Mantığı:** Güçlü bir momentum mumunun (Marubozu) ardından gelen sıkışma (Inside Bar) yapılarını tespit eder.

### 🧠 Strateji: Marubozu Mother Bar

Bu araç, genellikle güçlü bir trendin ardından gelen duraksamayı veya potansiyel bir kırılımı işaret eden 2 mumluk özel bir formasyonu arar:

1.  **Mother Bar (1. Mum):** Bir "Marubozu Açılış" mumu.
    * **Yükseliş (Bullish):** Açılış ≈ En Düşük (Başlangıçtan itibaren güçlü alım).
    * **Düşüş (Bearish):** Açılış ≈ En Yüksek (Başlangıçtan itibaren güçlü satış).
2.  **Child Bar (2. Mum):** Bir "Inside Bar" (İç Mum).
    * Bu mumun En Yüksek ve En Düşük seviyeleri, tamamen Mother Bar'ın sınırları içinde kalır.