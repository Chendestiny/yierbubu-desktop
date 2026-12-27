"""打包 Windows 绿色版发布包到 output/（免安装，解压即用）。"""
from pathlib import Path
import shutil
import sys
import zipfile

ROOT = Path(__file__).resolve().parent.parent
EXE = ROOT / "target" / "release" / "yierbubu-desktop.exe"
PICKED = ROOT / "asset" / "meme-picked"
BUILD = ROOT / "build"
OUT = ROOT / "output"
PKG_NAME = "yierbubu-desktop-win64"
STAGE = OUT / PKG_NAME
ZIP_PATH = OUT / f"{PKG_NAME}.zip"


def main() -> int:
    if not EXE.is_file():
        print("找不到 target/release/yierbubu-desktop.exe，请先执行 cargo build --release")
        return 1
    if not PICKED.is_dir():
        print("找不到 asset/meme-picked，无法打包")
        return 1

    if STAGE.exists():
        shutil.rmtree(STAGE)
    (STAGE / "asset").mkdir(parents=True)
    (STAGE / "build").mkdir(parents=True)

    shutil.copy2(EXE, STAGE / "yierbubu-desktop.exe")
    shutil.copytree(PICKED, STAGE / "asset" / "meme-picked")
    for name in ("icon.ico", "icon.png", "icon-256.png", "tray.png"):
        src = BUILD / name
        if src.is_file():
            shutil.copy2(src, STAGE / "build" / name)
    shutil.copy2(ROOT / "README.md", STAGE / "README.md")
    (STAGE / "使用说明.txt").write_text(
        "一二布布桌宠（Windows 免安装版）\n\n"
        "1. 解压整个文件夹到一个目录（不要只把 exe 单独拖出来）。\n"
        "2. 双击 yierbubu-desktop.exe 即可运行，无需安装 Rust、Node 或其他运行库。\n"
        "3. 请保持 asset\\meme-picked 与 build\\icon.ico 和 exe 的相对位置不变。\n"
        "4. 右键桌宠打开菜单；退出或隐藏到托盘后，可从任务栏右下角托盘图标恢复/退出。\n"
        "5. 如需更换/扩充贴纸，把 角色_动作.gif 放进 asset\\meme-picked 后重启即可。\n",
        encoding="utf-8",
    )

    if ZIP_PATH.exists():
        ZIP_PATH.unlink()
    with zipfile.ZipFile(ZIP_PATH, "w", zipfile.ZIP_DEFLATED, compresslevel=6) as zf:
        for p in sorted(STAGE.rglob("*")):
            if p.is_file():
                zf.write(p, p.relative_to(OUT))
    gif_count = len(list((STAGE / "asset" / "meme-picked").glob("*.gif")))
    size_mb = ZIP_PATH.stat().st_size / 1024 / 1024
    print(f"打包完成：{ZIP_PATH}（{gif_count} 张贴纸，{size_mb:.2f} MB）")
    return 0


if __name__ == "__main__":
    sys.exit(main())