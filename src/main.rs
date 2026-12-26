use macroquad::experimental::coroutines::start_coroutine;
use macroquad::prelude::*;

mod fizik;
mod gezegen;
mod hiz_paneli;
mod kamera;
mod sabitler;
mod shader;
mod veri;
mod zaman;

use kamera::Camera;
use sabitler::{HIZLAR, KARE_BASINA_MAKS_ADIM, MESAFE_OLCEGI, VARSAYILAN_HIZ};
use std::collections::VecDeque;

/// Yörünge izi: her gezegen için periyodunun 1/IZ_TUR_BASINA'i aralıklarla nokta alınır,
/// en fazla IZ_UZUNLUGU nokta tutulur (yani her hızda ~2 tur iz görünür).
const IZ_TUR_BASINA: f64 = 200.0;
const IZ_UZUNLUGU: usize = 400;
const SATURN: usize = 6;

#[macroquad::main("N-Body Uzay Simülasyonu")]
async fn main() {
    let mut gezegenler = fizik::gunes_sistemi();

    let mut cam = Camera::yeni(DVec3::new(0.0, 0.0, 3000.0));
    let materyal = shader::materyal_olustur();

    // Tarayıcıda texture'lar ağdan tek tek indiği için yüklenirken ilerleme gösterilir
    // (yoksa ilk birkaç saniye siyah ekran kalıyor).
    const DOSYALAR: [&str; 11] = [
        "sun",
        "mercury",
        "venus",
        "earth",
        "mars",
        "jupiter",
        "saturn",
        "uranus",
        "neptune",
        "saturn_ring",
        "stars",
    ];
    // Yükleme arka planda (coroutine) yürür; ana döngü her karede yazıyı çizer ki
    // dosya inerken ekran siyaha dönüp titremesin.
    let yuklenen = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let sayac = yuklenen.clone();
    let yukleme = start_coroutine(async move {
        let mut v: Vec<Texture2D> = Vec::with_capacity(DOSYALAR.len());
        for ad in DOSYALAR {
            v.push(load_texture(&format!("assets/1k_{ad}.png")).await.unwrap());
            sayac.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        v
    });
    while !yukleme.is_done() {
        clear_background(BLACK);
        let yazi = format!(
            "yukleniyor... {}/{}",
            (yuklenen.load(std::sync::atomic::Ordering::Relaxed) + 1).min(DOSYALAR.len()),
            DOSYALAR.len()
        );
        let olcu = measure_text(&yazi, None, 28, 1.0);
        draw_text(
            &yazi,
            (screen_width() - olcu.width) / 2.0,
            screen_height() / 2.0,
            28.0,
            GRAY,
        );
        next_frame().await;
    }
    let mut textureler = yukleme.retrieve().unwrap();
    let arka_plan_texture = textureler.pop().unwrap();
    let halka_texture = textureler.pop().unwrap();

    let mut birikmis_zaman = 0.0_f64;
    let mut ivmeler = vec![DVec3::ZERO; gezegenler.len()];
    fizik::ivmeleri_hesapla(&gezegenler, &mut ivmeler);
    let ilk_enerji = fizik::toplam_enerji(&gezegenler);
    let mut sim_zamani = 0.0_f64;
    let mut izler: Vec<VecDeque<Vec3>> = vec![VecDeque::new(); gezegenler.len()];
    let mut son_iz_zamani = vec![f64::NEG_INFINITY; gezegenler.len()];
    // Dairesel yörünge yaklaşımıyla periyot: T = 2πa / v (Güneş için anlamsız, izi çizilmiyor)
    let iz_araligi: Vec<f64> = veri::GEZEGENLER
        .iter()
        .map(|v| {
            if v.hiz > 0.0 {
                std::f64::consts::TAU * v.uzaklik / v.hiz / IZ_TUR_BASINA
            } else {
                f64::INFINITY
            }
        })
        .collect();

    // Zaman hızı: gerçek 1 saniyede geçen simülasyon süresi (s). Panelden veya klavyeden değişir.
    let mut sim_saniye_basina = HIZLAR[VARSAYILAN_HIZ];
    let mut duraklatildi = false;
    let mut panel = hiz_paneli::HizPaneli::yeni();

    loop {
        panel.guncelle(&mut sim_saniye_basina, &mut duraklatildi);
        let hassas_dt = fizik::adim_suresi(sim_saniye_basina);
        if !duraklatildi {
            birikmis_zaman += get_frame_time().min(0.1) as f64 * sim_saniye_basina;
        }

        let mut adim_sayisi = 0;
        while birikmis_zaman >= hassas_dt {
            if adim_sayisi == KARE_BASINA_MAKS_ADIM {
                // Cihaz yetişemiyor: biriken zamanı at, simülasyon biraz yavaşlasın ama donmasın
                birikmis_zaman = 0.0;
                break;
            }
            adim_sayisi += 1;
            fizik::verlet_adimi(&mut gezegenler, &mut ivmeler, hassas_dt);
            for cisim in gezegenler.iter_mut() {
                cisim.donus_acisi += cisim.donus_hizi * hassas_dt;
            }

            birikmis_zaman -= hassas_dt;
            sim_zamani += hassas_dt;

            for (i, cisim) in gezegenler.iter().enumerate() {
                if sim_zamani - son_iz_zamani[i] >= iz_araligi[i] {
                    son_iz_zamani[i] = sim_zamani;
                    izler[i].push_back((cisim.konum / MESAFE_OLCEGI).as_vec3());
                    if izler[i].len() > IZ_UZUNLUGU {
                        izler[i].pop_front();
                    }
                }
            }
        }

        cam.guncelle(!panel.fare_ustunde(), !panel.yaziliyor());

        // Arka plan: 2D modda fullscreen yıldız texture'ı
        set_default_camera();
        clear_background(BLACK);
        draw_texture_ex(
            &arka_plan_texture,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(screen_width(), screen_height())),
                ..Default::default()
            },
        );

        // 3D pipeline
        set_camera(&Camera3D {
            position: cam.konum.as_vec3(),
            target: cam.hedef().as_vec3(),
            up: cam.yukari().as_vec3(),
            fovy: cam.fov as f32,
            z_near: 0.5,
            z_far: 50_000.0,
            ..Default::default()
        });

        for (i, cisim) in gezegenler.iter().enumerate() {
            cisim.ciz(&materyal, &textureler[i]);
        }

        // Yörünge izleri: eski noktalar daha soluk
        for (iz, cisim) in izler.iter().zip(&gezegenler).skip(1) {
            let son = (cisim.konum / MESAFE_OLCEGI).as_vec3();
            for k in 0..iz.len() {
                let sonraki = iz.get(k + 1).copied().unwrap_or(son);
                let alfa = 0.6 * (k + 1) as f32 / iz.len() as f32;
                draw_line_3d(iz[k], sonraki, Color::new(0.6, 0.8, 1.0, alfa));
            }
        }

        // Satürn halkası (iç/dış yarıçap gezegen yarıçapının ~1.24 ve ~2.27 katı)
        let saturn = &gezegenler[SATURN];
        let r = saturn.yaricap as f32;
        gezegen::halka_ciz(
            saturn,
            1.24 * r,
            2.27 * r,
            26.7_f32.to_radians(),
            &halka_texture,
        );

        // Bilgi satırı: geçen simülasyon süresi ve göreli enerji sapması
        set_default_camera();
        let sapma = (fizik::toplam_enerji(&gezegenler) - ilk_enerji) / ilk_enerji.abs();
        let durum = if duraklatildi {
            "duraklatildi".to_string()
        } else {
            format!("{}/sn", zaman::etiket(sim_saniye_basina))
        };
        let gun = sim_zamani / 86400.0;
        let yil = (gun / 365.25).floor();
        let bilgi = format!(
            "t = {yil:.0} yil {:.0} gun   hiz = {durum}   dt = {} s   dE/E0 = {sapma:+.2e}",
            gun - yil * 365.25,
            hassas_dt.round()
        );
        panel.ciz(sim_saniye_basina, duraklatildi);
        draw_text(&bilgi, 10.0, 24.0, 20.0, WHITE);
        draw_text(
            "tikla ve surukle: bak   scroll: yaklas   WASD / QE: gez   Shift: hizli",
            10.0,
            46.0,
            18.0,
            Color::new(1.0, 1.0, 1.0, 0.6),
        );

        next_frame().await
    }
}
