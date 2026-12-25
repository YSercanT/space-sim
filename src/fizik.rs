use crate::gezegen::Gezegen;
use crate::sabitler::{ADIM_BUTCESI, G_SABITI, MAKS_DT, YUMUSATMA};
use crate::veri::GEZEGENLER;
use macroquad::prelude::*;

/// `veri::GEZEGENLER` tablosundan başlangıç durumunu kurar (toplam momentum sıfır).
pub fn gunes_sistemi() -> Vec<Gezegen> {
    let mut cisimler: Vec<Gezegen> = GEZEGENLER
        .iter()
        .map(|v| {
            let i = v.egim.to_radians();
            Gezegen {
                konum: DVec3::new(v.uzaklik, 0.0, 0.0),
                hiz: DVec3::new(0.0, v.hiz * i.cos(), v.hiz * i.sin()),
                kutle: v.kutle,
                yaricap: v.yaricap,
                donus_acisi: v.donus_acisi,
                donus_hizi: v.donus_hizi,
            }
        })
        .collect();
    momentumu_sifirla(&mut cisimler);
    cisimler
}

/// Verilen oynatma hızı (gerçek saniyede geçen simülasyon süresi) için fizik adımı:
/// akıcılık için saniyede en az ~120 adım, doğruluk için en fazla MAKS_DT; ancak
/// saniyedeki adım sayısı ADIM_BUTCESI'ni aşacaksa adım büyütülür.
pub fn adim_suresi(sim_saniye_basina: f64) -> f64 {
    (sim_saniye_basina / 120.0)
        .min(MAKS_DT)
        .max(sim_saniye_basina / ADIM_BUTCESI)
}

/// Her cisme etki eden ivmeyi hesaplar (çift başına tek kuvvet hesabı, Newton'un 3. yasası).
pub fn ivmeleri_hesapla(cisimler: &[Gezegen], ivmeler: &mut [DVec3]) {
    ivmeler.fill(DVec3::ZERO);
    let n = cisimler.len();
    for i in 0..n {
        for j in (i + 1)..n {
            let k = cisimler[i].kuvvet_hesapla(&cisimler[j]);
            ivmeler[i] += k / cisimler[i].kutle;
            ivmeler[j] -= k / cisimler[j].kutle;
        }
    }
}

/// Velocity Verlet adımı. `ivmeler` girişte a(t) olmalı; çıkışta a(t+dt) olur,
/// böylece adım başına tek bir kuvvet hesabı yapılır.
pub fn verlet_adimi(cisimler: &mut [Gezegen], ivmeler: &mut [DVec3], dt: f64) {
    for (c, a) in cisimler.iter_mut().zip(ivmeler.iter()) {
        c.hiz += 0.5 * dt * *a;
        c.konum += c.hiz * dt;
    }
    ivmeleri_hesapla(cisimler, ivmeler);
    for (c, a) in cisimler.iter_mut().zip(ivmeler.iter()) {
        c.hiz += 0.5 * dt * *a;
    }
}

/// Sistemin toplam momentumunu sıfırlar: ilk cismin (Güneş) hızını
/// diğerlerinin momentumunu dengeleyecek şekilde ayarlar, böylece kütle merkezi kaymaz.
pub fn momentumu_sifirla(cisimler: &mut [Gezegen]) {
    let digerleri: DVec3 = cisimler[1..].iter().map(|c| c.kutle * c.hiz).sum();
    cisimler[0].hiz = -digerleri / cisimler[0].kutle;
}

/// Toplam enerji: kinetik + (yumuşatılmış) potansiyel, joule.
pub fn toplam_enerji(cisimler: &[Gezegen]) -> f64 {
    let kinetik: f64 = cisimler
        .iter()
        .map(|c| 0.5 * c.kutle * c.hiz.length_squared())
        .sum();
    let mut potansiyel = 0.0;
    for (i, a) in cisimler.iter().enumerate() {
        for b in &cisimler[i + 1..] {
            let r2 = (b.konum - a.konum).length_squared() + YUMUSATMA * YUMUSATMA;
            potansiyel -= G_SABITI * a.kutle * b.kutle / r2.sqrt();
        }
    }
    kinetik + potansiyel
}

/// Toplam doğrusal momentum, kg·m/s.
#[cfg_attr(not(test), allow(dead_code))]
pub fn toplam_momentum(cisimler: &[Gezegen]) -> DVec3 {
    cisimler.iter().map(|c| c.kutle * c.hiz).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 600.0;
    const BIR_YIL: f64 = 365.25 * 86400.0;

    /// Eski yöntem (yarı-örtük Euler), yalnızca kıyas için.
    fn euler_adimi(cisimler: &mut [Gezegen], ivmeler: &mut [DVec3], dt: f64) {
        ivmeleri_hesapla(cisimler, ivmeler);
        for (c, a) in cisimler.iter_mut().zip(ivmeler.iter()) {
            c.hiz += *a * dt;
            c.konum += c.hiz * dt;
        }
    }

    /// Bir yıl simüle eder (dt = 600 s; ölçülen: Verlet ~1e-11, Euler ~5e-8), adımlar boyunca görülen en büyük göreli enerji sapmasını döner.
    fn en_buyuk_sapma(adim: fn(&mut [Gezegen], &mut [DVec3], f64)) -> f64 {
        let mut cisimler = gunes_sistemi();
        let mut ivmeler = vec![DVec3::ZERO; cisimler.len()];
        ivmeleri_hesapla(&cisimler, &mut ivmeler);
        let e0 = toplam_enerji(&cisimler);
        let mut en_buyuk = 0.0_f64;
        for _ in 0..(BIR_YIL / DT) as usize {
            adim(&mut cisimler, &mut ivmeler, DT);
            en_buyuk = en_buyuk.max(((toplam_enerji(&cisimler) - e0) / e0).abs());
        }
        en_buyuk
    }

    #[test]
    fn verlet_enerjiyi_korur() {
        let sapma = en_buyuk_sapma(verlet_adimi);
        println!("Verlet en büyük |dE/E0| = {sapma:.3e}");
        assert!(sapma < 1e-10, "enerji sapması çok büyük: {sapma:e}");
    }

    #[test]
    fn momentum_korunur() {
        let mut cisimler = gunes_sistemi();
        let mut ivmeler = vec![DVec3::ZERO; cisimler.len()];
        ivmeleri_hesapla(&cisimler, &mut ivmeler);
        // Ölçek: tek bir gezegenin (Dünya) momentumu
        let olcek = cisimler[3].kutle * cisimler[3].hiz.length();
        assert!(toplam_momentum(&cisimler).length() / olcek < 1e-12);
        for _ in 0..(BIR_YIL / DT) as usize {
            verlet_adimi(&mut cisimler, &mut ivmeler, DT);
        }
        let p = toplam_momentum(&cisimler).length();
        assert!(p / olcek < 1e-9, "momentum kaydı: {:e}", p / olcek);
    }

    #[test]
    fn euler_verletten_kotu() {
        let euler = en_buyuk_sapma(euler_adimi);
        let verlet = en_buyuk_sapma(verlet_adimi);
        println!("Euler {euler:.3e}, Verlet {verlet:.3e}");
        assert!(euler > 10.0 * verlet);
    }

    /// README grafiği için veri: `cargo test --release -- --ignored enerji_csv`
    /// target/enerji.csv dosyasına günlük |dE/E0| değerlerini yazar.
    #[test]
    #[ignore]
    fn enerji_csv() {
        let mut satirlar = vec!["gun,euler,verlet".to_string()];
        let mut durum = [gunes_sistemi(), gunes_sistemi()];
        let mut ivme = [vec![DVec3::ZERO; 9], vec![DVec3::ZERO; 9]];
        ivmeleri_hesapla(&durum[0], &mut ivme[0]);
        ivmeleri_hesapla(&durum[1], &mut ivme[1]);
        let e0 = toplam_enerji(&durum[0]);
        let gunluk = (86400.0 / DT) as usize;
        for gun in 1..=365 {
            for _ in 0..gunluk {
                euler_adimi(&mut durum[0], &mut ivme[0], DT);
                verlet_adimi(&mut durum[1], &mut ivme[1], DT);
            }
            let s = |c: &[Gezegen]| ((toplam_enerji(c) - e0) / e0).abs();
            satirlar.push(format!("{gun},{:e},{:e}", s(&durum[0]), s(&durum[1])));
        }
        std::fs::write("target/enerji.csv", satirlar.join("\n")).unwrap();
    }

    #[test]
    fn yuksek_hizda_adim() {
        use crate::zaman::{GUN, YIL};
        assert_eq!(adim_suresi(GUN), MAKS_DT);
        assert_eq!(adim_suresi(3600.0), 30.0);
        // 150 yıl/sn: adım büyür ama Merkür yörüngesi (88 gün) başına yüzlerce adım kalır
        let dt = adim_suresi(150.0 * YIL);
        assert!(dt > MAKS_DT && 88.0 * GUN / dt > 200.0, "dt = {dt}");
        // Bu adımla 10 yılda enerji hatası hâlâ küçük
        let mut cisimler = gunes_sistemi();
        let mut ivmeler = vec![DVec3::ZERO; cisimler.len()];
        ivmeleri_hesapla(&cisimler, &mut ivmeler);
        let e0 = toplam_enerji(&cisimler);
        for _ in 0..(10.0 * YIL / dt) as usize {
            verlet_adimi(&mut cisimler, &mut ivmeler, dt);
        }
        let sapma = ((toplam_enerji(&cisimler) - e0) / e0).abs();
        println!("150 yil/sn: dt = {dt:.0} s, 10 yilda |dE/E0| = {sapma:.2e}");
        assert!(sapma < 1e-5);
    }
}
