use macroquad::prelude::*;

mod fizik;
mod gezegen;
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

    // Zaman hızı (gerçek 1 saniyede geçen simülasyon süresi, s):
    // 1-9 ile hazır kademe seç, +/- ile bir kademe değiştir, Enter ile elle gir, boşluk ile duraklat
    let mut sim_saniye_basina = HIZLAR[VARSAYILAN_HIZ];
    let mut hiz_girdisi: Option<String> = None;
    let mut duraklatildi = false;
    const SAYI_TUSLARI: [KeyCode; 9] = [
        KeyCode::Key1,
        KeyCode::Key2,
        KeyCode::Key3,
        KeyCode::Key4,
        KeyCode::Key5,
        KeyCode::Key6,
        KeyCode::Key7,
        KeyCode::Key8,
        KeyCode::Key9,
    ];

    loop {
        let enter = is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter);
        if let Some(metin) = hiz_girdisi.as_mut() {
            // Elle hız girişi: yazılan karakterleri topla
            while let Some(c) = get_char_pressed() {
                if !c.is_control() && metin.chars().count() < 16 {
                    metin.push(c);
                }
            }
            if is_key_pressed(KeyCode::Backspace) {
                metin.pop();
            }
            if enter {
                if let Some(s) = zaman::coz(metin) {
                    sim_saniye_basina = s;
                }
                hiz_girdisi = None;
            } else if is_key_pressed(KeyCode::Escape) {
                hiz_girdisi = None;
            }
        } else {
            while get_char_pressed().is_some() {}
            if enter {
                hiz_girdisi = Some(String::new());
            }
            if let Some(i) = SAYI_TUSLARI.iter().position(|&t| is_key_pressed(t)) {
                sim_saniye_basina = HIZLAR[i];
            }
            if is_key_pressed(KeyCode::Equal) || is_key_pressed(KeyCode::KpAdd) {
                let sonraki = HIZLAR.iter().find(|&&h| h > sim_saniye_basina * 1.001);
                sim_saniye_basina = *sonraki.unwrap_or(&sim_saniye_basina);
            }
            if is_key_pressed(KeyCode::Minus) || is_key_pressed(KeyCode::KpSubtract) {
                let onceki = HIZLAR
                    .iter()
                    .rev()
                    .find(|&&h| h < sim_saniye_basina * 0.999);
                sim_saniye_basina = *onceki.unwrap_or(&sim_saniye_basina);
            }
            if is_key_pressed(KeyCode::Space) {
                duraklatildi = !duraklatildi;
            }
        }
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

        if hiz_girdisi.is_none() {
            cam.guncelle();
        }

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
            up: Vec3::Y,
            fovy: cam.fov as f32,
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
        let yardim = match &hiz_girdisi {
            Some(metin) => format!(
                "hiz gir (gercek 1 sn'de): {metin}_   ornek: 12 saat, 45 gun, 2 ay, 1.5 yil   Enter / Esc"
            ),
            None => "hiz: 1-9 / + -   elle gir: Enter   duraklat: bosluk".to_string(),
        };
        let renk = if hiz_girdisi.is_some() {
            YELLOW
        } else {
            Color::new(1.0, 1.0, 1.0, 0.6)
        };
        draw_text(&yardim, 10.0, 46.0, 18.0, renk);
        draw_text(&bilgi, 10.0, 24.0, 22.0, WHITE);

        next_frame().await
    }
}
