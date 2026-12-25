// sabitler.rs
pub const G_SABITI: f64 = 6.674e-11;

// Yumuşatma (softening) uzunluğu, metre. Çok yakın geçişlerde kuvvetin sonsuza gitmesini engeller.
pub const YUMUSATMA: f64 = 1e6;

// 1 piksel = 1 milyar metre (1_000_000_000.0)
pub const MESAFE_OLCEGI: f64 = 1e9;

const GUN: f64 = 86400.0;

// Seçilebilir simülasyon hızları: (etiket, gerçek 1 saniyede geçen simülasyon süresi, s).
// 1-9 tuşları sırayla bunlara karşılık gelir.
pub const HIZLAR: [(&str, f64); 9] = [
    ("1 saat", 3600.0),
    ("6 saat", 6.0 * 3600.0),
    ("1 gun", GUN),
    ("3 gun", 3.0 * GUN),
    ("1 hafta", 7.0 * GUN),
    ("1 ay", 30.0 * GUN),
    ("3 ay", 91.0 * GUN),
    ("6 ay", 182.5 * GUN),
    ("1 yil", 365.25 * GUN),
];
pub const VARSAYILAN_HIZ: usize = 2;

// Fizik adımının üst sınırı (s). Yavaş hızlarda adım küçültülür, hareket akıcı kalsın.
pub const MAKS_DT: f64 = 600.0;
