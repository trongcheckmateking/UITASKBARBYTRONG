"""Exercise the offline interaction model. Native checks run in ll-live."""
import os
import sys
from pathlib import Path
from playwright.sync_api import sync_playwright

target = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parents[1] / "Nhom-ung-dung.html"
with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM_PATH"), headless=True)
    errors = []
    for w, h, dpi in [(1280, 850, 1), (1024, 614, 1.25), (800, 600, 1.5), (390, 700, 2), (320, 580, 1)]:
        p = browser.new_page(viewport={"width":w, "height":h}, device_scale_factor=dpi)
        p.set_default_timeout(3000)
        p.on("pageerror", lambda e: errors.append(str(e)))
        p.goto(target.resolve().as_uri())
        if os.environ.get("LL_CAPTURE") and w in (1280,390):
            p.screenshot(path=os.environ["LL_CAPTURE"]+str(w)+".png")
        assert not errors, errors
        import re
        version = re.search(r'^VERSION = "([^"]+)"', (Path(__file__).resolve().parents[1] / 'tools/build.py').read_text(), re.M).group(1)
        assert version in p.title() and version in p.locator("footer").inner_text()
        assert p.locator("#page .card").count() == 9
        assert p.evaluate("list.scrollWidth <= list.clientWidth + 1"), w
        for i, n in [(1,72), (2,5), (8,4)]:
            tile = p.locator(f'#page [data-i="{i}"]')
            tile.scroll_into_view_if_needed()
            mini=tile.locator("..").locator(".mini")
            assert mini.count()==4
            for b in mini.all():
                b.click()
                assert b.get_attribute('title') in p.locator('#status').inner_text()
                assert p.locator('#page .card').count()==9
            sy = p.evaluate("list.scrollTop")
            # The outer card margin must never dispatch a shortcut.
            box = tile.locator("..")
            box.scroll_into_view_if_needed()
            r = box.bounding_box()
            box.click(position={"x": 2 if i==1 else r["width"]-4, "y": r["height"]/2})
            p.wait_for_timeout(350)
            assert p.locator("#page .app").count() == n
            assert p.evaluate("list.scrollTop") == 0
            last = p.locator("#page .app").last
            last.scroll_into_view_if_needed()
            assert last.evaluate("""e=>{
                const a=e.getBoundingClientRect(), b=list.getBoundingClientRect()
                return a.bottom <= b.bottom+1 && a.top>=b.top-1 && e.contains(document.elementFromPoint(a.x+a.width/2,a.y+a.height/2))
            }"""), (w,n)
            last.click()
            p.keyboard.press("Escape")
            p.wait_for_timeout(260)
            assert abs(p.evaluate("list.scrollTop") - sy) < 2, (w,sy,p.evaluate("list.scrollTop"))
        p.click("#mode")
        assert p.locator("#page .app").count() > 100
        p.click("#mode")
        p.fill("#search","Git")
        assert p.locator("#page .app").count() == 2
        p.keyboard.press("Escape")
        p.click("#glass")
        assert not p.evaluate("document.body.classList.contains('liquid')")
        p.evaluate("""()=>{for(let i=0;i<12;i++){
            page.querySelector('.card').click();back.click()
            togglePanel();togglePanel()
        }}""")
        p.wait_for_timeout(370)
        assert p.evaluate("!panel.hidden && panel.children.length===3 && page.querySelectorAll('.card').length===9")
        p.emulate_media(reduced_motion="reduce")
        p.wait_for_timeout(60)
        p.click('#page [data-i="1"]')
        assert p.evaluate("!page.getAnimations().length")
        p.close()
    browser.close()
    assert not errors, errors
    print("PASS Start preview, 5 viewports, 4 scale factors, 72/5/4 items, last hit, scroll restore, search, glass, 60 interruptions and reduced motion")
