// sabitler.rs
pub const G_SABITI: f64 = 6.674e-11;

// Yumuşatma (softening) uzunluğu, metre. Çok yakın geçişlerde kuvvetin sonsuza gitmesini engeller.
pub const YUMUSATMA: f64 = 1e6;

// 1 piksel = 1 milyar metre (1_000_000_000.0)
pub const MESAFE_OLCEGI: f64 = 1e9;

pub const ZAMAN_ADIMI: f64 = 24.0 * 3600.0 * 1.0 ; // 10 günün saniye karşılığı 