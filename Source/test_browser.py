"""Run in Chrome for Testing via CHROME_FOR_TESTING. Only fixture origins are visited.
The second profile adds a test-only grant for the loopback site; the shipped
manifest never has host permissions on install.
"""
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import shutil
from tempfile import TemporaryDirectory
from threading import Thread
from playwright.sync_api import sync_playwright

class TestHost(BaseHTTPRequestHandler):
    def do_GET(self):
        body = b"""<!doctype html><title>Luu Ly QA</title><h1>Fixture</h1>
        <script>
        window.samples=[];
        function inspect(){
          for (const a of document.documentElement.getAnimations()){
            const key=a.effect.getKeyframes()[0];
            if(key.translate) samples.push(key.translate);
          }
          requestAnimationFrame(inspect)
        }
        inspect();
        </script>"""
        self.send_response(200)
        self.send_header("Content-Type", "text/html")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)
    def log_message(self, *_):
        pass

def probe(api, origin, enable):
    with TemporaryDirectory() as folder:
        ext = Path(folder) / "Browser"
        shutil.copytree(Path(__file__).resolve().parents[1]/"Browser", ext)
        manifest = ext/"manifest.json"
        cfg = json.loads(manifest.read_text(encoding="utf-8"))
        assert not cfg.get("host_permissions") and not cfg.get("content_scripts")
        if enable:
            cfg["host_permissions"] = ["http://127.0.0.1/*"]
            manifest.write_text(json.dumps(cfg),encoding="utf-8")
        ctx = api.chromium.launch_persistent_context(
            str(Path(folder)/"profile"), headless=True,
            executable_path=os.environ["CHROME_FOR_TESTING"],
            args=["--disable-extensions-except="+str(ext),"--load-extension="+str(ext)])
        try:
            ctx.set_default_timeout(4800)
            worker = (ctx.service_workers or [ctx.wait_for_event("serviceworker")])[0]
            assert worker.url.endswith("/worker.js")
            first = ctx.pages[0]
            first.goto(origin+"/a")
            second = ctx.new_page()
            second.goto(origin+"/b")
            third = ctx.new_page()
            third.goto(origin+"/c")
            def activate(page, expected=None):
                page.evaluate("samples.length=0")
                page.bring_to_front()
                if expected:
                    page.wait_for_function("samples.length>0")
                    assert page.evaluate("samples[0].startsWith('-')") == (expected=="left")
                page.wait_for_timeout(390)
                assert page.evaluate("document.documentElement.getAnimations().length===0")
                if not expected: assert page.evaluate("samples.length===0")
            activate(first, "left" if enable else None)
            activate(second, "right" if enable else None)
            third.emulate_media(reduced_motion="reduce")
            activate(third)
            first.evaluate("document.documentElement.style.translate='3px'")
            activate(first)
            assert first.evaluate("document.documentElement.style.translate==='3px'")
            print("PASS", "left, right, reduced motion, existing transform" if enable else "no access on install")
        finally:
            ctx.close()

if __name__=="__main__":
    with ThreadingHTTPServer(("127.0.0.1",0),TestHost) as server, sync_playwright() as api:
        Thread(target=server.serve_forever,daemon=True).start()
        try:
            for enabled in (False,True):
                probe(api, "http://127.0.0.1:"+str(server.server_port),enabled)
        finally:
            server.shutdown()
