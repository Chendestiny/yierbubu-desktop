"""从 asset/meme-picked/一二_卖萌2.gif 生成应用图标与 README 封面图。"""
from pathlib import Path
from PIL import Image, ImageSequence

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "asset" / "meme-picked" / "一二_卖萌2.gif"
BUILD = ROOT / "build"
DOCS_IMAGES = ROOT / "docs" / "images"


def fit_square(img: Image.Image, size: int, pad_ratio: float = 0.06) -> Image.Image:
    img = img.convert("RGBA")
    bbox = img.getbbox()
    if bbox:
        img = img.crop(bbox)
    canvas = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    inner = int(size * (1.0 - pad_ratio * 2))
    scale = min(inner / img.width, inner / img.height)
    nw, nh = max(1, round(img.width * scale)), max(1, round(img.height * scale))
    resized = img.resize((nw, nh), Image.LANCZOS)
    canvas.alpha_composite(resized, ((size - nw) // 2, (size - nh) // 2))
    return canvas


def main():
    BUILD.mkdir(exist_ok=True)
    DOCS_IMAGES.mkdir(parents=True, exist_ok=True)

    gif = Image.open(SRC)
    frames = [f.convert("RGBA") for f in ImageSequence.Iterator(gif)]
    first = frames[0].copy()

    icon256 = fit_square(first, 256, 0.04)
    icon256.save(BUILD / "icon-256.png")
    icon256.save(BUILD / "icon.png")
    fit_square(first, 64, 0.02).save(BUILD / "tray.png")

    # 多尺寸 ICO（16/24/32/48/64/128/256）
    sizes = [16, 24, 32, 48, 64, 128, 256]
    icon256.save(BUILD / "icon.ico", format="ICO", sizes=[(s, s) for s in sizes])

    # README 封面：圆角粉色渐变卡片 + 卖萌2 首帧
    cover = Image.new("RGBA", (480, 480), (0, 0, 0, 0))
    from PIL import ImageDraw

    bg = Image.new("RGBA", (480, 480), (0, 0, 0, 0))
    d = ImageDraw.Draw(bg)
    d.rounded_rectangle((8, 8, 472, 472), radius=110, fill=(255, 241, 245, 255), outline=(242, 139, 166, 255), width=6)
    cover.alpha_composite(bg)
    pet = fit_square(first, 380, 0.0)
    cover.alpha_composite(pet, (50, 46))
    cover.save(DOCS_IMAGES / "cover.png")
    print("icons written:", BUILD / "icon.ico", DOCS_IMAGES / "cover.png")


if __name__ == "__main__":
    main()