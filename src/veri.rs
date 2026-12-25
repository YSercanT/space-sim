use macroquad::prelude::*;

pub struct GezegenVerisi {
    pub uzaklik: f64,
    pub hiz: f64,
    pub egim: f64,
    pub kutle: f64,
    pub yaricap: f64,
    pub donus_acisi: f64,
    pub donus_hizi: f64,
}

// yaricap render birimi — Güneş en büyük, hiçbiri Merkür yörüngesinden (57.9) büyük olamaz
#[rustfmt::skip]
pub const GEZEGENLER: &[GezegenVerisi] = &[
    //          uzaklik       hiz       egim   kutle        yaricap  renk        acisi  hizi(rad/s)
    GezegenVerisi { uzaklik: 0.0,      hiz: 0.0,     egim: 0.00, kutle: 1.989e30, yaricap: 40.0,    donus_acisi: 0.0, donus_hizi:  2.865e-6 }, // Güneş    (en büyük)
    GezegenVerisi { uzaklik: 57.9e9,   hiz: 47400.0, egim: 7.00, kutle: 3.30e23,  yaricap: 3.0,      donus_acisi: 0.0, donus_hizi:  1.240e-6 }, // Merkür   (en küçük)
    GezegenVerisi { uzaklik: 108.2e9,  hiz: 35000.0, egim: 3.39, kutle: 4.87e24,  yaricap: 5.0,    donus_acisi: 0.0, donus_hizi: -2.992e-7 }, // Venüs
    GezegenVerisi { uzaklik: 149.6e9,  hiz: 29800.0, egim: 0.00, kutle: 5.97e24,  yaricap: 5.0,       donus_acisi: 0.0, donus_hizi:  7.292e-5 }, // Dünya
    GezegenVerisi { uzaklik: 227.9e9,  hiz: 24100.0, egim: 1.85, kutle: 6.39e23,  yaricap: 4.0,        donus_acisi: 0.0, donus_hizi:  7.088e-5 }, // Mars
    GezegenVerisi { uzaklik: 778.6e9,  hiz: 13100.0, egim: 1.30, kutle: 1.898e27, yaricap: 25.0,  donus_acisi: 0.0, donus_hizi:  1.759e-4 }, // Jüpiter  (2. büyük)
    GezegenVerisi { uzaklik: 1.433e12, hiz: 9700.0,  egim: 2.49, kutle: 5.68e26,  yaricap: 20.0,      donus_acisi: 0.0, donus_hizi:  1.638e-4 }, // Satürn   (3. büyük)
    GezegenVerisi { uzaklik: 2.872e12, hiz: 6800.0,  egim: 0.77, kutle: 8.68e25,  yaricap: 12.0,  donus_acisi: 0.0, donus_hizi: -1.012e-4 }, // Uranüs
    GezegenVerisi { uzaklik: 4.495e12, hiz: 5400.0,  egim: 1.77, kutle: 1.02e26,  yaricap: 11.0, donus_acisi: 0.0, donus_hizi:  1.083e-4 }, // Neptün
];
