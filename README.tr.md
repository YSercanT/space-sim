# space-sim

[![CI](https://github.com/YSercanT/space-sim/actions/workflows/ci.yml/badge.svg)](https://github.com/YSercanT/space-sim/actions/workflows/ci.yml)

**Canlı demo: [ysercant.github.io/space-sim](https://ysercant.github.io/space-sim/)** (WebAssembly ile tarayıcıda çalışır)

[English](README.md)

Rust ve [macroquad](https://github.com/not-fl3/macroquad) ile yazılmış, gerçek zamanlı bir güneş sistemi N-body simülasyonu. Güneş ve sekiz gezegen Newton çekim yasasıyla birbirini etkiler. Hareket çift hassasiyette Velocity Verlet ile hesaplanır, 3D olarak texture'lı küreler, özel bir GLSL shader'ı ve yörünge izleriyle çizilir.

![demo](docs/demo.gif)

## Özellikler

- Tüm cisimler arasında tam ikili çekim (sabit yörünge ya da Kepler kısayolu yok)
- Velocity Verlet entegrasyonu, alt adımlarla kare hızından bağımsız
- Göreli enerji hatası ekranda canlı gösterilir, entegrasyonun doğruluğu çalışırken görülür
- Ayarlanabilir zaman hızı: gerçek saniyede 1 saatten 1 yıla kadar hazır kademeler ya da elle girilen herhangi bir değer (ör. `12 saat`, `45 gun`, `1.5 yil`)
- Her yönde 360° dönebilen serbest kamera (quaternion yönelim, gimbal kilidi yok), yörünge izleri, Satürn halkası, gezegen dönüşü için özel shader
- Aynı koddan native ve WebAssembly derlemesi

## Fizik

### Çekim

Her cisim çifti Newton'un evrensel çekim yasasına göre birbirini çeker:

$$\mathbf{F}_{ij} = G\,\frac{m_i m_j}{\left(|\mathbf{r}_{ij}|^2 + \varepsilon^2\right)^{3/2}}\,\mathbf{r}_{ij}$$

Kuvvet her çift için bir kez hesaplanır ve iki cisme zıt işaretle uygulanır (Newton'un 3. yasası). Çift başına tek bir karekök alınır.

**Yumuşatma (softening).** ε² terimi (ε = 10⁶ m), iki cisim çok yaklaştığında kuvvetin sonsuza gitmesini engeller. Hiçbir gezegen yarıçapına yaklaşmayacak kadar küçük olduğu için yörüngeleri değiştirmez, yalnızca r → 0'daki tekilliği kaldırır. Tanı amaçlı hesaplanan toplam enerji de aynı yumuşatmayı kullanır, böylece kuvvetlerle tutarlı kalır.

**Momentum.** Gezegenlerin başlangıç hızları duran bir Güneş'e göre verilmiştir, bu da tüm sistemin zamanla kaymasına yol açar. Başlangıçta Güneş'in hızı −Σ mᵢvᵢ / m☉ yapılır. Böylece toplam momentum sıfırlanır ve kütle merkezi yerinde kalır.

### Entegrasyon: neden Velocity Verlet

İlk sürüm yarı-örtük Euler kullanıyordu (önce hız, sonra konum güncellenir). Ucuzdur ama yalnızca birinci derecedendir. Velocity Verlet ikinci derecedendir, zamanda tersinirdir ve simplektiktir. Bu sayede uzun çalıştırmalarda enerji hatası büyümez, sınırlı kalıp salınır:

```
v += ½ a(t) dt
x += v dt
a(t+dt) = kuvvetler(x) / m
v += ½ a(t+dt) dt
```

Bir adımın sonunda hesaplanan ivmeler bir sonraki adımın başında yeniden kullanılır. Böylece her adım, Euler'de olduğu gibi tek bir kuvvet hesabına mal olur.

Fizik adımı en fazla 600 s'dir. Yavaş oynatma hızlarında küçülür (`min(600 s, hız / 120)`), böylece ekrandaki hareket akıcı kalır. Çok yüksek hızlarda (saniyede yaklaşık 4 yılın üstü) ise gerçek saniyede ~200.000 adımı aşmamak için adım büyür. 150 yıl/sn'de adım yaklaşık 6.6 saattir ve Merkür'e yörünge başına yine yüzlerce adım düşer (10 yılda göreli enerji hatası ~10⁻⁸; bu da bir testle doğrulanıyor). O anki adım ekranda gösterilir.

### Enerji hatası: Euler ve Verlet

Bir simüle yıl boyunca toplam enerjinin göreli hatası, iki yöntemde de aynı zaman adımıyla (dt = 600 s):

![enerji hatası](docs/enerji.png)

| Yöntem | 1 yılda en büyük \|ΔE/E₀\| |
|---|---|
| Yarı-örtük Euler | ~5 × 10⁻⁸ |
| Velocity Verlet | ~1 × 10⁻¹¹ |

İki yöntem de simplektik olduğu için burada hiçbiri sınırsız kaymaz. Ama Verlet'in hatası, adım başına ek maliyet olmadan yaklaşık bin kat daha küçüktür. Bu değerler test paketinden (`cargo test`) gelir. Testler toplam momentumun korunduğunu da doğrular. Grafiği yeniden üretmek için:

```bash
cargo test --release -- --ignored enerji_csv   # target/enerji.csv yazar
pip install matplotlib
python docs/enerji_grafik.py                    # docs/enerji.png yazar
```

### Karmaşıklık

Tüm çiftler üzerinden doğrudan toplam, adım başına O(n²) maliyetlidir (n(n−1)/2 çift etkileşimi). 9 cisimle bu 36 etkileşim eder, yani önemsizdir. Binlerce cisim için, uzaktaki cisimleri tek bir kütle gibi gruplayan bir Barnes–Hut ağacı maliyeti O(n log n)'e düşürür.

## Kontroller

| Girdi | İşlev |
|---|---|
| Sol mouse ile sürükle | Etrafa bak |
| W / S | İleri / geri |
| A / D | Sol / sağ |
| Q / E | Aşağı / yukarı |
| Scroll | Yaklaş / uzaklaş (her tıkta Güneş'e uzaklığın %10'u) |
| Shift | Hızlı hareket |
| Alttaki panel | Hazır hıza tıkla, duraklat ya da "elle gir..." ile hızı yaz |
| 1–9 | Zaman hızı: saniyede 1 saat, 6 saat, 1 gün, 3 gün, 1 hafta, 1 ay, 3 ay, 6 ay, 1 yıl |
| + / − | Sonraki / önceki hız |
| Enter | Hızı elle yaz, uygulamak için yine Enter (Esc iptal eder). Türkçe ya da İngilizce birim: `12 saat`, `45 gun`, `2 hafta`, `3 ay`, `1.5 yil`, `30 dk` (veya `12 hours`, `45 days`). Birim yazılmazsa gün sayılır. Aralık: saniyede 1 dakika ile 1000 yıl arası. |
| Boşluk | Duraklat / devam et |

Tarayıcıda klavyenin çalışması için önce canvas'a tıkla.

## Yerelde çalıştırma

### Native

```bash
cargo run --release
```

Linux'ta macroquad birkaç sistem kütüphanesi ister:

```bash
sudo apt-get install libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev
```

### Web

```bash
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown

mkdir -p dist
cp web/index.html web/mq_js_bundle.js dist/
cp target/wasm32-unknown-unknown/release/space_sim.wasm dist/
cp -r assets dist/
python3 -m http.server -d dist
```

Ardından tarayıcıda http://localhost:8000 adresini aç.

## Yayınlama

Canlı demo için web derlemesini elle yapmana gerek yok. `master`'a her push'ta GitHub Actions ([`.github/workflows/pages.yml`](.github/workflows/pages.yml)) WebAssembly sürümünü derler, `dist/` klasörünü hazırlar ve [ysercant.github.io/space-sim](https://ysercant.github.io/space-sim/) adresine yayınlar. Ayrı bir workflow ([`ci.yml`](.github/workflows/ci.yml)) her push ve pull request'te `cargo fmt`, `clippy` ve testleri çalıştırır.

## Proje yapısı

| Dosya | İçerik |
|---|---|
| `src/fizik.rs` | İvmeler, Verlet adımı, enerji ve momentum, testler |
| `src/gezegen.rs` | Cisim tipi, ikili kuvvet, küre ve halka çizimi |
| `src/veri.rs` | Güneş ve gezegenlerin başlangıç verileri |
| `src/kamera.rs` | Serbest kamera (quaternion yönelim) |
| `src/shader.rs` | Gezegen dönüşü için GLSL shader |
| `src/zaman.rs` | Zaman hızının okunması ve yazdırılması |
| `src/hiz_paneli.rs` | Ekrandaki zaman hızı paneli ve klavye kısayolları |
| `src/main.rs` | Ana döngü: girdi, alt adımlar, çizim |

## Teknolojiler

Rust 2024 · macroquad 0.4 (OpenGL / WebGL) · GLSL ES 1.00 · WebAssembly · GitHub Actions + Pages

Gezegen texture'ları: [Solar System Scope](https://www.solarsystemscope.com/textures/), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) lisanslı; bu proje için 2K'dan 1K'ya küçültüldü.
