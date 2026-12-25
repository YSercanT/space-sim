//! Simülasyon hızının ("gerçek 1 saniyede geçen süre") metinden okunması ve yazdırılması.

pub const SAAT: f64 = 3600.0;
pub const GUN: f64 = 24.0 * SAAT;
pub const HAFTA: f64 = 7.0 * GUN;
pub const YIL: f64 = 365.25 * GUN;
pub const AY: f64 = YIL / 12.0;

/// Elle girilebilecek hız aralığı (s / gerçek saniye).
pub const EN_AZ: f64 = 60.0;
pub const EN_COK: f64 = 1000.0 * YIL;

/// "12 saat", "45g", "1.5 yil", "3" (birimsiz = gün) gibi bir girdiyi saniyeye çevirir.
/// Birim önekiyle tanınır, Türkçe ve İngilizce: saat/hour, dakika/min, gün/day,
/// hafta/week, ay/month, yıl/year (ör. "12s", "45g", "2w", "3mo").
pub fn coz(girdi: &str) -> Option<f64> {
    let girdi = girdi.trim().to_lowercase().replace(',', ".");
    let sayi_sonu = girdi
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(girdi.len());
    let sayi: f64 = girdi[..sayi_sonu].parse().ok()?;
    let b = girdi[sayi_sonu..].trim();
    let ile = |onekler: &[&str]| onekler.iter().any(|o| b.starts_with(o));
    let birim = if b.is_empty() || ile(&["g", "d"]) && !ile(&["dk", "dak"]) {
        GUN
    } else if ile(&["dk", "dak", "min"]) {
        60.0
    } else if ile(&["s", "ho", "hr"]) {
        SAAT
    } else if ile(&["h", "w"]) {
        HAFTA
    } else if ile(&["a", "mo"]) {
        AY
    } else if ile(&["y"]) {
        YIL
    } else {
        return None;
    };
    let saniye = sayi * birim;
    (saniye > 0.0).then(|| saniye.clamp(EN_AZ, EN_COK))
}

/// Hızı en uygun birimle yazar: 21600 -> "6 saat", 1.5 yıl -> "1.5 yil".
pub fn etiket(saniye: f64) -> String {
    let (deger, birim) = [
        (YIL, "yil"),
        (AY, "ay"),
        (HAFTA, "hafta"),
        (GUN, "gun"),
        (SAAT, "saat"),
    ]
    .into_iter()
    .find(|&(b, _)| saniye >= b * 0.999)
    .map(|(b, ad)| (saniye / b, ad))
    .unwrap_or((saniye / 60.0, "dk"));
    let metin = format!("{deger:.2}");
    let metin = metin.trim_end_matches('0').trim_end_matches('.');
    format!("{metin} {birim}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn girdiler() {
        assert_eq!(coz("12 saat"), Some(12.0 * SAAT));
        assert_eq!(coz("12s"), Some(12.0 * SAAT));
        assert_eq!(coz("45g"), Some(45.0 * GUN));
        assert_eq!(coz("45 gün"), Some(45.0 * GUN));
        assert_eq!(coz("3"), Some(3.0 * GUN));
        assert_eq!(coz("2 hafta"), Some(2.0 * HAFTA));
        assert_eq!(coz("2 ay"), Some(2.0 * AY));
        assert_eq!(coz("1,5 yıl"), Some(1.5 * YIL));
        assert_eq!(coz("30 dakika"), Some(30.0 * 60.0));
        assert_eq!(coz("150 yil"), Some(150.0 * YIL));
        assert_eq!(coz("5000 yil"), Some(EN_COK));
        assert_eq!(coz("12 hours"), Some(12.0 * SAAT));
        assert_eq!(coz("45 days"), Some(45.0 * GUN));
        assert_eq!(coz("2 weeks"), Some(2.0 * HAFTA));
        assert_eq!(coz("3 months"), Some(3.0 * AY));
        assert_eq!(coz("1.5 years"), Some(1.5 * YIL));
        assert_eq!(coz("30 min"), Some(30.0 * 60.0));
        assert_eq!(coz(""), None);
        assert_eq!(coz("abc"), None);
        assert_eq!(coz("0"), None);
    }

    #[test]
    fn etiketler() {
        assert_eq!(etiket(6.0 * SAAT), "6 saat");
        assert_eq!(etiket(GUN), "1 gun");
        assert_eq!(etiket(1.5 * YIL), "1.5 yil");
        assert_eq!(etiket(1.5 * AY), "1.5 ay");
        assert_eq!(etiket(3.0 * AY), "3 ay");
        assert_eq!(etiket(30.0 * 60.0), "30 dk");
    }
}
