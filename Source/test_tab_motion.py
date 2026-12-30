"""Test the shipped worker with simulated tab events and Chromium's real DOM and animations."""
from pathlib import Path
import os
from playwright.sync_api import sync_playwright
src=Path(__file__).resolve().parents[1]/"Browser"
with sync_playwright() as p:
    browser=p.chromium.launch(headless=True,executable_path=os.environ.get("CHROMIUM_PATH"))
    page=browser.new_page(reduced_motion="no-preference")
    page.route("https://fixture.test/**",lambda r:r.fulfill(content_type="text/html",body="<h1>Local</h1>"))
    page.goto("https://fixture.test/index")
    page.evaluate("""()=>{
      globalThis.granted=false; globalThis.calls=0;
      globalThis.chrome=globalThis.chrome||{};
      Object.assign(chrome,{
        permissions:{getAll:async()=>({origins:granted?['https://fixture.test/*']:[]})},
        tabs:{get:async id=>({url:location.href,active:true,index:id}),onActivated:{addListener:f=>globalThis.fire=f}},
        scripting:{executeScript:async o=>{calls++;o.func(...o.args)}},
        windows:{onRemoved:{addListener:f=>globalThis.removeWindow=f}}
      })
    }""")
    page.add_script_tag(path=str(src/'worker.js'))
    def run(i):
        return page.evaluate("""async i=>{
          await activated({tabId:i,windowId:7});
          const a=document.documentElement.getAnimations();
          return [a.length,a[0]?.effect.getKeyframes()[0].translate || '']
        }""",i)
    assert run(1)[0]==0 and page.evaluate("calls")==0
    page.evaluate("granted=true")
    assert run(3)==[1,'68px']
    assert run(1)==[1,'-68px']
    page.evaluate("for(let i=0;i<100;i++)fire({tabId:i,windowId:7})")
    page.wait_for_timeout(380)
    assert page.evaluate("calls===3 && document.documentElement.getAnimations().length===0")
    page.emulate_media(reduced_motion="reduce")
    assert run(2)[0]==0
    page.emulate_media(reduced_motion="no-preference")
    page.evaluate("document.documentElement.style.translate='4px'")
    assert run(3)[0]==0
    assert page.evaluate("document.documentElement.style.translate==='4px'")
    page.evaluate("document.documentElement.style.translate=''; granted=false; removeWindow(7)")
    assert run(2)[0]==0 and page.evaluate("byWindow.size===1")
    browser.close()
    print("PASS site permission, direction, cancellation, 100 activations, reduced motion, page transform and revoke (mock extension APIs)")
