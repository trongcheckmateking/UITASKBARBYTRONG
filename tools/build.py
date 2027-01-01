"""Build a self-contained Windows x64 distribution with corresponding sources."""
import base64
import hashlib
import json
import os
from pathlib import Path
import shlex
import shutil
import struct
import subprocess
import sys
from tempfile import TemporaryDirectory
from zipfile import ZipFile, ZIP_DEFLATED

ROOT = Path(__file__).resolve().parents[1]
TARGET = "x86_64-pc-windows-gnu"
VERSION = "3.6.4"
DIST = ROOT / "dist"


def cargo(package, target, tests=False):
    args = ["cargo", "test" if tests else "build", "--locked", "--release",
            "--target", TARGET, "-p", package, "--message-format=json-render-diagnostics"]
    if tests:
        args.append("--no-run")
    # Use the same features for both Windows test executables. Otherwise
    # Cargo builds the heavy Windows bindings twice with different features.
    if tests:
        args.extend(["-p", "smooth-platform" if package == "smooth-shell" else "smooth-shell"])
    else:
        args.extend(["--bin", target])
    # Use Cargo's exact artifact path, including when CARGO_TARGET_DIR is set.
    env = os.environ.copy()
    for name, value in [("LTO", "false"), ("CODEGEN_UNITS", "8"), ("OPT_LEVEL", "2")]:
        env.setdefault("CARGO_PROFILE_RELEASE_" + name, value)
    found = []
    with subprocess.Popen(args, cwd=ROOT / "dock", stdout=subprocess.PIPE, env=env,
                          text=True, encoding="utf-8") as proc:
        for line in proc.stdout:
            msg = json.loads(line)
            if (msg.get("reason") == "compiler-artifact" and msg.get("executable")
                    and msg["target"]["name"] == target and msg["profile"]["test"] == tests):
                found.append(Path(msg["executable"]))
        if proc.wait():
            raise subprocess.CalledProcessError(proc.returncode, args)
    if len(found) != 1:
        raise RuntimeError(f"Expected one executable for {package}, got {found}")
    return found[0]


def digest(path):
    data = path.read_bytes()
    pe = struct.unpack_from("<I", data, 0x3c)[0]
    if data[:2] != b"MZ" or data[pe:pe + 6] != b"PE\x00\x00\x64\x86":
        raise ValueError(f"Not an AMD64 PE file: {path}")
    return hashlib.sha256(data).hexdigest()


def portable_preview(destination):
    """A file:// link to an adjacent PNG navigates away in Chromium."""
    html = (ROOT / "Xem-truoc.html").read_text(encoding="utf-8")
    png = base64.b64encode((ROOT / "Art/Alpenglow.png").read_bytes()).decode("ascii")
    html = html.replace("url(Art/Alpenglow.png)", "url(data:image/png;base64," + png + ")")
    destination.write_text(html, encoding="utf-8")


def copy_sources(out):
    files = ["README.md", "Huong-dan.txt", "Kiem-thu.txt", "Art/Alpenglow.png",
             "Engine/LICENSE.txt", "Chuyen-dong.html", "Xem-truoc.html",
             "Khoi-phuc.cmd", "Thoat-han.cmd", "Kiem-tra-Chuyen-dong.cmd",
             "Thu-trong-Sandbox.cmd", "QA/Kiem-tra-Win11.cmd.in", "QA/Sandbox.xml",
             "QA/Run-Guest.cmd", "tools/build.py", "dock/Cargo.lock", "dock/Cargo.toml",
             "dock/LICENSE", "dock/UPSTREAM.txt", "dock/LUULY.md", "dock/rustfmt.toml"]
    files.extend(["Nhom-ung-dung.html", "Cai-dat.html", "Chuyen-tab.html", "Browser/manifest.json", "Browser/worker.js",
                  "Browser/panel.html", "Browser/panel.js"])
    for folder in ["Source", "dock/crates"]:
        for path in sorted((ROOT / folder).rglob("*")):
            if path.is_file() and (path.suffix in {".cmd", ".h", ".cpp", ".ico", ".svg", ".py",
                    ".rc", ".rs", ".manifest", ".toml", ".txt"} or path.name.startswith("LICENSE-")):
                files.append(path.relative_to(ROOT))
    for name in files:
        src, dst = ROOT / name, out / name
        dst.parent.mkdir(exist_ok=True, parents=True)
        if src.name == "Xem-truoc.html":
            portable_preview(dst)
        elif src.suffix == ".cmd":
            dst.write_bytes(src.read_text(encoding="ascii").replace("\n", "\r\n").encode("ascii"))
        else:
            shutil.copyfile(src, dst)


def build(out):
    copy_sources(out)
    for view in ("Cai-dat.html", "Nhom-ung-dung.html"):
        html = (out / view).read_text(encoding="utf-8")
        if f"<title>Lưu Ly {VERSION} ·" not in html:
            raise ValueError(f"Version mismatch in {view}")
    for path, pkg, name, test in [
        ("Engine/smooth.exe", "smooth-shell", "smooth", False),
        ("QA/ShellTests.exe", "smooth-shell", "smooth", True),
        ("QA/PlatformTests.exe", "smooth-platform", "smooth_platform", True),
    ]:
        shutil.copyfile(cargo(pkg, name, test), out / path)
    finish_controller(out)


def finish_controller(out):
    # Pin only the staged controller to this build. Keep the checkout intact.
    src = out / "Source"
    subprocess.run([sys.executable, "PinEngine.py"], cwd=src, check=True)
    subprocess.run(["zig", "rc", "/fo", "ll.res", "ll.rc"], cwd=src, check=True)
    lines = (src / "Build.cmd").read_text(encoding="ascii").splitlines()
    compile_line = next(line for line in lines if line.startswith("zig c++ "))
    cmd = shlex.split(compile_line.split(" -o ")[0]) + ["-o", str(out / "LuuLy.exe")]
    subprocess.run(cmd, cwd=src, check=True)
    (src / "ll.res").unlink()

    launcher = (out / "QA/Kiem-tra-Win11.cmd.in").read_text(encoding="ascii")
    hashes = []
    for exe in sorted(out.rglob("*.exe")):
        sha = digest(exe)
        hashes.append(f"{sha}  {exe.relative_to(out).as_posix()}")
        key = "__HASH_" + exe.stem + "__"
        if launcher.count(key) != 1:
            raise ValueError(f"Missing or duplicated verification entry for {exe}")
        launcher = launcher.replace(key, sha)
    if len(hashes) != 4 or "__HASH_" in launcher:
        raise ValueError("Incomplete Windows QA manifest")
    (out / "Kiem-tra-Win11.cmd").write_bytes(launcher.replace("\n", "\r\n").encode("ascii"))
    (out / "SHA256SUMS.txt").write_text("\n".join(hashes) + "\n", encoding="ascii")


def main():
    DIST.mkdir(exist_ok=True)
    with TemporaryDirectory(prefix="build-", dir=DIST) as temp:
        app = Path(temp) / "LuuLy"
        build(app)
        archive = app.parent / f"LuuLy-Desktop-{VERSION}-Win11-x64.zip"
        with ZipFile(archive, "w", compression=ZIP_DEFLATED, compresslevel=7) as z:
            for path in sorted(app.rglob("*")):
                if path.is_file():
                    z.write(path, path.relative_to(app.parent))
        with ZipFile(archive) as z:
            if z.testzip() is not None:
                raise ValueError("Archive CRC mismatch")
        print(archive.replace(DIST / archive.name))


if __name__ == "__main__":
    main()
