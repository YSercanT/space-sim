use macroquad::prelude::*;

mod fizik;
mod gezegen;
mod kamera;
mod sabitler;
mod shader;
mod veri;

use kamera::Camera;
use sabitler::ZAMAN_ADIMI;

#[macroquad::main("N-Body Uzay Simülasyonu")]
async fn main() {
    let mut gezegenler = fizik::gunes_sistemi();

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
    let arka_plan_texture = load_texture("assets/2k_stars.png").await.unwrap();

    let mut birikmis_zaman = 0.0_f64;
    let hassas_dt = 600.0_f64;
    let mut ivmeler = vec![DVec3::ZERO; gezegenler.len()];
    fizik::ivmeleri_hesapla(&gezegenler, &mut ivmeler);
    let ilk_enerji = fizik::toplam_enerji(&gezegenler);
    let mut sim_zamani = 0.0_f64;

    loop {
        birikmis_zaman += get_frame_time().min(0.1) as f64 * ZAMAN_ADIMI;

        while birikmis_zaman >= hassas_dt {
            fizik::verlet_adimi(&mut gezegenler, &mut ivmeler, hassas_dt);
            for cisim in gezegenler.iter_mut() {
                cisim.donus_acisi += cisim.donus_hizi * hassas_dt;
            }

            birikmis_zaman -= hassas_dt;
            sim_zamani += hassas_dt;
        }

        cam.guncelle();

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

        // Bilgi satırı: geçen simülasyon süresi ve göreli enerji sapması
        set_default_camera();
        let sapma = (fizik::toplam_enerji(&gezegenler) - ilk_enerji) / ilk_enerji.abs();
        let bilgi = format!(
            "t = {:.0} gun   dE/E0 = {:+.2e}",
            sim_zamani / 86400.0,
            sapma
        );
        draw_text(&bilgi, 10.0, 24.0, 22.0, WHITE);

        next_frame().await
    }
}
