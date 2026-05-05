use crate::sabitler::*;
use macroquad::prelude::*;
use std::collections::VecDeque;

pub struct Gezegen {
    pub konum:       DVec3,
    pub hiz:         DVec3,
    pub kutle:       f64,
    pub yaricap:     f64,
    pub donus_hizi:  f64,
    pub donus_acisi: f64,
    pub iz:          VecDeque<DVec3>,
}

impl Gezegen {
    pub fn ciz(&self, materyal: &Material, texture: &Texture2D) {
        let konum_render = (self.konum / MESAFE_OLCEGI).as_vec3();

        materyal.set_uniform("donus_acisi", self.donus_acisi as f32);
        gl_use_material(materyal);
        draw_sphere(konum_render, self.yaricap as f32, Some(texture), WHITE);
        gl_use_default_material();
    }

    pub fn kuvvet_hesapla(&self, diger: &Gezegen) -> DVec3 {
        let yon_mesafe = diger.konum - self.konum;
        let mesafe = yon_mesafe.length();
        if mesafe < 1e6 { return DVec3::ZERO; }
        let buyukluk = G_SABITI * self.kutle * diger.kutle / mesafe.powi(2);
        buyukluk * yon_mesafe.normalize()
    }

    pub fn hareket_et(&mut self, kuvvet: DVec3, dt: f64) {
        self.iz.push_back(self.konum);
        if self.iz.len() > 500 { self.iz.pop_front(); }
        let ivme = kuvvet / self.kutle;
        self.hiz += ivme * dt;
        self.konum += self.hiz * dt;
        self.donus_acisi += self.donus_hizi * dt;
    }
}
