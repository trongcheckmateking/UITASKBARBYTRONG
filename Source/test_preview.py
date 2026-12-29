from playwright.sync_api import sync_playwright
import os
from pathlib import Path
import sys, tempfile
artifacts=Path(tempfile.mkdtemp(prefix="LuuLy-preview-"))
print(artifacts)
root = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(root))
from tools.build import portable_preview
if len(sys.argv) > 1:
 preview = Path(sys.argv[1]).resolve()
else:
 preview = artifacts / "Xem-truoc.html"
 portable_preview(preview)
with sync_playwright() as p:
 b=p.chromium.launch(headless=True, executable_path=os.environ.get("CHROMIUM_PATH"))
 page=b.new_page(viewport={'width':1440,'height':900},locale="vi-VN", timezone_id="Asia/Ho_Chi_Minh")
 page.set_default_timeout(3600)
 errors=[]
 def err(msg):
  print('ERROR',str(msg)[:250],flush=True);errors.append(str(msg))
 page.on('pageerror',err)
 page.on('console',lambda msg:err(msg.text) if msg.type=='error' else None)
 page.goto(preview.as_uri())
 def snap(name):
  page.wait_for_timeout(440);page.screenshot(path=artifacts/f'{name}.jpg',quality=86)
 click=page.click
 def app(k):return '#apps [data-open="'+k+'"]'
 def status(k):assert page.evaluate("menu")==k,(page.evaluate("menu"),k)
 page.wait_for_timeout(320)
 print(page.locator("#bar").inner_text(),flush=True)
 page.hover(app('daily'));snap('plain')
 print('zoom',page.eval_on_selector(app('daily')+' img','e=>getComputedStyle(e).transform'))
 page.mouse.move(700,360);page.wait_for_timeout(480)
 click(app('start'));click('#close')
 click(app('search'));page.fill('#find','ghi chu');page.press('#find','Enter');status('note')
 page.fill('textarea','Ghi chú để kiểm tra.');click('#minimize');status('')
 click(app('timer'));click('#timerOn');click('#minimize')
 click(app('view'));snap('over');click('#addDesk');status('view');click('[data-desk="1"]');status('')
 click(app('calendar'));click('#next');click('#prev');click('#today');click('#minimize')
 click(app('view'));click('#removeDesk')
 assert page.evaluate('desks[desk].size')==3
 click('.windows [data-open="note"]');assert page.input_value('textarea').startswith('Ghi chú')
 click('#desktop');status('');click('#desktop');status('note')
 click('#close');click(app('note'),button='right');click('#pin');assert page.locator(app('note')).count()==0
 click(app('start'));click('.grid [data-open="note"]',button='right');click('#pin');assert page.locator(app('note')).count()==1
 page.drag_and_drop(app('note'),app('wall'));print('reordered',page.evaluate('pins'));assert page.evaluate("pins[0]")== "note"
 click(app('start'),button='right');status('tools');click('#pop [data-open="lang"]');click('[data-lang="EN"]');assert page.inner_text('#language')=='EN'
 for k in ['#bell','#caret','#quick',app('widgets')]:
  click(k);page.wait_for_timeout(60);click('#close')
 click(app('daily'));page.fill('#new input','Hẹn giờ');page.press('#new input','Enter');click('input[data-done]');click('[data-del]');click('#close')
 click('#tools [data-open="settings"]');click('button[data-key="top"][data-val="1"]');click('button[data-key="theme"][data-val="2"]');snap('top')
 click('button[data-key="theme"][data-val="3"]');click('#close');page.hover(app('daily'));page.wait_for_timeout(500);assert page.eval_on_selector(app('daily')+' img','e=>getComputedStyle(e).transform')=='none'
 page.evaluate("o.top=0;o.theme=0;saveSettings()")
 for w in [1920,1440,1280,1191,1152,1080,1061,1024,964,960,928,821,816,768,700,696,680,560,485,480,414,390,360,351,320]:
  page.set_viewport_size({'width':w,'height':800})
  for size in [0,1,2]:
   page.evaluate("size=>{o.size=size;saveSettings()}",size)
   bounds=page.evaluate("()=>{const a=[...document.querySelectorAll('#bar>*,#apps>button')].map(b=>b.getBoundingClientRect()).filter(r=>r.width);return [Math.min(...a.map(x=>x.left)),Math.max(...a.map(x=>x.right))]}")
   assert bounds[0]>=0 and bounds[1]<=w,(w,size,bounds)
 page.set_viewport_size({'width':1280,'height':720})
 page.emulate_media(reduced_motion='reduce');page.hover(app('timer'));page.wait_for_timeout(500)
 assert page.eval_on_selector(app('timer')+' img','e=>getComputedStyle(e).transform')=='none'
 assert not errors,errors
 page.emulate_media(reduced_motion="no-preference")
 page.set_viewport_size({'width':1440,'height':900})
 page.reload()
 page.wait_for_timeout(600)
 page.evaluate('o.theme=0;o.size=1;o.top=0;saveSettings();hide()')
 click('#tools [data-open="prefs"]');status('prefs')
 click('[data-tab="2"]')
 snap('gestures')
 page.locator('#pop').screenshot(path=artifacts/'panel.png')
 toggled=0
 for each in range(4):
  click('[data-tab="%d"]'%each)
  keys=page.evaluate("prefGroups[prefTab].map(([k])=>k)")
  for k in keys:
   sel='button[data-bool="'+k+'"]'
   prev=page.evaluate('JSON.stringify(o)')
   page.eval_on_selector(sel,'e=>e.click()')
   assert page.evaluate('p=>Object.keys(o).filter(k=>o[k]!==JSON.parse(p)[k])',prev)==[k],k
   assert page.evaluate('k=>read("prefs",{})[k]===o[k]',k)
   page.eval_on_selector(sel,'e=>e.click()')
   assert page.evaluate('JSON.stringify(o)')==prev,k
   toggled+=1
 print('Switches checked',toggled)
 click('[data-tab="0"]');click('[data-bool="show_search"]');assert not page.is_visible(app("search"))
 click('[data-bool="tools"]');assert not page.is_visible(app("view"))
 click('[data-bool="tools"]');assert page.is_visible(app("view")) and not page.is_visible(app("search"))
 click('[data-tab="1"]');click('[data-bool="show_time"]');assert not page.is_visible('#trayTime') and page.is_visible('#trayDate')
 click('[data-tab="2"]');click('[data-bool="touchpad"]')
 click('[data-tab="3"]');click('[data-bool="animations"]')
 page.reload();page.wait_for_timeout(400)
 assert page.evaluate('o.touchpad && !o.show_search && !o.animations && !o.show_time')
 assert not page.is_visible(app('search')) and not page.is_visible('#trayTime')
 page.hover(app("daily"));page.wait_for_timeout(300)
 assert page.eval_on_selector(app('daily')+' img','e=>getComputedStyle(e).transform')=='none'
 click(app("timer"));click('#minimize')
 assert page.evaluate('!mini && pop.hidden && !document.getAnimations().length')
 click('#tools [data-open="prefs"]');click('#prefReset');click('#close')
 page.wait_for_timeout(300)
 assert page.evaluate('!o.touchpad&&o.show_search&&o.animations&&o.show_time')
 def wheel(sel,dx=0,dy=-120,ctrl=False):
  return page.eval_on_selector(sel,'(b,args)=>{b.dispatchEvent(new WheelEvent("wheel",{deltaX:args[0],deltaY:args[1],ctrlKey:args[2],bubbles:true,cancelable:true}));return vol}',[dx,dy,ctrl])
 sound='#quick svg:nth-child(2)'
 for key in ['#smalltime','#trayDate','#bar>.side','#quick svg:first-child','#quick svg:last-child','#language','#desktop','#bell']:
  assert wheel(key)==48,key
 assert wheel(sound)==50
 page.evaluate('o.wheel_guard=true;saveSettings()')
 assert wheel(sound)==50 and wheel(sound,ctrl=True)==52
 page.evaluate('o.wheel_guard=false;o.wheel_volume=false;saveSettings()')
 assert wheel(sound)==52
 page.evaluate('o.wheel_volume=true;o.touchpad=true;saveSettings()')
 assert wheel(sound,dy=100)==52 and wheel(sound,dy=60)==51
 page.evaluate("hide();desks[desk]=new Set(['note','timer']);show('note',dockButton('note'),true)")
 # One physical swipe must arrive as a single burst even on a busy test host.
 assert page.evaluate("""() => Array.from({length: 10}, (_, i) => {
   dockButton('timer').dispatchEvent(new WheelEvent("wheel", {
     deltaX:120, deltaY:i ? 5 : 10, bubbles:true, cancelable:true
   }));
   return menu;
 })""")==['timer']*10
 status('timer');page.wait_for_timeout(260);wheel(app('timer'),dx=-130,dy=5);status('note')
 page.evaluate('o.horizontal_apps=false;o.reorder=false;saveSettings()')
 wheel(app('timer'),dx=120,dy=15);status('note')
 wheel(app('timer'));status('note')
 assert not page.eval_on_selector(app('note'),'b=>b.draggable')
 page.evaluate('o.scroll_apps=true;saveSettings()')
 wheel(app('timer'));status('timer')
 page.evaluate("hide();o.reorder=true;o.animations=true;o.zoom=true;saveSettings()")
 for key in ["timer","note","settings","wall","calendar","timer"]:
  page.hover(app(key))
 page.mouse.move(150,400);page.wait_for_timeout(1050)
 assert page.evaluate("frame===0&&power.x===0&&slots.every(s=>!s.img.style.getPropertyValue('--wave'))")
 # Reproduce streams in a single browser task so machine load does not affect timing.
 page.evaluate("""()=>{
   o.touchpad=true;o.wheel_guard=false;o.horizontal_apps=true;o.scroll_apps=false;
   saveSettings();hide();desks[desk]=new Set(['note','timer']);show('note',dockButton('note'),true);
   window.scrollEvent=(key,dx,dy)=>{
     const b=key==='sound'?document.querySelector('#quick svg:nth-child(2)'):dockButton(key);
     b.dispatchEvent(new WheelEvent("wheel",{deltaX:dx,deltaY:dy,bubbles:true,cancelable:true}));
     return [menu,vol]
   };
 }""")
 assert page.evaluate("""()=>{
   const start=vol;
   for(let i=0;i<10;i++){
     scrollEvent('note',13,0);scrollEvent('note',-1,0);scrollEvent('note',0,-6)
   }
   if(menu!=='timer')return false;
   scrollEvent('timer',155,0);scrollEvent('sound',0,-195);
   return menu==='timer'&&vol===start
 }""")
 assert page.evaluate("""()=>{
   lastScroll=null;const start=vol;
   for(let i=0;i<10;i++){scrollEvent('sound',0,20);scrollEvent('sound',0,-2)}
   if(vol!==start-1)return false;
   scrollEvent('sound',0,-170);return vol===start
 }""")
 assert page.evaluate("""()=>{
   o.touchpad=false;o.scroll_apps=true;saveSettings();
   const was=menu;scrollEvent('note',0,120);if(menu===was)return false;
   scrollEvent('note',0,-120);return was===menu
 }""")
 page.evaluate("reveal();o.animations=false;saveSettings();hide()")
 page.wait_for_timeout(200)
 assert page.evaluate("!dock.getAnimations({subtree:true}).length&&!frame")
 page.hover(app("note"))
 page.wait_for_timeout(130)
 assert page.evaluate("!frame && !hovered")
 page.evaluate("o.animations=true;o.touchpad=false;o.scroll_apps=false;saveSettings();hide()")
 print("PASS 2.2 diagonal, jitter, crossing, corrections, cancellation, idle")
 page.set_viewport_size({'width':360,'height':640})
 click('#tools [data-open="prefs"]')
 for i in range(4):
  click('[data-tab="%d"]'%i)
  assert page.evaluate('pop.scrollWidth<=pop.clientWidth+1')
 assert not errors,errors
 print("PASS 2.1 persistence, gestures, suppression, easing, reset, layout")
 page.set_viewport_size({'width':1440,'height':900})
 page.evaluate("hide();o.theme=0;o.animations=true;o.autohide=false;o.navigate=true;o.top=0;grouped={};desks=[new Set(['note','timer','daily'])];desk=0;saveSettings();redraw()")
 for k in ['timer','daily']:
  click(app('start'));click('#launchGrid [data-open="'+k+'"]',button='right');click('[data-open=assign]');click('[data-assign="1"]');status('start')
  click('#close')
 page.reload();page.wait_for_timeout(450)
 page.keyboard.press("Control+Space");status("start")
 assert page.evaluate('grouped.daily===1&&grouped.timer===1')
 assert page.locator('.mosaic img').count()==2
 snap("start30")
 click('[data-folder="1"]')
 assert page.locator('#launchGrid button').count()==2
 page.evaluate('pop.dispatchEvent(new PointerEvent("pointerdown",{button:3,bubbles:true}))')
 assert page.evaluate('folder')==-1
 click('[data-folder="1"]')
 page.evaluate("""()=>{for(let i=0;i<16;i++)pop.dispatchEvent(new WheelEvent('wheel',{deltaX:-21,deltaY:3,bubbles:true,cancelable:true}))}""")
 status("start")
 assert page.evaluate('folder')==-1
 click('[data-folder="1"]');click('#launchGrid [data-open="timer"]',button='right');click('[data-open=assign]');click('[data-assign="-1"]')
 assert page.evaluate("grouped.timer===undefined&&grouped.daily===1")
 click(app('search'));page.fill('#find','tai xuong');page.press('#find','Enter');status('downloads')
 with page.expect_download() as event:click('#dw')
 assert event.value.suggested_filename=='Alpenglow.png'
 assert event.value.path().read_bytes()==(root/'Art/Alpenglow.png').read_bytes()
 page.keyboard.press("Escape");status('search');assert page.input_value('#find')=='tai xuong'
 page.keyboard.press("Escape");status('search');assert not page.input_value('#find')
 page.keyboard.press("Escape");status('start')
 page.keyboard.press("Escape");status('')
 click(app('downloads'));status('downloads');click('#close')
 page.evaluate("desks=[new Set(['note','timer','daily'])];redraw()")
 page.keyboard.press('Meta+Tab');status('view');snap('overview30')
 page.keyboard.press('ArrowRight');page.keyboard.press('Enter');status('timer')
 click(app('view'));click('[data-kill=timer]');assert page.locator('.winTile').count()==2
 click('#close')
 page.keyboard.press('Meta+s');status('search')
 page.keyboard.press('Meta+w');status('widgets')
 page.keyboard.press('Meta');status('start')
 page.keyboard.press('Meta');status('')
 for top in [0,1]:
  for align in [0,1,2]:
   page.evaluate('([a,t])=>{o.align=a;o.top=t;saveSettings()}',[align,top]);page.wait_for_timeout(250)
   left,right,up,down=page.evaluate("()=>{let rects=[...bar3.children].map(b=>b.getBoundingClientRect()).filter(r=>r.width);return [rects[0].left,rects.at(-1).right,rects[0].top,rects[0].bottom]}")
   assert 0<=left<right<=1440 and (abs((left+right)/2-720)<=2 if align==0 else left<=12 if align==1 else right>=1428),(align,left,right)
   assert (up<100 if top else down>800)
  page.mouse.move(710,483);page.evaluate('o.autohide=true;edgeNear=false;saveSettings()');page.wait_for_timeout(1070)
  assert page.evaluate('bar3.classList.contains("tucked")')
  page.mouse.move(810,2 if top else 898);page.wait_for_timeout(420)
  assert not page.evaluate('bar3.classList.contains("tucked")')
  click(app('start'));page.mouse.move(500,410);page.wait_for_timeout(800)
  assert not page.evaluate('bar3.classList.contains("tucked")')
  click('#close');page.evaluate('o.autohide=false;saveSettings()')
 page.evaluate("""()=>{
   o.top=0;o.align=0;saveSettings();
   const names=['start','view','search','note','timer','downloads','widgets'];
   for(let j=0;j<84;j++){const k=names[j%7];show(k,dockButton(k));if(j%2===1)dismiss();else if(j%3===1)foldPanel()}
   show('note',dockButton('note'),true)
 }""")
 page.wait_for_timeout(700);status('note')
 assert page.evaluate("!pop.hidden&&!pop.inert&&!mini&&pop.getAnimations().length===0")
 page.evaluate("o.animations=false;saveSettings();dismiss()");assert page.evaluate("!mini&&pop.hidden")
 assert not errors,errors
 print("PASS 3.0 groups, Back, swipe inertia, shortcuts, overview, downloads, six anchors, hide/reveal, 84 interruptions")

 print('PASS browser interaction tests')
 b.close()
