//! Ekranın altındaki zaman hızı paneli: hazır hız düğmeleri, duraklat ve elle giriş kutusu.
//! Aynı işlemler klavyeden de yapılabilir (1-9, +/-, Enter, boşluk).

use crate::sabitler::HIZLAR;
use crate::zaman;
use macroquad::prelude::*;

const ETIKETLER: [&str; 9] = [
    "1 saat", "6 saat", "1 gun", "3 gun", "1 hafta", "1 ay", "3 ay", "6 ay", "1 yil",
];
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
const YAZI: u16 = 18;
const YUKSEKLIK: f32 = 28.0;
const BOSLUK: f32 = 6.0;
const KENAR: f32 = 10.0;

#[derive(Clone, Copy, PartialEq)]
enum Dugme {
    Duraklat,
    Hiz(usize),
    Elle,
    Uygula,
}

pub struct HizPaneli {
    /// Elle giriş kutusu açıksa içindeki metin
    girdi: Option<String>,
    hatali: bool,
}

impl HizPaneli {
    pub fn yeni() -> Self {
        HizPaneli {
            girdi: None,
            hatali: false,
        }
    }

    /// Giriş kutusu açıkken klavye kameraya gitmemeli.
    pub fn yaziliyor(&self) -> bool {
        self.girdi.is_some()
    }

    /// Fare panelin (veya giriş kutusunun) üstünde mi? Öyleyse kamera fareyi kullanmamalı.
    pub fn fare_ustunde(&self) -> bool {
        let (x, y) = mouse_position();
        let fare = vec2(x, y);
        self.duzen().iter().any(|(r, _)| r.contains(fare))
            || self.kutu().is_some_and(|r| r.contains(fare))
    }

    /// Klavye ve fare girdisini işler, hızı ve duraklatma durumunu günceller.
    pub fn guncelle(&mut self, hiz: &mut f64, duraklatildi: &mut bool) {
        let enter = is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter);
        let mut tiklanan = None;
        if is_mouse_button_pressed(MouseButton::Left) {
            let (x, y) = mouse_position();
            tiklanan = self
                .duzen()
                .into_iter()
                .find(|(r, _)| r.contains(vec2(x, y)))
                .map(|(_, d)| d);
        }

        if let Some(metin) = self.girdi.as_mut() {
            while let Some(c) = get_char_pressed() {
                if !c.is_control() && metin.chars().count() < 16 {
                    metin.push(c);
                    self.hatali = false;
                }
            }
            if is_key_pressed(KeyCode::Backspace) {
                metin.pop();
                self.hatali = false;
            }
            if is_key_pressed(KeyCode::Escape) || tiklanan == Some(Dugme::Elle) {
                self.girdi = None;
                return;
            }
            if enter || tiklanan == Some(Dugme::Uygula) {
                match zaman::coz(metin) {
                    Some(s) => {
                        *hiz = s;
                        self.girdi = None;
                    }
                    None => self.hatali = true,
                }
                return;
            }
        } else {
            while get_char_pressed().is_some() {}
            if enter || tiklanan == Some(Dugme::Elle) {
                self.girdi = Some(String::new());
                self.hatali = false;
                return;
            }
            if let Some(i) = SAYI_TUSLARI.iter().position(|&t| is_key_pressed(t)) {
                *hiz = HIZLAR[i];
            }
            if is_key_pressed(KeyCode::Equal) || is_key_pressed(KeyCode::KpAdd) {
                *hiz = *HIZLAR.iter().find(|&&h| h > *hiz * 1.001).unwrap_or(hiz);
            }
            if is_key_pressed(KeyCode::Minus) || is_key_pressed(KeyCode::KpSubtract) {
                *hiz = *HIZLAR
                    .iter()
                    .rev()
                    .find(|&&h| h < *hiz * 0.999)
                    .unwrap_or(hiz);
            }
            if is_key_pressed(KeyCode::Space) {
                *duraklatildi = !*duraklatildi;
            }
        }

        match tiklanan {
            Some(Dugme::Hiz(i)) => *hiz = HIZLAR[i],
            Some(Dugme::Duraklat) => *duraklatildi = !*duraklatildi,
            _ => {}
        }
    }

    /// Paneli 2D olarak çizer (set_default_camera sonrası çağrılmalı).
    pub fn ciz(&self, hiz: f64, duraklatildi: bool) {
        let (x, y) = mouse_position();
        let fare = vec2(x, y);
        for (r, d) in self.duzen() {
            let secili = match d {
                Dugme::Hiz(i) => (HIZLAR[i] / hiz - 1.0).abs() < 1e-6,
                Dugme::Duraklat => duraklatildi,
                Dugme::Elle => self.girdi.is_some(),
                Dugme::Uygula => false,
            };
            let zemin = if secili {
                Color::new(0.25, 0.5, 0.9, 0.9)
            } else if r.contains(fare) {
                Color::new(1.0, 1.0, 1.0, 0.25)
            } else {
                Color::new(0.0, 0.0, 0.0, 0.55)
            };
            draw_rectangle(r.x, r.y, r.w, r.h, zemin);
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, Color::new(1.0, 1.0, 1.0, 0.35));
            let etiket = Self::etiket(d, duraklatildi);
            let olcu = measure_text(etiket, None, YAZI, 1.0);
            draw_text(
                etiket,
                r.x + (r.w - olcu.width) / 2.0,
                r.y + (r.h + olcu.offset_y) / 2.0 - 1.0,
                YAZI as f32,
                WHITE,
            );
        }

        if let (Some(kutu), Some(metin)) = (self.kutu(), &self.girdi) {
            draw_rectangle(
                kutu.x,
                kutu.y,
                kutu.w,
                kutu.h,
                Color::new(0.0, 0.0, 0.0, 0.8),
            );
            let cerceve = if self.hatali { RED } else { YELLOW };
            draw_rectangle_lines(kutu.x, kutu.y, kutu.w, kutu.h, 2.0, cerceve);
            let imlec = if (get_time() * 2.0) as i64 % 2 == 0 {
                "_"
            } else {
                " "
            };
            let satir = format!("gercek 1 sn'de: {metin}{imlec}");
            draw_text(&satir, kutu.x + 10.0, kutu.y + 20.0, YAZI as f32, WHITE);
            let ipucu = if self.hatali {
                "anlasilamadi - ornek: 12 saat, 45 gun, 1.5 yil, 3 months"
            } else {
                "ornek: 12 saat, 45 gun, 1.5 yil, 3 months   (Enter / Esc)"
            };
            draw_text(
                ipucu,
                kutu.x + 10.0,
                kutu.y + 40.0,
                16.0,
                Color::new(1.0, 1.0, 1.0, 0.7),
            );
        }
    }

    fn etiket(d: Dugme, duraklatildi: bool) -> &'static str {
        match d {
            Dugme::Duraklat if duraklatildi => "devam",
            Dugme::Duraklat => "duraklat",
            Dugme::Hiz(i) => ETIKETLER[i],
            Dugme::Elle => "elle gir...",
            Dugme::Uygula => "uygula",
        }
    }

    /// Düğmelerin ekrandaki yerleri: alt kenarda tek satır, giriş kutusu açıksa yanında "uygula".
    fn duzen(&self) -> Vec<(Rect, Dugme)> {
        let mut dugmeler = vec![Dugme::Duraklat];
        dugmeler.extend((0..HIZLAR.len()).map(Dugme::Hiz));
        dugmeler.push(Dugme::Elle);

        let y = screen_height() - KENAR - YUKSEKLIK;
        let mut x = KENAR;
        let mut sonuc = Vec::with_capacity(dugmeler.len() + 1);
        for d in dugmeler {
            let w = measure_text(Self::etiket(d, false), None, YAZI, 1.0).width + 16.0;
            sonuc.push((Rect::new(x, y, w, YUKSEKLIK), d));
            x += w + BOSLUK;
        }
        if let Some(kutu) = self.kutu() {
            let w = measure_text("uygula", None, YAZI, 1.0).width + 16.0;
            sonuc.push((
                Rect::new(kutu.right() + BOSLUK, kutu.y + 10.0, w, YUKSEKLIK),
                Dugme::Uygula,
            ));
        }
        sonuc
    }

    /// Elle giriş kutusunun yeri (düğme satırının hemen üstü).
    fn kutu(&self) -> Option<Rect> {
        self.girdi.as_ref()?;
        let y = screen_height() - KENAR - YUKSEKLIK - BOSLUK - 48.0;
        Some(Rect::new(KENAR, y, 470.0, 48.0))
    }
}
