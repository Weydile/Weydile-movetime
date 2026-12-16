from playwright.sync_api import sync_playwright

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path="/usr/bin/chromium")
    p = browser.new_page(viewport={"width": 910, "height": 680})
    errors=[]
    p.on("pageerror",lambda e: errors.append(e))
    p.add_init_script("""
    window.loadState=async()=>localStorage.state||'null'
    window.saveState=async data=>localStorage.state=data
    window.overlay=(...args)=>window.last=args
    window.now=new Date(2026,4,3,23,55).getTime()
    Date.now=()=>now
    """)
    p.route("http://localhost/", lambda route: route.fulfill(path="index.html",content_type="text/html"))
    p.goto("http://localhost/")
    p.set_default_timeout(2000)
    def check(selector,value):
        assert p.inner_text(selector)==value, (selector,p.inner_text(selector),value)
    def advance(seconds):
        p.evaluate(f'now+={seconds*1000}; tick()')
    check('#clock','45:00')
    p.screenshot(path='/tmp/start.png')
    p.click('#pause')
    advance(120)
    check('#clock','45:00')
    p.click('#pause')
    p.click('#start')
    p.click('#choices button:has-text("Отжимания")')
    p.fill('#reps','17')
    advance(32)
    p.click('#log .primary')
    check('#push','17')
    p.reload()
    check('#push','17')
    p.click('nav [data-page=settings]')
    p.fill('[name=interval]','1')
    p.fill('[name=from]','23:00')
    p.fill('[name=until]','01:00')
    p.fill('[name=custom]','Выпады')
    p.click('#prefs button')
    advance(60)
    assert p.evaluate('last')==[True,True,True]
    p.screenshot(path='/tmp/rest.png')
    p.click('#later')
    check('#clock','05:00')
    assert p.evaluate('last')==[False,False,False]
    advance(300)
    p.click('#skip')
    check('#miss','1')
    check('#total','0')
    check('#push','0')
    advance(60)
    p.click('#log .primary')
    check('#total','1')
    advance(3600)
    check('#caption','Тихие часы до 23:00')
    p.click('nav [data-page=history]')
    assert '× 17' in p.inner_text('#records')
    p.click('nav [data-page=today]')
    p.click('#start')
    p.click('#choices button:has-text("Выпады")')
    p.fill('#reps','8')
    p.fill('#seconds','75')
    p.fill('#note','<b>левая</b>')
    p.click('#log .primary')
    assert '01:15' in p.inner_text('#recent')
    assert '<b>левая</b>' in p.inner_text('#recent')
    check('#total','2')
    assert not errors,errors
    print("OK")
    browser.close()
