"""target/enerji.csv -> docs/enerji.svg (log ölçekli |dE/E0| grafiği, bağımlılıksız).

Veri: cargo test --release -- --ignored enerji_csv
"""
import csv
import math

W, H = 640, 320
SOL, SAG, UST, ALT = 60, 20, 30, 45
Y_MIN, Y_MAX = -15, -7  # log10 aralığı

satirlar = list(csv.DictReader(open("target/enerji.csv")))
gun_max = int(satirlar[-1]["gun"])


def px(gun, deger):
    x = SOL + (W - SOL - SAG) * gun / gun_max
    lg = min(max(math.log10(max(deger, 1e-300)), Y_MIN), Y_MAX)
    y = UST + (H - UST - ALT) * (Y_MAX - lg) / (Y_MAX - Y_MIN)
    return f"{x:.1f},{y:.1f}"


svg = [
    f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {H}" font-family="sans-serif" font-size="12">',
    f'<rect width="{W}" height="{H}" fill="white"/>',
]
for e in range(Y_MIN, Y_MAX + 1):
    y = UST + (H - UST - ALT) * (Y_MAX - e) / (Y_MAX - Y_MIN)
    svg.append(f'<line x1="{SOL}" x2="{W - SAG}" y1="{y:.1f}" y2="{y:.1f}" stroke="#e5e5e5"/>')
    svg.append(f'<text x="{SOL - 6}" y="{y + 4:.1f}" text-anchor="end" fill="#555">1e{e}</text>')
for g in range(0, gun_max + 1, 60):
    x = SOL + (W - SOL - SAG) * g / gun_max
    svg.append(f'<text x="{x:.1f}" y="{H - ALT + 16}" text-anchor="middle" fill="#555">{g}</text>')
svg.append(f'<text x="{(SOL + W - SAG) / 2}" y="{H - 8}" text-anchor="middle" fill="#333">simulated days (dt = 600 s)</text>')
svg.append(f'<text x="{SOL}" y="16" fill="#333">relative energy error |ΔE / E₀|</text>')
for anahtar, renk, ad in [("euler", "#d9480f", "Semi-implicit Euler"), ("verlet", "#1971c2", "Velocity Verlet")]:
    noktalar = " ".join(px(int(r["gun"]), float(r[anahtar])) for r in satirlar)
    svg.append(f'<polyline points="{noktalar}" fill="none" stroke="{renk}" stroke-width="2"/>')
svg.append(f'<text x="{W - SAG - 8}" y="{UST + 40}" text-anchor="end" fill="#d9480f">Semi-implicit Euler</text>')
svg.append(f'<text x="{W - SAG - 8}" y="{H - ALT - 60}" text-anchor="end" fill="#1971c2">Velocity Verlet</text>')
svg.append("</svg>")
open("docs/enerji.svg", "w").write("\n".join(svg))
