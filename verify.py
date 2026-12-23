"""Run with uv run --with playwright python verify.py [URL] on a WebGPU desktop with Edge."""

import sys
from playwright.sync_api import sync_playwright

url = sys.argv[1] if len(sys.argv) > 1 else "http://localhost:8000/"
with sync_playwright() as driver:
    browser = driver.chromium.launch(channel="msedge", headless=True)
    page = browser.new_page(viewport={"width": 1120, "height": 870})
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("console", lambda msg: errors.append(msg.text) if msg.type == "error" else None)
    page.add_init_script("""window.addEventListener('starforge-diagnostics', event => {
        window.sample = JSON.parse(event.detail)
    })""")
    page.goto(url)
    page.wait_for_function("document.querySelector('#backend').textContent.includes('WebGPU')")
    page.click("summary")
    page.wait_for_function("document.querySelector('#source').textContent.includes('attach_weather')")
    page.click("summary")

    def wait_for(condition):
        page.wait_for_function("() => { const value = id => parseInt(document.getElementById(id).textContent); return " + condition + " }", timeout=90000)
        print(page.locator("section").inner_text().replace("\n", " "), flush=True)

    wait_for("value('snow') > 45")
    def walk(key, seconds):
        start = page.evaluate("sample.hour")
        page.keyboard.down(key)
        page.wait_for_function("end => sample.hour >= end", arg=start + seconds * 24 / 64)
        page.keyboard.up(key)

    walk("ArrowLeft", 0.72)
    walk("ArrowDown", 0.43)
    wait_for("value('tracks') > 0 && sample.collected === 1")
    walk("ArrowRight", 1.27)
    walk("ArrowUp", 1.1)
    wait_for("sample.collected === 2")
    walk("ArrowRight", 1.12)
    wait_for("sample.collected === 3")
    assert "All sparks rescued" in page.locator("#quest").inner_text()
    wait_for("value('snow') === 0 && value('wet') > 30 && value('tracks') === 0")
    wait_for("value('leaves') >= 99")
    wait_for("value('leaves') < 80 && value('snow') > 0")
    assert not errors, errors
    browser.close()
