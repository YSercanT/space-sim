// sabitler.rs
use crate::zaman::{AY, GUN, HAFTA, SAAT, YIL};
pub const G_SABITI: f64 = 6.674e-11;

// Yumuşatma (softening) uzunluğu, metre. Çok yakın geçişlerde kuvvetin sonsuza gitmesini engeller.
pub const YUMUSATMA: f64 = 1e6;

// 1 piksel = 1 milyar metre (1_000_000_000.0)
pub const MESAFE_OLCEGI: f64 = 1e9;

// Hazır simülasyon hızları: gerçek 1 saniyede geçen simülasyon süresi (s).
// 1-9 tuşları sırayla bunlara karşılık gelir. Enter ile elle de girilebilir (zaman.rs).
pub const HIZLAR: [f64; 9] = [
    SAAT,
    6.0 * SAAT,
    GUN,
    3.0 * GUN,
    HAFTA,
    AY,
    3.0 * AY,
    6.0 * AY,
    YIL,
];
pub const VARSAYILAN_HIZ: usize = 2;

// Fizik adımının olağan üst sınırı (s). Yavaş hızlarda adım küçültülür, hareket akıcı kalsın.
pub const MAKS_DT: f64 = 600.0;

// Gerçek saniyede atılabilecek en fazla fizik adımı. Çok yüksek hızlarda (≳4 yıl/sn) bu bütçeye
// sığmak için adım MAKS_DT'nin üstüne çıkar; Verlet büyük adımda da kararlı kalır.
pub const ADIM_BUTCESI: f64 = 200_000.0;

// Tek karede en fazla adım (yavaş cihazda donmayı önler; artan zaman atılır).
pub const KARE_BASINA_MAKS_ADIM: u32 = 5_000;
