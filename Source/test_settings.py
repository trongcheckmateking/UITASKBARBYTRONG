"""Offline preview — no desktop or system settings are changed."""
import os
import sys
from pathlib import Path
from playwright.sync_api import sync_playwright

target = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parents[1]/"Cai-dat.html"
with sync_playwright() as p:
    browser = p.chromium.launch(headless=True, executable_path=os.environ.get("CHROMIUM_PATH"))
    page = browser.new_page(viewport={"width": 1140, "height": 806}, locale="vi-VN")
    page.set_default_timeout(2400)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.goto(target.resolve().as_uri())
    assert not errors, errors
    import re
    version = re.search(r'^VERSION = "([^"]+)"', (Path(__file__).resolve().parents[1] / 'tools/build.py').read_text(), re.M).group(1)
    assert version in page.title() and version in page.locator(".brand").inner_text()
    items = page.locator("nav button")
    assert items.count() == 14
    items.last.click()
    assert version in page.locator("#content").inner_text()
    assert "Kiểm tra cập nhật" in page.locator("#content").inner_text()
    items.first.click()
    if os.environ.get("LL_CAPTURE"):
        page.screenshot(path=os.environ["LL_CAPTURE"])
    for w,h in [(1140,806),(820,690),(595,750),(390,844)]:
        page.set_viewport_size({"width": w,"height": h})
        for index in range(14):
            items.nth(index).click()
            assert items.nth(index).inner_text() == page.locator("h1").inner_text()
            assert page.evaluate("document.documentElement.scrollWidth <= innerWidth"), (w,index)
            assert page.evaluate("scrollBox.getBoundingClientRect().bottom <= document.querySelector('main').getBoundingClientRect().bottom + 1"), (w,index)
            assert page.evaluate("content.scrollWidth <= content.clientWidth + 1"), (w,index)
    page.set_viewport_size({"width": 1140, "height": 806})
    items.nth(0).click()
    page.get_by_role("button",name="Trái",exact=True).click()
    items.nth(1).click()
    assert page.get_by_role("button", name="Trái",exact=True).count()==0
    assert page.get_by_role("switch", name="Dock dọc hai cột", exact=False).count()==1
    assert page.get_by_role("button", name="Trên",exact=True).count()==1
    items.nth(2).click()
    page.evaluate("scrollBox.scrollTop=308")
    page.keyboard.press("Control+f")
    field = page.locator(".search input")
    assert field.evaluate("el=>el===document.activeElement")
    field.fill("tu an")
    assert page.get_by_role("button",name="Khi bị che").count()==1
    page.get_by_role("button",name="Khi bị che").click()
    field.fill("win tab")
    assert page.get_by_text("Thu và bung cửa sổ",exact=False).count()==1
    field.fill("chuot")
    assert page.get_by_text("Xem trước cửa sổ",exact=False).count()==1
    field.fill("zzzdup")
    assert page.locator("#content h2").inner_text()=="Không tìm thấy cài đặt"
    field.press("Escape")
    assert page.evaluate("scrollBox.scrollTop")==308
    items.nth(0).click()
    assert page.get_by_role("button",name="Khi bị che").get_attribute("aria-pressed")=="true"
    assert page.locator(".toggle").filter(has_text="Bật hiệu ứng").count()==0
    items.nth(2).click()
    page.locator(".toggle").filter(has_text="Bật hiệu ứng").click()
    assert page.evaluate("document.body.classList.contains('still')")
    page.click("#reset")
    assert not page.evaluate("document.body.classList.contains('still')")
    items.nth(5).click()
    assert page.evaluate("document.body.classList.contains('liquid')")
    assert page.get_by_role("button", name="Trực tiếp", exact=True).get_attribute("aria-pressed") == "true"
    for title in ["Độ trong","Độ mờ","Khúc xạ"]:
        f=page.get_by_role("slider",name=title,exact=True)
        f.fill("0"); f.fill("100"); f.fill("56")
        assert f.input_value()=="56"
    page.get_by_role("slider",name="Độ mờ").fill("0")
    assert page.evaluate("getComputedStyle(document.querySelector('main')).backdropFilter")=="none"
    page.get_by_role("button", name="Đặc", exact=True).click()
    assert page.get_by_role("slider",name="Độ trong").count()==0
    assert page.locator("#liquid").get_attribute("aria-checked") == "false"
    page.click("#liquid")
    page.get_by_role("slider",name="Độ mờ").fill("30")
    assert "blur" in page.evaluate("getComputedStyle(document.querySelector('main')).backdropFilter")
    page.get_by_role("button", name="Ảnh nền", exact=True).click()
    page.get_by_role("button", name="Trực tiếp", exact=True).click()
    assert page.get_by_role("slider",name="Khúc xạ").input_value()=="56"
    page.get_by_role("switch",name="Ánh sáng đêm",exact=False).click()
    page.get_by_role("button",name="Đậm",exact=True).click()
    assert page.evaluate("getComputedStyle(document.body).getPropertyValue('--warmth')")=='0.2'
    page.emulate_media(reduced_motion="reduce")
    items.nth(2).click()
    assert page.evaluate("content.getAnimations().length===0")
    assert not errors,errors
    browser.close()
    print("PASS 14 pages, four viewports, dock, local search, scroll restore, switches, reset and reduced motion")
