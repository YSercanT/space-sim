// sabitler.rs
pub const G_SABITI: f64 = 6.674e-11;

// Yumuşatma (softening) uzunluğu, metre. Çok yakın geçişlerde kuvvetin sonsuza gitmesini engeller.
pub const YUMUSATMA: f64 = 1e6;

// 1 piksel = 1 milyar metre (1_000_000_000.0)
pub const MESAFE_OLCEGI: f64 = 1e9;

// 1x hızda gerçek 1 saniyede geçen simülasyon süresi (1 gün)
pub const ZAMAN_ADIMI: f64 = 24.0 * 3600.0;
