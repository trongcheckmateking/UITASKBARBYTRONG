"""Check all four chapters in the offline 3.4 preview, independently of Windows."""
import os
from pathlib import Path

from playwright.sync_api import sync_playwright

with sync_playwright() as playwright:
    browser = playwright.chromium.launch(headless=True, executable_path=os.environ.get("CHROMIUM_PATH"))
    page = browser.new_page(viewport={"width": 1200, "height": 800}, reduced_motion="no-preference")
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.goto((Path(__file__).resolve().parents[1] / "Chuyen-tab.html").as_uri())
    page.evaluate("setTime(0,false)")

    def sample(t, expr):
        return page.evaluate(f"t=>{{setTime(t,false);return {expr}}}", t)

    assert sample(481, "!flying.hidden && flying.children.length===6")
    assert sample(710, "flying.hidden && !sheet.hidden")
    assert sample(3360, "!flying.hidden")
    assert sample(3570, "sheet.hidden && flying.hidden")
    assert sample(6360, "tiles[2].querySelector('.ico').style.transform") == "scale(1.24)"
    assert sample(8770, "sheet.hidden && flying.hidden && !neighbor.offsetWidth")
    offset = "parseFloat(fg.querySelector('.brows').lastElementChild.style.translate)"
    assert sample(9730, offset) > 0
    assert sample(10000, offset) == 0
    assert sample(11690, offset) < 0
    assert sample(13200, "haze.every(h=>parseFloat(h.style.opacity)>0)")
    assert sample(15300, "haze.every(h=>parseFloat(h.style.opacity)===0)")
    for width, height in [(1200, 800), (1366, 768), (800, 1280), (390, 844)]:
        page.set_viewport_size({"width": width, "height": height})
        page.evaluate("fit()")
        assert page.evaluate("""()=>{
            const b=stage.getBoundingClientRect()
            return b.left>=-1 && b.top>=-1 && b.right<=innerWidth+1 && b.bottom<=innerHeight+1
        }""")
    page.emulate_media(reduced_motion="reduce")
    page.wait_for_function("reduce.matches && !running")
    assert sample(411, "flying.hidden")
    assert sample(9730, offset) == 0
    assert sample(13200, "haze.every(h=>parseFloat(h.style.opacity)===0)")
    for i in [3, 1, 0, 2, 3, 0]:
        page.locator("nav button").nth(i).click()
        assert page.evaluate("prev") == i
        assert not page.evaluate("running")
    assert not errors, errors
    browser.close()
    print("PASS four chapters, timing, reversal, reduced motion, navigation and four viewports")
