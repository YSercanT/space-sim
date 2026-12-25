use crate::sabitler::*;
use macroquad::prelude::*;

pub struct Gezegen {
    pub konum: DVec3,
    pub hiz: DVec3,
    pub kutle: f64,
    pub yaricap: f64,
    pub donus_hizi: f64,
    pub donus_acisi: f64,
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
        let r = diger.konum - self.konum;
        let r2 = r.length_squared() + YUMUSATMA * YUMUSATMA;
        let inv_r = r2.sqrt().recip();
        G_SABITI * self.kutle * diger.kutle * inv_r * inv_r * inv_r * r
    }
}

/// Bir gezegenin etrafına düz, texture'lı bir halka çizer (texture'da u ekseni = yarıçap yönü).
/// `egim` radyan cinsinden halka düzleminin X ekseni etrafındaki eğimidir.
pub fn halka_ciz(gezegen: &Gezegen, ic: f32, dis: f32, egim: f32, texture: &Texture2D) {
    const DILIM: u16 = 96;
    let merkez = (gezegen.konum / MESAFE_OLCEGI).as_vec3();
    let donus = Quat::from_rotation_x(egim);
    let mut vertices = Vec::with_capacity(2 * (DILIM as usize + 1));
    let mut indices = Vec::with_capacity(6 * DILIM as usize);
    for k in 0..=DILIM {
        let t = k as f32 / DILIM as f32;
        let (s, c) = (t * std::f32::consts::TAU).sin_cos();
        let yon = donus * vec3(c, 0.0, s);
        vertices.push(Vertex::new2(merkez + yon * ic, vec2(0.0, t), WHITE));
        vertices.push(Vertex::new2(merkez + yon * dis, vec2(1.0, t), WHITE));
        if k < DILIM {
            let i = 2 * k;
            indices.extend_from_slice(&[i, i + 1, i + 2, i + 1, i + 3, i + 2]);
        }
    }
    draw_mesh(&Mesh {
        vertices,
        indices,
        texture: Some(texture.clone()),
    });
}
