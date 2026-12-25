use macroquad::prelude::*;
use std::f64::consts::PI;

pub struct Camera {
    pub konum: DVec3,
    pub yaw: f64,   // yatay bakış açısı (radyan)
    pub pitch: f64, // dikey bakış açısı (radyan)
    pub fov: f64,
    pub hiz: f64, // hareket hızı (render birimi/frame)
    onceki_mouse: (f32, f32),
}

impl Camera {
    pub fn yeni(konum: DVec3) -> Self {
        Camera {
            konum,
            yaw: -PI / 2.0, // -Z yönüne bak (güneş sistemi XY düzleminde)
            pitch: 0.0,
            fov: 60.0_f64.to_radians(),
            hiz: 5.0,
            onceki_mouse: mouse_position(),
        }
    }

    // Kameranın baktığı yön
    pub fn bak_yonu(&self) -> DVec3 {
        DVec3::new(
            self.pitch.cos() * self.yaw.cos(),
            self.pitch.sin(),
            self.pitch.cos() * self.yaw.sin(),
        )
        .normalize()
    }

    // Kameranın sağ yönü (Y eksenine dik)
    fn sag(&self) -> DVec3 {
        self.bak_yonu().cross(DVec3::Y).normalize()
    }

    /// `fare`: fare girdisi kameraya ait mi (arayüzün üstünde değilse), `klavye`: tuşlar kameraya ait mi.
    pub fn guncelle(&mut self, fare: bool, klavye: bool) {
        let simdi_mouse = mouse_position();
        let mouse_dx = simdi_mouse.0 - self.onceki_mouse.0;
        let mouse_dy = simdi_mouse.1 - self.onceki_mouse.1;
        self.onceki_mouse = simdi_mouse;

        // Sol mouse basılıysa bakış yönünü döndür
        if fare && is_mouse_button_down(MouseButton::Left) {
            let hassasiyet = 0.005_f64;
            self.yaw += mouse_dx as f64 * hassasiyet;
            self.pitch -= mouse_dy as f64 * hassasiyet;
            self.pitch = self.pitch.clamp(-PI / 2.0 + 0.01, PI / 2.0 - 0.01);
        }

        // Scroll → bakış yönünde ilerle/geri git. Adım, Güneş'e uzaklığın %10'u:
        // her ölçekte aynı his verir. Tarayıcı tekerlek değerini çok büyük gönderdiği için
        // yalnızca yönü (işareti) kullanılır.
        let (_sx, scroll_y) = mouse_wheel();
        if fare && scroll_y != 0.0 {
            let adim = (self.konum.length() * 0.1).max(2.0);
            self.konum += self.bak_yonu() * (scroll_y.signum() as f64 * adim);
        }

        if !klavye {
            return;
        }
        // WASD + yön tuşları → hareket
        let ileri = self.bak_yonu();
        let sag = self.sag();
        let yukari = DVec3::Y;

        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
            self.konum += ileri * self.hiz;
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            self.konum -= ileri * self.hiz;
        }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            self.konum += sag * self.hiz;
        }
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            self.konum -= sag * self.hiz;
        }
        if is_key_down(KeyCode::E) {
            self.konum += yukari * self.hiz;
        }
        if is_key_down(KeyCode::Q) {
            self.konum -= yukari * self.hiz;
        }

        // Shift basılıysa hızı artır
        if is_key_down(KeyCode::LeftShift) {
            self.hiz = 50.0;
        } else {
            self.hiz = 5.0;
        }
    }

    pub fn hedef(&self) -> DVec3 {
        self.konum + self.bak_yonu()
    }
}
