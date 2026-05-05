

- **Gravitasyon fiziği** — her cisim diğer tüm cisimlere newtonun evrensel çekim yasasını uygular.
- **Alt-adım (sub-stepping) entegrasyon** — fizik hesabı render FPS'inden bağımsız, sabit zaman adımlarıyla çalışır
- **Serbest kamera** — yaw/pitch mouse kontrolü, WASD hareketi, scroll ile zoom, Shift ile hız artırma
- **Custom GLSL shader** — vertex ve fragment shader ile UV tabanlı gezegen dönüş animasyonu


## Gezegenler

Güneş, Merkür, Venüs, Dünya, Mars, Jüpiter, Satürn, Uranüs, Neptün

## Çalıştırma

```bash
cargo run
```

## Kamera Kontrolleri

| Tuş / Eylem | İşlev |
|---|---|
| Sol mouse sürükle | Bakış yönünü döndür |
| W / S | İleri / Geri |
| A / D | Sol / Sağ |
| Q / E | Aşağı / Yukarı |
| Scroll | Zoom |
| Shift | Hızlı hareket |

## Teknik Detaylar

- **Dil:** Rust
- **Grafik:** macroquad 0.4 (OpenGL ES 2.0)
- **Fizik:** Euler entegrasyonu, Δt = 600 saniye/adım
- **Shader:** GLSL ES 1.00 — `Model * Projection` MVP pipeline, UV kaydırma ile dönüş efekti
