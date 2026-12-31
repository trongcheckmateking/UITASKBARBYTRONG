"""Build the standalone Liquid Glass demo with the same assets as the dock.

From the project root, run python tools/glass_preview.py and open the HTML in dist/.
"""
from base64 import b64encode
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def render() -> str:
    html = Path(__file__).with_suffix(".html.in").read_text(encoding="utf-8")
    for key, asset, mime in [
        ("logo", "Source/Crystal.svg", "image/svg+xml"),
        ("photo", "Art/Alpenglow.png", "image/png"),
    ]:
        payload = b64encode((ROOT / asset).read_bytes()).decode("ascii")
        html = html.replace(f"@{key}@", f"data:{mime};base64,{payload}")
    return html


if __name__ == "__main__":
    destination = ROOT / "dist" / "LuuLy-3.6.2-Kinh-tuy-chinh.html"
    destination.parent.mkdir(parents=True, exist_ok=True)
    destination.write_bytes(render().encode("utf-8"))
    print(destination)
