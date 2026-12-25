use crate::gezegen::Gezegen;
use crate::sabitler::{G_SABITI, YUMUSATMA};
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
