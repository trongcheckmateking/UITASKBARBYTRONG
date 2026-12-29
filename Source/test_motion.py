from playwright.sync_api import sync_playwright
import os
from pathlib import Path
with sync_playwright() as p:
 b=p.chromium.launch(headless=True, executable_path=os.environ.get("CHROMIUM_PATH"))
 page=b.new_page(viewport={'width':1200,'height':750},locale='vi-VN')
 page.set_default_timeout(3600)
 errors=[]
 page.on('pageerror',lambda e:errors.append(str(e)))
 page.goto((Path(__file__).resolve().parents[1]/'Chuyen-dong.html').as_uri())
 page.wait_for_timeout(300)
 assert page.eval_on_selector('#photo', """async el => {
  const img = new Image();
  img.src = getComputedStyle(el).backgroundImage.slice(5, -2);
  await img.decode();
  return img.naturalWidth > 0;
 }""")
 assert not errors,errors
 for speed in ['0.25','0.5','1']:
  page.click('[data-speed="'+speed+'"]')
  for key,done in [('Open','open'),('Minimize','min'),('Restore','open'),('Close','closed')]:
   page.click('nav [data-action="'+key+'"]');page.wait_for_function("()=>anim===null")
   assert page.evaluate('state')==done
   assert page.is_visible('#win')==(done=='open')
 print('12 actions OK')
 page.click('#app')
 page.wait_for_function('()=>anim===null')
 page.click('#zoom');assert page.evaluate("win.classList.contains('large')")
 page.click('#zoom')
 page.click('#play')
 page.wait_for_timeout(430)
 page.click('#play')
 assert not page.evaluate("playing")
 page.evaluate('''()=>{for(let j=0;j<100;j++)move(j%2?'Restore':'Minimize')}''')
 page.wait_for_timeout(400)
 assert page.evaluate("state=='open'&&!anim&&win.getAnimations().length===0")
 print('interruptions OK')
 page.hover('#app');page.wait_for_timeout(500);assert page.evaluate("getComputedStyle(document.querySelector('#peek')).opacity=='1'")
 page.mouse.move(110,310)
 for j,edge in enumerate(['left','top','right','bottom']):
  page.click('#grip');page.wait_for_timeout(245)
  assert page.evaluate('document.body.dataset.edge')==edge
  page.click('nav [data-action="Minimize"]');page.wait_for_function('()=>!anim');assert page.evaluate("state==='min'")
  page.click('nav [data-action="Restore"]');page.wait_for_function('()=>!anim');assert page.evaluate("state==='open'")
 for edge,x,y in [('left',5,352),('top',632,1),('right',1198,345),('bottom',660,749)]:
  page.hover('#grip');page.mouse.down();page.mouse.move(x,y,steps=6);page.mouse.up()
  assert page.evaluate('document.body.dataset.edge')==edge
  page.wait_for_timeout(260)
 print('PASS hover, four edges, pointer dragging and 8 side transitions')
 for w,h in [(1440,900),(780,480),(390,844),(320,580),(360,700),(620,700),(631,550),(660,846)]:
  page.set_viewport_size({'width':w,'height':h});page.wait_for_timeout(130)
  data=page.evaluate('''()=>[...document.querySelectorAll('header,nav,button,#win')].map(e=>e.getBoundingClientRect()).filter(r=>r.left<-.2||r.right>innerWidth+.2||r.bottom>innerHeight+.5).map(r=>[r.x,r.y,r.width,r.height])''')
  assert not data,(w,h,data)
 page.emulate_media(reduced_motion='reduce');page.click("nav [data-action=Minimize]")
 assert page.evaluate("!anim && state=='min'")
 assert not errors,errors
 print('PASS 8 viewports, zoom, play/stop, reduced motion')
 b.close()
