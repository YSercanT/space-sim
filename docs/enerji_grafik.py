"""Euler ve Velocity Verlet için göreli enerji hatası grafiği.

    cargo test --release -- --ignored enerji_csv   # target/enerji.csv üretir
    pip install matplotlib
    python docs/enerji_grafik.py                    # docs/enerji.png yazar
"""

import csv

import matplotlib.pyplot as plt

with open("target/enerji.csv") as f:
    satirlar = list(csv.DictReader(f))

gun = [int(r["gun"]) for r in satirlar]
euler = [float(r["euler"]) for r in satirlar]
verlet = [float(r["verlet"]) for r in satirlar]

fig, ax = plt.subplots(figsize=(7, 3.5), dpi=150)
ax.semilogy(gun, euler, label="Semi-implicit Euler", color="#d9480f", lw=1.6)
ax.semilogy(gun, verlet, label="Velocity Verlet", color="#1971c2", lw=1.6)
ax.set_xlabel("simulated days (dt = 600 s)")
ax.set_ylabel(r"$|\Delta E \,/\, E_0|$")
ax.set_xlim(0, gun[-1])
ax.grid(True, which="major", alpha=0.3)
ax.legend(loc="lower center", bbox_to_anchor=(0.5, 1.0), ncol=2, frameon=False)
fig.tight_layout()
fig.savefig("docs/enerji.png")
