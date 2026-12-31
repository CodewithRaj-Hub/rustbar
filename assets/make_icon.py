"""Draw the Rust Bar app icon and write icon.ico + icon.png.

Run: python make_icon.py   (needs Pillow)
"""
from PIL import Image, ImageDraw

S = 2048  # draw big, then downscale for clean edges


def lerp(a, b, t):
    return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3))


def main():
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)

    # Rounded tile with a soft vertical gradient.
    r = int(S * 0.22)
    mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(mask).rounded_rectangle([0, 0, S - 1, S - 1], radius=r, fill=255)
    grad = Image.new("RGBA", (S, S))
    top, bot = (29, 35, 50), (12, 14, 20)
    gd = ImageDraw.Draw(grad)
    for y in range(S):
        c = lerp(top, bot, y / (S - 1))
        gd.line([(0, y), (S, y)], fill=(c[0], c[1], c[2], 255))
    img.paste(grad, (0, 0), mask)
    d = ImageDraw.Draw(img)
    # Thin rim.
    d.rounded_rectangle([0, 0, S - 1, S - 1], radius=r, outline=(58, 66, 86, 255), width=10)

    # Three app buttons.
    sq, gap = 300, 150
    x0 = (S - (3 * sq + 2 * gap)) // 2
    y0 = int(S * 0.27)
    for i, c in enumerate([(122, 162, 247), (155, 185, 255), (122, 162, 247)]):
        x = x0 + i * (sq + gap)
        d.rounded_rectangle([x, y0, x + sq, y0 + sq], radius=70, fill=c + (255,))

    # Rust-orange bar.
    bw, bh = int(S * 0.72), int(S * 0.135)
    bx = (S - bw) // 2
    by = int(S * 0.66)
    bar = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    bd = ImageDraw.Draw(bar)
    bd.rounded_rectangle([bx, by, bx + bw, by + bh], radius=bh // 2, fill=(224, 113, 58, 255))
    # Gradient inside the bar only.
    shade = Image.new("RGBA", (S, S))
    sd = ImageDraw.Draw(shade)
    for y in range(by, by + bh):
        c = lerp((236, 132, 76), (196, 84, 40), (y - by) / (bh - 1))
        sd.line([(0, y), (S, y)], fill=(c[0], c[1], c[2], 255))
    bmask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(bmask).rounded_rectangle([bx, by, bx + bw, by + bh], radius=bh // 2, fill=255)
    img.paste(shade, (0, 0), bmask)

    # Small light dot on the bar, like a running app marker.
    d = ImageDraw.Draw(img)
    dot = 74
    dx = bx + bw - bh // 2 - dot // 2
    dy = by + bh // 2 - dot // 2
    d.ellipse([dx, dy, dx + dot, dy + dot], fill=(255, 240, 230, 235))
    dot2 = 74
    dx2 = bx + bh // 2 - dot2 // 2
    d.ellipse([dx2, dy, dx2 + dot2, dy + dot2], fill=(255, 240, 230, 120))

    icon = img.resize((1024, 1024), Image.LANCZOS)
    icon.save("icon.png")
    icon.resize((512, 512), Image.LANCZOS).save("icon-512.png")
    icon.save(
        "icon.ico",
        format="ICO",
        sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
    )
    print("wrote icon.png, icon-512.png, icon.ico")


if __name__ == "__main__":
    main()
