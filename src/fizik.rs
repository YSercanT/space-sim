use crate::gezegen::Gezegen;
use macroquad::prelude::*;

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
