#!/usr/bin/env python3
"""Draws the Folio icon: two bands that go through each other, each with a head, on a white tile.

Writes src-tauri/icons/icon.svg (the source for everything else) and the sizes that are needed as pictures.
Needs rsvg-convert (librsvg) and Pillow. The numbers are pixels of the first drawing, seen from its middle.
"""
import io
import math
import os
import subprocess
from PIL import Image

ICONS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "src-tauri", "icons")
DARK, CORAL = "#661a36", "#ff8765"

OUT, IN = 204.6, 117.1          # the ring: outer and inner radius
X = 115.0                       # its middle is so far to the right; the other ring is the same, turned by half a turn
END = (-59.0, -56.0)            # where the band ends in a half circle
HEAD = (171.7, -47.3, 49.5)     # x, y, radius
SHOULDER = (-49.1, 61.9, 41.7)  # what is seen of the one behind
GAP = 17.7                      # between the two colors


def meet(a, b):
    """The two points where two circles (x, y, radius) meet."""
    d = math.dist(a[:2], b[:2])
    k = (a[2] ** 2 - b[2] ** 2 + d * d) / (2 * d)
    h = math.sqrt(a[2] ** 2 - k * k)
    ux, uy = (b[0] - a[0]) / d, (b[1] - a[1]) / d
    return [(a[0] + k * ux - s * h * uy, a[1] + k * uy + s * h * ux) for s in (1, -1)]


def cut(c, p, u):
    """The two points where a line (point, direction) goes through a circle."""
    wx, wy = p[0] - c[0], p[1] - c[1]
    b = wx * u[0] + wy * u[1]
    r = math.sqrt(b * b - (wx * wx + wy * wy - c[2] ** 2))
    return [(p[0] + s * u[0], p[1] + s * u[1]) for s in (-b - r, -b + r)]


def paths():
    mid, half = (OUT + IN) / 2, (OUT - IN) / 2
    # from the end of the band to where it touches the middle of the ring
    dx, dy = END[0] - X, END[1]
    t = math.atan2(dy, dx) + math.acos(mid / math.hypot(dx, dy))
    n, u = (math.cos(t), math.sin(t)), (-math.sin(t), math.cos(t))
    at = lambda r, c=X, s=1: (c + s * r * n[0], s * r * n[1])   # on the ring where the band begins (s = -1: of the other one)
    p = lambda q: f"{q[0]:.2f} {q[1]:.2f}"
    arc = lambda r, big, way, q: f"A{r:.2f} {r:.2f} 0 {big} {way} {p(q)}"
    low = lambda pts: max(pts, key=lambda q: q[1])
    # the other band passes in front of the lower end of the ring
    edge, inner = OUT + GAP, IN - GAP
    tip = low(meet((X, 0, OUT), (-X, 0, edge)))
    corner = min(cut((X, 0, IN), at(edge, -X, -1), u), key=lambda q: math.dist(q, tip))
    h = sorted(meet((X, 0, IN), HEAD), key=lambda q: q[1])
    band = "M" + p((END[0] + half * n[0], END[1] + half * n[1])) + "L" + p(at(OUT)) + arc(OUT, 1, 1, tip) + arc(edge, 0, 0, at(edge, -X, -1)) + "L" + p(corner) \
        + arc(IN, 0, 0, h[1]) + arc(HEAD[2], 1, 1, h[0]) + arc(IN, 0, 0, at(IN)) + "L" + p((END[0] - half * n[0], END[1] - half * n[1])) + arc(half, 0, 1, (END[0] + half * n[0], END[1] + half * n[1])) + "Z"
    a = low(meet(SHOULDER, (-X, 0, inner)))
    b = max(cut(SHOULDER, at(inner, -X, -1), u), key=lambda q: q[0])
    turn = (math.atan2(b[1] - SHOULDER[1], b[0] - SHOULDER[0]) - math.atan2(a[1] - SHOULDER[1], a[0] - SHOULDER[0])) % (2 * math.pi)
    shoulder = "M" + p(a) + arc(SHOULDER[2], int(turn > math.pi), 1, b) + "L" + p(at(inner, -X, -1)) + arc(inner, 0, 1, a) + "Z"
    return band + shoulder


def svg(tile=448, wide=0.77):
    d, k, o = paths(), tile * wide / (2 * (X + OUT)), (512 - tile) / 2
    return f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512">
  <rect x="{o + 1:g}" y="{o + 1:g}" width="{tile - 2:g}" height="{tile - 2:g}" rx="{tile * .225:g}" fill="#fff" stroke="#000" stroke-opacity=".1" stroke-width="2"/>
  <g transform="translate(256 256) scale({k:.4f})">
    <path fill="{CORAL}" d="{d}"/>
    <path fill="{DARK}" transform="rotate(180)" d="{d}"/>
  </g>
</svg>
'''


def picture(text, px):
    png = subprocess.run(["rsvg-convert", "-w", str(px), "-h", str(px)], input=text.encode(), stdout=subprocess.PIPE, check=True).stdout
    return Image.open(io.BytesIO(png)).convert("RGBA")


if __name__ == "__main__":
    os.makedirs(ICONS, exist_ok=True)
    normal, small = svg(), svg(tile=496, wide=0.84)   # small ones use all the room there is
    with open(os.path.join(ICONS, "icon.svg"), "w") as f:
        f.write(normal)
    with open(os.path.join(ICONS, "small.svg"), "w") as f:
        f.write(small)
    for name, px in (("icon.png", 512), ("128x128@2x.png", 256), ("128x128.png", 128)):
        picture(normal, px).save(os.path.join(ICONS, name), optimize=True)
    picture(small, 32).save(os.path.join(ICONS, "32x32.png"), optimize=True)
    sizes = [picture(small if px < 64 else normal, px) for px in (256, 128, 64, 48, 32, 16)]
    sizes[0].save(os.path.join(ICONS, "icon.ico"), append_images=sizes[1:], sizes=[i.size for i in sizes])
    print("icons written")
