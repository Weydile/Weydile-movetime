"""Browser contract test with a mocked Supabase endpoint, no external traffic."""
from playwright.sync_api import sync_playwright

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path="/usr/bin/chromium")
    p = browser.new_page()
    p.set_default_timeout(4000)
    errors = []
    p.on('pageerror', lambda e: errors.append(e))
    p.add_init_script("""
    window.loadState=async()=>localStorage.state||'null'
    window.saveState=async data=>localStorage.state=data
    window.overlay=()=>{}
    """)
    p.route("http://localhost/", lambda r: r.fulfill(path="index.html", content_type="text/html"))
    rows = {}
    offline = False
    refreshes = []

    def handle(route):
        req = route.request
        assert req.headers['apikey'] == 'sb_publishable_example'
        if '/signup' in req.url or '/logout' in req.url:
            return route.fulfill(json={})
        if '/token' in req.url:
            refresh = 'refresh_token' in req.url
            if refresh:
                refreshes.append(True)
            uid = req.post_data_json['refresh_token'][4:] if refresh else req.post_data_json['email']
            return route.fulfill(json=dict(access_token='access-'+uid, refresh_token='ref-'+uid,
                                           expires_in=3600 if refresh else 5, user=dict(id=uid)))
        if offline:
            return route.abort()
        assert req.headers['accept-profile'] == 'movetime'
        account = rows.setdefault(req.headers['authorization'], {})
        if req.method == 'POST':
            assert req.headers['content-profile'] == 'movetime'
            assert 'ignore-duplicates' in req.headers['prefer']
            for row in req.post_data_json:
                account.setdefault(row['id'], row)
            return route.fulfill(status=201, body='')
        return route.fulfill(json=[] if 'id=gt.' in req.url else list(account.values()))

    p.route("https://*.supabase.co/**", handle)
    p.goto('http://localhost/')
    p.click('#start')
    p.click('#log .primary')
    p.click('#cloudTab')
    p.fill('#project', 'https://example.supabase.co')
    p.fill('#publicKey', 'sb_secret_invalid')
    p.fill('#email', 'a@example.org')
    p.fill('#password', 'test-only-password')
    p.click('#signup')
    assert 'публичный ключ' in p.inner_text('#cloudStatus')
    p.fill('#publicKey', 'sb_publishable_example')
    p.click('#signup')
    p.wait_for_selector('#cloudStatus:has-text("Подтверди")')

    def login(email, count):
        p.fill('#email', email+'@example.org')
        p.fill('#password', 'test-only-password')
        p.click('#auth .primary')
        p.wait_for_selector(f'#cloudStatus:has-text("аккаунте: {count}")')

    login('a', 0)
    assert refreshes
    p.click('#importLocal')
    p.wait_for_selector('#cloudStatus:has-text("аккаунте: 1")')
    p.click('#importLocal')
    p.wait_for_selector('#sync:enabled')
    assert len(rows['Bearer access-a@example.org']) == 1
    offline = True
    p.click('nav [data-page=today]')
    p.click('#start')
    p.fill('#note', 'pending')
    p.click('#log .primary')
    p.click('#cloudTab')
    p.wait_for_selector('#cloudStatus:has-text("В очереди: 1")')
    data = p.evaluate("localStorage.state")
    assert 'pending' in data and not any(v in data for v in ['test-only-password','access-','ref-'])
    offline = False
    p.reload()
    assert p.inner_text('#total') == '1'
    p.click('#cloudTab')
    login('b', 0)
    assert not rows['Bearer access-b@example.org']
    p.click('#logout')
    login('a', 2)
    p.click('nav [data-page=today]')
    assert p.inner_text('#total') == '2'
    assert 'pending' in p.inner_text('#recent')
    assert all(not q for q in p.evaluate("JSON.parse(localStorage.state).pending").values())
    assert not errors, errors
    browser.close()
    print('Cloud OK')
