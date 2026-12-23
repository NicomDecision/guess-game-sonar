#!/usr/bin/env python3
import math
import os
import random
import shutil
import subprocess
from pathlib import Path

root = Path(__file__).resolve().parent.parent
assets = root / "crates/skyshield-components/assets/neboshchyt"
pixel = assets / "fonts/NeboshchytPixel-Regular.ttf"
mono = root / "crates/skyshield-mobile/assets/fonts/DejaVuSansMono.ttf"
mono_bold = root / "crates/skyshield-mobile/assets/fonts/DejaVuSansMono-Bold.ttf"
sprite = assets / "sprites"
out = root / "docs/media"
work = Path(os.environ.get("TMPDIR", "/tmp")) / f"skyshield-banners-{os.getpid()}"
work.mkdir(parents=True, exist_ok=True)

COPY = {
    "en": {
        "brand": "SKY SHIELD",
        "mission": "MISSION: NIGHT WATCH",
        "subtitle": "Track targets · Narrow the range",
        "platforms": "ANDROID · iOS · DESKTOP · CLI",
    },
    "uk": {
        "brand": "НЕБОЩИТ",
        "mission": "МІСІЯ: НІЧНА ВАРТА",
        "subtitle": "Знаходьте цілі · Звужуйте діапазон",
        "platforms": "ANDROID · iOS · DESKTOP · CLI",
    },
}


def run(args):
    subprocess.run([str(a) for a in args], check=True)


def make_label(name, text, font, size, fill, kern=0):
    path = work / f"{name}.png"
    run(
        [
            "magick",
            "-background",
            "none",
            "-font",
            font,
            "-fill",
            fill,
            "-pointsize",
            size,
            "-kerning",
            kern,
            f"label:{text}",
            path,
        ]
    )
    return path


def label_size(path):
    w, h = subprocess.check_output(
        ["magick", "identify", "-format", "%w %h", str(path)], text=True
    ).split()
    return int(w), int(h)


def make_glow(name, text, font, size, fill, kern, blur):
    raw = make_label(f"{name}-raw", text, font, size, fill, kern)
    glow = work / f"{name}.png"
    run(["magick", raw, "-blur", f"0x{blur}", glow])
    return glow


def prepare_sprite(name, size, opacity):
    dst = work / f"{name}-{size}-{opacity}.png"
    run(
        [
            "magick",
            sprite / name,
            "-resize",
            f"{size}x{size}",
            "-channel",
            "A",
            "-evaluate",
            "multiply",
            opacity,
            "+channel",
            dst,
        ]
    )
    return dst


def polar(cx, cy, r, deg):
    a = math.radians(deg)
    return (cx + r * math.sin(a), cy - r * math.cos(a))


def skyline_svg(w, h, seed):
    rng = random.Random(seed)
    parts = []

    x = -20
    while x < w:
        bw = rng.randint(28, 72)
        bh = rng.randint(18, 74)
        parts.append(
            f'<rect x="{x}" y="{h - bh}" width="{bw}" height="{bh}" fill="#0A1B27"/>'
        )
        x += bw + rng.randint(-2, 8)

    x = -24
    while x < w:
        bw = rng.randint(30, 76)
        bh = rng.randint(34, 132)
        if rng.random() < 0.10:
            bh = rng.randint(138, 166)
        top = h - bh
        parts.append(
            f'<rect x="{x}" y="{top}" width="{bw}" height="{bh}" fill="#0E2533"/>'
        )
        parts.append(
            f'<rect x="{x}" y="{top}" width="{bw}" height="2" fill="#1B4254" opacity="0.7"/>'
        )

        cols = max(1, bw // 13)
        rows = max(1, bh // 15)
        for r in range(rows):
            for c in range(cols):
                if rng.random() < 0.10:
                    wx = x + 6 + c * ((bw - 14) / cols)
                    wy = top + 9 + r * 15
                    if wy + 5 < h - 3:
                        color = "#F5BC64" if rng.random() < 0.74 else "#49D9D1"
                        op = rng.uniform(0.55, 0.95)
                        parts.append(
                            f'<rect x="{wx:.1f}" y="{wy}" width="3.5" height="4.5" '
                            f'fill="{color}" opacity="{op:.2f}"/>'
                        )

        if rng.random() < 0.2:
            ax = x + bw * rng.uniform(0.2, 0.8)
            ah = rng.randint(8, 22)
            parts.append(
                f'<path d="M{ax:.1f} {top} V{top - ah}" stroke="#163747" stroke-width="1.2"/>'
            )
            parts.append(
                f'<circle cx="{ax:.1f}" cy="{top - ah}" r="1.6" fill="#F5BC64" opacity="0.8"/>'
            )

        x += bw + rng.randint(0, 7)

    return "\n".join(parts)


def beams_svg(w, h):
    specs = [
        (w * 0.14, -w * 0.24, w * 0.14),
        (w * 0.42, -w * 0.10, w * 0.10),
        (w * 0.62, w * 0.16, w * 0.11),
    ]
    parts = []
    for x, off, spread in specs:
        top_y = h * 0.26
        parts.append(
            f'<path d="M{x - 22:.0f} {h} L{x + 22:.0f} {h} '
            f'L{x + off + spread:.0f} {top_y:.0f} L{x + off - spread:.0f} {top_y:.0f} Z" '
            f'fill="#6FE3E0" opacity="0.065"/>'
        )
    return "\n".join(parts)


def ornaments_svg(box, crosshairs, dashes):
    x1, y1, x2, y2 = box
    L = 36
    S = 14
    parts = [
        '<g fill="none" stroke="#49D9D1" stroke-linecap="square">',
        f'<path d="M{x1} {y1 + L} V{y1} H{x1 + L}" stroke-width="2" stroke-opacity="0.5"/>',
        f'<path d="M{x2} {y1 + L} V{y1} H{x2 - L}" stroke-width="2" stroke-opacity="0.4"/>',
        f'<path d="M{x1} {y2 - L} V{y2} H{x1 + L}" stroke-width="2" stroke-opacity="0.5"/>',
        f'<path d="M{x2} {y2 - L} V{y2} H{x2 - L}" stroke-width="2" stroke-opacity="0.4"/>',
        f'<path d="M{x1 + 10} {y1 + S + 14} V{y1 + 10} H{x1 + S + 14}" stroke-width="1.3" stroke-opacity="0.3"/>',
        f'<path d="M{x2 - 10} {y1 + S + 14} V{y1 + 10} H{x2 - S - 14}" stroke-width="1.3" stroke-opacity="0.25"/>',
        f'<path d="M{x1 + 10} {y2 - S - 14} V{y2 - 10} H{x1 + S + 14}" stroke-width="1.3" stroke-opacity="0.3"/>',
        "</g>",
    ]
    for d in dashes:
        parts.append(
            f'<line x1="{d[0]}" y1="{d[1]}" x2="{d[2]}" y2="{d[3]}" '
            f'stroke="#49D9D1" stroke-opacity="0.3" stroke-width="1.5" stroke-dasharray="2 6"/>'
        )
    for cx, cy, r in crosshairs:
        parts.extend(
            [
                f'<g stroke="#49D9D1" stroke-opacity="0.35" stroke-width="1.5" fill="none">',
                f'<circle cx="{cx}" cy="{cy}" r="{r * 0.55:.1f}"/>',
                f'<path d="M{cx - r} {cy} H{cx - r * 0.45:.1f} M{cx + r * 0.45:.1f} {cy} H{cx + r} '
                f'M{cx} {cy - r} V{cy - r * 0.45:.1f} M{cx} {cy + r * 0.45:.1f} V{cy + r}"/>',
                "</g>",
            ]
        )
    return "\n".join(parts)


def radar_svg(cx, cy, R, locked, locked_half, ring_out):
    parts = [
        "<defs>",
        f'<radialGradient id="beam" cx="{cx}" cy="{cy}" r="{R}" gradientUnits="userSpaceOnUse">',
        '<stop offset="0" stop-color="#8FFFF4" stop-opacity="0.4"/>',
        '<stop offset="0.55" stop-color="#49D9D1" stop-opacity="0.17"/>',
        '<stop offset="1" stop-color="#49D9D1" stop-opacity="0.06"/>',
        "</radialGradient>",
        "</defs>",
        f'<circle cx="{cx}" cy="{cy}" r="{R}" fill="none" stroke="#49D9D1" stroke-width="28" opacity="0.05"/>',
        f'<circle cx="{cx}" cy="{cy}" r="{R}" fill="none" stroke="#49D9D1" stroke-width="14" opacity="0.09"/>',
        f'<circle cx="{cx}" cy="{cy}" r="{ring_out}" fill="none" stroke="#49D9D1" stroke-width="1.5" stroke-opacity="0.18" stroke-dasharray="3 8"/>',
    ]

    for a in range(0, 360, 30):
        p1 = polar(cx, cy, R * 0.16, a)
        p2 = polar(cx, cy, R - 2, a)
        parts.append(
            f'<path d="M{p1[0]:.1f} {p1[1]:.1f} L{p2[0]:.1f} {p2[1]:.1f}" '
            f'stroke="#416475" stroke-opacity="0.45" stroke-width="1.2"/>'
        )

    for factor in (0.42, 0.72):
        parts.append(
            f'<circle cx="{cx}" cy="{cy}" r="{R * factor:.1f}" fill="none" '
            f'stroke="#416475" stroke-opacity="0.55" stroke-width="1.2" stroke-dasharray="4 9"/>'
        )

    p1 = polar(cx, cy, R, -46)
    p2 = polar(cx, cy, R, -8)
    parts.append(
        f'<path d="M{cx} {cy} L{p1[0]:.1f} {p1[1]:.1f} '
        f'A{R} {R} 0 0 1 {p2[0]:.1f} {p2[1]:.1f} Z" fill="url(#beam)"/>'
    )
    lead = polar(cx, cy, R, -46)
    parts.append(
        f'<path d="M{cx} {cy} L{lead[0]:.1f} {lead[1]:.1f}" '
        f'stroke="#92fff0" stroke-width="8" stroke-opacity="0.16"/>'
    )
    parts.append(
        f'<path d="M{cx} {cy} L{lead[0]:.1f} {lead[1]:.1f}" '
        f'stroke="#92fff0" stroke-width="3" stroke-opacity="0.85"/>'
    )

    for a in range(0, 360, 5):
        major = a % 30 == 0
        length = 15 if major else 7
        p1 = polar(cx, cy, R, a)
        p2 = polar(cx, cy, R - length, a)
        if major:
            parts.append(
                f'<path d="M{p1[0]:.1f} {p1[1]:.1f} L{p2[0]:.1f} {p2[1]:.1f}" '
                f'stroke="#B8FFF6" stroke-width="2.5" stroke-opacity="0.95"/>'
            )
        else:
            parts.append(
                f'<path d="M{p1[0]:.1f} {p1[1]:.1f} L{p2[0]:.1f} {p2[1]:.1f}" '
                f'stroke="#7FE8E0" stroke-width="1.2" stroke-opacity="0.65"/>'
            )

    parts.append(
        f'<circle cx="{cx}" cy="{cy}" r="{R}" fill="none" stroke="#49D9D1" stroke-width="4.5"/>'
    )
    parts.append(f'<circle cx="{cx}" cy="{cy}" r="16" fill="#49D9D1" opacity="0.25"/>')
    parts.append(f'<circle cx="{cx}" cy="{cy}" r="7" fill="#72fff0"/>')

    lx, ly = locked
    lh = locked_half
    arm = lh * 0.34
    bracket_paths = [
        f"M{lx - lh:.1f} {ly - lh + arm:.1f} V{ly - lh:.1f} H{lx - lh + arm:.1f}",
        f"M{lx + lh - arm:.1f} {ly - lh:.1f} H{lx + lh:.1f} V{ly - lh + arm:.1f}",
        f"M{lx - lh:.1f} {ly + lh - arm:.1f} V{ly + lh:.1f} H{lx - lh + arm:.1f}",
        f"M{lx + lh - arm:.1f} {ly + lh:.1f} H{lx + lh:.1f} V{ly + lh - arm:.1f}",
    ]
    for d in bracket_paths:
        parts.append(
            f'<path d="{d}" fill="none" stroke="#FFC65C" stroke-width="9" stroke-opacity="0.18" stroke-linecap="square"/>'
        )
    for d in bracket_paths:
        parts.append(
            f'<path d="{d}" fill="none" stroke="#FFC65C" stroke-width="3.5" stroke-linecap="square"/>'
        )

    sparks = [
        (lx + lh + 4, ly - lh + 2, lx + lh + 15, ly - lh - 7),
        (lx + lh + 10, ly - lh + 20, lx + lh + 21, ly - lh + 14),
        (lx + lh - 10, ly - lh - 4, lx + lh - 4, ly - lh - 14),
        (lx + lh + 2, ly - lh - 10, lx + lh + 7, ly - lh - 19),
    ]
    for x1, y1, x2, y2 in sparks:
        parts.append(
            f'<path d="M{x1:.1f} {y1:.1f} L{x2:.1f} {y2:.1f}" '
            f'stroke="#FFC65C" stroke-width="2.6" stroke-linecap="round" opacity="0.9"/>'
        )

    return "\n".join(parts)


def build_base(cfg):
    w, h = cfg["w"], cfg["h"]
    cx, cy, R = cfg["cx"], cfg["cy"], cfg["R"]
    box = cfg["box"]
    badge = cfg["badge"]
    locked = cfg["locked"]
    ring_out = R + cfg["ring_offset"]

    grid = cfg.get("grid", 64)
    parts = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">',
        "<defs>",
        '<linearGradient id="bg" x1="0" y1="0" x2="0" y2="1">',
        '<stop offset="0" stop-color="#0B1C2C"/>',
        '<stop offset="0.55" stop-color="#07131F"/>',
        '<stop offset="1" stop-color="#050D17"/>',
        "</linearGradient>",
        '<radialGradient id="vignette" cx="0.5" cy="0.48" r="0.75">',
        '<stop offset="0" stop-color="#000000" stop-opacity="0"/>',
        '<stop offset="0.62" stop-color="#000000" stop-opacity="0"/>',
        '<stop offset="1" stop-color="#02070C" stop-opacity="0.7"/>',
        "</radialGradient>",
        f'<radialGradient id="glow" cx="{cx}" cy="{cy}" r="{R * 2.2:.0f}" gradientUnits="userSpaceOnUse">',
        '<stop offset="0" stop-color="#49D9D1" stop-opacity="0.18"/>',
        '<stop offset="0.55" stop-color="#49D9D1" stop-opacity="0.05"/>',
        '<stop offset="1" stop-color="#49D9D1" stop-opacity="0"/>',
        "</radialGradient>",
        f'<pattern id="grid" width="{grid}" height="{grid}" patternUnits="userSpaceOnUse">',
        f'<path d="M{grid} 0H0V{grid}" fill="none" stroke="#21465A" stroke-opacity="0.3" stroke-width="1"/>',
        "</pattern>",
        "</defs>",
        f'<rect width="{w}" height="{h}" fill="url(#bg)"/>',
        f'<rect width="{w}" height="{h}" fill="url(#grid)"/>',
        f'<rect width="{w}" height="{h}" fill="url(#glow)"/>',
        f'<rect width="{w}" height="{h}" fill="url(#vignette)"/>',
    ]

    parts.append(beams_svg(w, h))
    parts.append(ornaments_svg(box, cfg["crosshairs"], cfg["dashes"]))

    bx1 = cfg["left_bracket_x"]
    bx2 = cfg["right_bracket_x"]
    bmy = cfg["bracket_y"]
    parts.extend(
        [
            '<g fill="#49D9D1">',
            f'<rect x="{bx1}" y="{bmy - 7}" width="28" height="5" rx="2.5"/>',
            f'<rect x="{bx1}" y="{bmy + 5}" width="28" height="5" rx="2.5"/>',
            f'<rect x="{bx2}" y="{bmy - 7}" width="28" height="5" rx="2.5"/>',
            f'<rect x="{bx2}" y="{bmy + 5}" width="28" height="5" rx="2.5"/>',
            "</g>",
        ]
    )

    bx, by, bw, bh = badge
    parts.extend(
        [
            f'<rect x="{bx:.0f}" y="{by:.0f}" width="{bw:.0f}" height="{bh:.0f}" rx="{cfg["badge_rx"]}" '
            f'fill="#0B2231" stroke="#49D9D1" stroke-width="7" stroke-opacity="0.14"/>',
            f'<rect x="{bx:.0f}" y="{by:.0f}" width="{bw:.0f}" height="{bh:.0f}" rx="{cfg["badge_rx"]}" '
            f'fill="#0B2231" fill-opacity="0.72" stroke="#49D9D1" stroke-width="2" stroke-opacity="0.95"/>',
            f'<path d="M{bx + 8:.0f} {by + 6:.0f} H{bx + 24:.0f} M{bx + bw - 24:.0f} {by + bh - 6:.0f} H{bx + bw - 8:.0f}" '
            f'stroke="#92fff0" stroke-width="2" stroke-opacity="0.7"/>',
        ]
    )

    parts.append(radar_svg(cx, cy, R, locked, cfg["locked_half"], ring_out))
    parts.append(skyline_svg(w, h, cfg["seed"]))
    parts.append("</svg>")
    return "\n".join(parts)


def render(cfg):
    lang = cfg["lang"]
    copy = COPY[lang]
    w, h = cfg["w"], cfg["h"]
    cx, cy, R = cfg["cx"], cfg["cy"], cfg["R"]
    tag = f"{cfg['kind']}-{lang}"

    brand_label = make_label(
        f"{tag}-brand", copy["brand"], pixel, cfg["brand_size"], "#F0F5F8"
    )
    brand_glow = make_glow(
        f"{tag}-brand-glow",
        copy["brand"],
        pixel,
        cfg["brand_size"],
        "#49D9D1",
        0,
        cfg["brand_glow_blur"],
    )
    brand_w, brand_h = label_size(brand_label)

    mission_label = make_label(
        f"{tag}-mission",
        copy["mission"],
        mono_bold,
        cfg["mission_size"],
        "#D6F6F8",
        cfg["mission_kern"],
    )
    mission_w, mission_h = label_size(mission_label)
    badge_h = cfg["badge_h"]
    badge_w = mission_w + cfg["badge_pad"]
    badge_x = cfg["text_x"]
    badge_y = cfg["badge_y"]
    cfg["badge"] = (badge_x, badge_y, badge_w, badge_h)

    subtitle_label = make_label(
        f"{tag}-subtitle",
        copy["subtitle"],
        mono,
        cfg["subtitle_size"],
        "#C7DAE3",
        cfg["subtitle_kern"],
    )
    platform_label = make_label(
        f"{tag}-platform",
        copy["platforms"],
        mono_bold,
        cfg["platform_size"],
        "#8FE9EF",
        cfg["platform_kern"],
    )

    compass_labels = []
    for deg in range(0, 360, 30):
        p = make_label(
            f"{tag}-deg-{deg}", str(deg), mono, cfg["compass_size"], "#9FC9D4", 0
        )
        compass_labels.append((p, deg))

    base_svg = work / f"{tag}-base.svg"
    base_png = work / f"{tag}-base.png"
    base_svg.write_text(build_base(cfg))
    run(["rsvg-convert", base_svg, "-o", base_png])

    layers = []
    layers.append((brand_glow, cfg["brand_x"], cfg["brand_y"]))
    layers.append((brand_label, cfg["brand_x"], cfg["brand_y"]))

    layers.append(
        (
            mission_label,
            badge_x + (badge_w - mission_w) / 2,
            badge_y + (badge_h - mission_h) / 2,
        )
    )
    layers.append((subtitle_label, cfg["text_x"], cfg["subtitle_y"]))
    layers.append((platform_label, cfg["text_x"], cfg["platform_y"]))

    for p, deg in compass_labels:
        lw, lh = label_size(p)
        lx, ly = polar(cx, cy, R + cfg["compass_offset"], deg)
        layers.append((p, lx - lw / 2, ly - lh / 2))

    for name, size, opacity, center in cfg["sprites"]:
        sp = prepare_sprite(name, size, opacity)
        layers.append((sp, center[0] - size / 2, center[1] - size / 2))

    out_path = out / cfg["out"]
    out_path.parent.mkdir(parents=True, exist_ok=True)
    cmd = ["magick", base_png]
    for path, x, y in layers:
        cmd.extend([path, "-geometry", f"+{x:.1f}+{y:.1f}", "-composite"])
    cmd.extend(["-alpha", "off", "-strip", out_path])
    run(cmd)


GITHUB_COMMON = {
    "kind": "github",
    "w": 1280,
    "h": 640,
    "cx": 950,
    "cy": 285,
    "R": 200,
    "ring_offset": 58,
    "compass_offset": 31,
    "compass_size": 17,
    "locked": (1045, 218),
    "locked_half": 50,
    "text_x": 111,
    "badge_y": 270,
    "badge_h": 56,
    "badge_pad": 56,
    "badge_rx": 12,
    "mission_size": 24,
    "mission_kern": 2,
    "subtitle_y": 350,
    "subtitle_size": 23,
    "subtitle_kern": 1,
    "platform_y": 404,
    "platform_size": 17,
    "platform_kern": 3,
    "brand_glow_blur": 8,
    "brand_x": 106,
    "left_bracket_x": 68,
    "bracket_y": 190,
    "seed": 11,
    "box": (58, 118, 690, 474),
    "crosshairs": [(430, 104, 9), (662, 444, 8)],
    "dashes": [(122, 118, 230, 118), (122, 474, 214, 474), (520, 118, 640, 118)],
    "sprites": [
        ("target_dim_01.png", 70, "0.75", (846, 225)),
        ("target_dim_02.png", 64, "0.75", (843, 347)),
        ("target_dim_03.png", 66, "0.75", (1027, 377)),
        ("target_dim_02.png", 60, "0.75", (1086, 285)),
        ("target_active_02.png", 78, "1.0", (1045, 218)),
    ],
}

PLAY_COMMON = {
    "kind": "play",
    "w": 1024,
    "h": 500,
    "cx": 790,
    "cy": 230,
    "R": 150,
    "ring_offset": 45,
    "compass_offset": 24,
    "compass_size": 13,
    "locked": (866, 177),
    "locked_half": 41,
    "text_x": 68,
    "badge_y": 200,
    "badge_h": 46,
    "badge_pad": 44,
    "badge_rx": 10,
    "mission_size": 19,
    "mission_kern": 2,
    "subtitle_y": 262,
    "subtitle_size": 18,
    "subtitle_kern": 1,
    "platform_y": 298,
    "platform_size": 14,
    "platform_kern": 2,
    "brand_glow_blur": 6,
    "brand_x": 64,
    "left_bracket_x": 28,
    "bracket_y": 150,
    "seed": 23,
    "box": (36, 76, 584, 338),
    "crosshairs": [(350, 68, 7), (566, 314, 6)],
    "dashes": [(88, 76, 178, 76), (88, 338, 168, 338), (436, 76, 548, 76)],
    "sprites": [
        ("target_dim_01.png", 52, "0.75", (712, 185)),
        ("target_dim_02.png", 50, "0.75", (705, 279)),
        ("target_dim_03.png", 50, "0.75", (846, 310)),
        ("target_dim_02.png", 48, "0.75", (894, 258)),
        ("target_active_02.png", 62, "1.0", (866, 177)),
    ],
}

GITHUB_LANG = {
    "en": {
        "brand_size": 108,
        "brand_y": 137,
        "right_bracket_x": 720,
    },
    "uk": {
        "brand_size": 128,
        "brand_y": 126,
        "right_bracket_x": 690,
    },
}

PLAY_LANG = {
    "en": {
        "brand_size": 86,
        "brand_y": 106,
        "right_bracket_x": 557,
    },
    "uk": {
        "brand_size": 96,
        "brand_y": 102,
        "right_bracket_x": 507,
    },
}


def main():
    out.mkdir(parents=True, exist_ok=True)
    try:
        for kind, common, lang_map in (
            ("github", GITHUB_COMMON, GITHUB_LANG),
            ("play", PLAY_COMMON, PLAY_LANG),
        ):
            for lang, lang_cfg in lang_map.items():
                cfg = dict(common)
                cfg.update(lang_cfg)
                cfg["lang"] = lang
                cfg["out"] = (
                    f"{lang}/{'github-banner' if kind == 'github' else 'google-play-feature'}.png"
                )
                render(cfg)
    finally:
        shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    main()
