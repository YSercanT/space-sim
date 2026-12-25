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
use sabitler::{HIZLAR, MAKS_DT, MESAFE_OLCEGI, VARSAYILAN_HIZ};
use std::collections::VecDeque;

/// Yörünge izine kaç simüle saniyede bir nokta eklenir (1 gün) ve en fazla kaç nokta tutulur.
const IZ_ARALIGI: f64 = 86400.0;
const IZ_UZUNLUGU: usize = 400;
const SATURN: usize = 6;

#[macroquad::main("N-Body Uzay Simülasyonu")]
async fn main() {
    let mut gezegenler = fizik::gunes_sistemi();

    let mut cam = Camera::yeni(DVec3::new(0.0, 0.0, 3000.0));
    let materyal = shader::materyal_olustur();

    let textureler: Vec<Texture2D> = vec![
        load_texture("assets/1k_sun.png").await.unwrap(),
        load_texture("assets/1k_mercury.png").await.unwrap(),
        load_texture("assets/1k_venus.png").await.unwrap(),
        load_texture("assets/1k_earth.png").await.unwrap(),
        load_texture("assets/1k_mars.png").await.unwrap(),
        load_texture("assets/1k_jupiter.png").await.unwrap(),
        load_texture("assets/1k_saturn.png").await.unwrap(),
        load_texture("assets/1k_uranus.png").await.unwrap(),
        load_texture("assets/1k_neptune.png").await.unwrap(),
    ];
    let halka_texture = load_texture("assets/1k_saturn_ring.png").await.unwrap();
    let arka_plan_texture = load_texture("assets/1k_stars.png").await.unwrap();

    let mut birikmis_zaman = 0.0_f64;
    let mut ivmeler = vec![DVec3::ZERO; gezegenler.len()];
    fizik::ivmeleri_hesapla(&gezegenler, &mut ivmeler);
    let ilk_enerji = fizik::toplam_enerji(&gezegenler);
    let mut sim_zamani = 0.0_f64;
    let mut izler: Vec<VecDeque<Vec3>> = vec![VecDeque::new(); gezegenler.len()];
    let mut son_iz_zamani = f64::NEG_INFINITY;

    // Zaman hızı: gerçek 1 saniyede geçen simülasyon süresi (s). Panelden veya klavyeden değişir.
    let mut sim_saniye_basina = HIZLAR[VARSAYILAN_HIZ];
    let mut duraklatildi = false;
    let mut panel = hiz_paneli::HizPaneli::yeni();

    loop {
        panel.guncelle(&mut sim_saniye_basina, &mut duraklatildi);
        // Gerçek saniyede ~120 adımdan azına düşmesin (akıcılık), ama MAKS_DT'yi aşmasın (doğruluk)
        let hassas_dt = (sim_saniye_basina / 120.0).min(MAKS_DT);
        if !duraklatildi {
            birikmis_zaman += get_frame_time().min(0.1) as f64 * sim_saniye_basina;
        }

        while birikmis_zaman >= hassas_dt {
            fizik::verlet_adimi(&mut gezegenler, &mut ivmeler, hassas_dt);
            for cisim in gezegenler.iter_mut() {
                cisim.donus_acisi += cisim.donus_hizi * hassas_dt;
            }

            birikmis_zaman -= hassas_dt;
            sim_zamani += hassas_dt;

            if sim_zamani - son_iz_zamani >= IZ_ARALIGI {
                son_iz_zamani = sim_zamani;
                for (iz, cisim) in izler.iter_mut().zip(&gezegenler) {
                    iz.push_back((cisim.konum / MESAFE_OLCEGI).as_vec3());
                    if iz.len() > IZ_UZUNLUGU {
                        iz.pop_front();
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
            "t = {yil:.0} yil {:.0} gun   hiz = {durum}   dE/E0 = {sapma:+.2e}",
            gun - yil * 365.25
        );
        panel.ciz(sim_saniye_basina, duraklatildi);
        draw_text(&bilgi, 10.0, 24.0, 22.0, WHITE);

        next_frame().await
    }
}
