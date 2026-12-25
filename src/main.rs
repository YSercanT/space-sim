use macroquad::prelude::*;

mod gezegen;
mod kamera;
mod sabitler;
mod shader;
mod veri;

use gezegen::Gezegen;
use std::collections::VecDeque;
use kamera::Camera;
use sabitler::ZAMAN_ADIMI;
use veri::GEZEGENLER;

#[macroquad::main("N-Body Uzay Simülasyonu")]
async fn main() {
    let mut gezegenler: Vec<Gezegen> = GEZEGENLER.iter().map(|v| {
        let i = v.egim.to_radians();
        Gezegen {
            konum:       DVec3::new(v.uzaklik, 0.0, 0.0),
            hiz:         DVec3::new(0.0, v.hiz * i.cos(), v.hiz * i.sin()),
            kutle:       v.kutle,
            yaricap:     v.yaricap,
            donus_acisi: v.donus_acisi,
            donus_hizi:  v.donus_hizi,
            iz:          VecDeque::new(),
        }
    }).collect();

    let mut cam = Camera::yeni(DVec3::new(0.0, 0.0, 3000.0));
    let materyal = shader::materyal_olustur();

    let textureler: Vec<Texture2D> = vec![
        load_texture("assets/2k_sun.png").await.unwrap(),
        load_texture("assets/2k_mercury.png").await.unwrap(),
        load_texture("assets/2k_venus.png").await.unwrap(),
        load_texture("assets/2k_earth.png").await.unwrap(),
        load_texture("assets/2k_mars.png").await.unwrap(),
        load_texture("assets/2k_jupiter.png").await.unwrap(),
        load_texture("assets/2k_saturn.png").await.unwrap(),
        load_texture("assets/2k_uranus.png").await.unwrap(),
        load_texture("assets/2k_neptune.png").await.unwrap(),
    ];
    let _halka_texture    = load_texture("assets/2k_saturn_ring.png").await.unwrap();
    let arka_plan_texture = load_texture("assets/2k_stars.png").await.unwrap();

    let mut birikmis_zaman = 0.0_f64;
    let hassas_dt = 600.0_f64;
    let mut kuvvetler = vec![DVec3::ZERO; gezegenler.len()];

    loop {
        birikmis_zaman += get_frame_time() as f64 * ZAMAN_ADIMI;

        while birikmis_zaman >= hassas_dt {
            let n = gezegenler.len();
            kuvvetler.fill(DVec3::ZERO);

            for i in 0..n {
                for j in (i + 1)..n {
                    let k = gezegenler[i].kuvvet_hesapla(&gezegenler[j]);
                    kuvvetler[i] += k;
                    kuvvetler[j] -= k;
                }
            }

            for (i, cisim) in gezegenler.iter_mut().enumerate() {
                cisim.hareket_et(kuvvetler[i], hassas_dt);
            }

            birikmis_zaman -= hassas_dt;
        }

        cam.guncelle();

        // Arka plan: 2D modda fullscreen yıldız texture'ı
        set_default_camera();
        clear_background(BLACK);
        draw_texture_ex(
            &arka_plan_texture,
            0.0, 0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(screen_width(), screen_height())),
                ..Default::default()
            },
        );

        // 3D pipeline
        set_camera(&Camera3D {
            position: cam.konum.as_vec3(),
            target:   cam.hedef().as_vec3(),
            up:       Vec3::Y,
            fovy:     cam.fov as f32,
            ..Default::default()
        });

        for (i, cisim) in gezegenler.iter().enumerate() {
            cisim.ciz(&materyal, &textureler[i]);
        }

        next_frame().await
    }
}
