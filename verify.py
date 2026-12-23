"""Run with uv run --with playwright python verify.py [URL] on a WebGPU desktop with Edge."""

import json
import sys
from pathlib import Path

from playwright.sync_api import sync_playwright

url = sys.argv[1] if len(sys.argv) > 1 else "http://localhost:8000/"
with sync_playwright() as driver:
    browser = driver.chromium.launch(channel="msedge", headless=True)
    page = browser.new_page(viewport={"width": 1120, "height": 870})
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on(
        "console", lambda msg: errors.append(msg.text) if msg.type == "error" else None
    )
    page.add_init_script("""window.addEventListener('starforge-diagnostics', event => {
        window.sample = JSON.parse(event.detail)
        window.peakParticles = Math.max(window.peakParticles || 0, sample.particles)
        if (sample.lightning > 0.2 && !window.flashing) window.strikes = (window.strikes || 0) + 1
        window.flashing = sample.lightning > 0.2
    })""")
    page.add_init_script("""{
        window.playback = []
        const play = HTMLMediaElement.prototype.play
        HTMLMediaElement.prototype.play = function(...args) {
            this.addEventListener("playing", () => {
                if (this instanceof HTMLAudioElement) {
                    playback.push({sound:this, hour:window.sample?.hour})
                }
            }, {once:true})
            return play.apply(this,args)
        }
    }""")
    page.goto(url)
    page.wait_for_function(
        "document.querySelector('#backend').textContent.includes('WebGPU')"
    )
    root = Path(__file__).resolve().parent
    functions = json.loads((root / "docs/guide.json").read_bytes())
    script = (root / "author/frostlight.py").read_text(encoding="utf-8").splitlines()
    page.wait_for_selector('[data-topic="seasons"][aria-pressed=true]')
    for topic, method in {
        "seasons": "attach_weather",
        "daylight": "solar_cycle",
        "companion": "attach_point_light_animation",
        "shadows": "attach_light_bounce",
        "surface": "attach_sprite_relief",
        "sparks": "pickup_radius",
        "garden": "plant",
        "autumn": "particle_emitter",
        "storm": "puddle",
        "soundtrack": "scene_audio",
    }.items():
        page.locator(f'[data-topic="{topic}"]').click()
        entry = functions[topic]
        page.wait_for_function(
            "t => Math.abs(((sample.hour+10)%24)*64/24 - t) < 0.7",
            arg=entry["preview"]["seconds"],
            timeout=4500,
        )
        start = entry["line"]
        end = start + len(entry["code"].splitlines()) - 1
        text = page.locator("#source").text_content()
        assert text == "\n".join(script[start - 1 : end]) == entry["code"]
        assert method in text
        assert (
            page.locator("#github").get_attribute("href").endswith(f"#L{start}-L{end}")
        )
        assert page.evaluate("document.body.scrollWidth <= innerWidth")

    def jump(key, condition):
        page.locator(f'[data-jump="{key}"]').click()
        page.wait_for_function(condition, timeout=6000)
        print(key, page.locator("section").inner_text().replace("\n", " "), flush=True)

    jump("thaw", "sample.snow > 0.5 && sample.wetness > 0.12")
    jump("garden", "sample.growth > 0.35")
    jump("storm", "sample.rain === 1 && sample.lightning > 0.35")
    jump("autumn", "sample.leaf_kicks > 0 && sample.particles > 0")
    jump("seasons", "sample.snowfall > 0 && sample.tracks > 0")
    page.locator('[data-topic="sparks"]').click()
    page.wait_for_function("sample.collected === 3", timeout=9000)
    jump("garden", "sample.growth > 0.25 && sample.collected === 3")
    page.reload()
    page.wait_for_function("window.sample && sample.collected === 0")
    page.locator('[data-topic="sparks"]').click()
    page.keyboard.down("ArrowRight")
    page.wait_for_timeout(240)
    page.keyboard.up("ArrowRight")
    page.wait_for_timeout(1200)
    assert page.evaluate("sample.collected") == 0
    page.reload()
    page.wait_for_function("window.sample && sample.snowfall>0")
    page.locator("canvas").click(position={"x": 12, "y": 12})
    page.wait_for_function(
        "playback.some(x => x.sound.loop && x.sound.currentTime > 0)"
    )

    def wait_for(condition):
        page.wait_for_function(
            "() => { const value = id => parseInt(document.getElementById(id).textContent); return "
            + condition
            + " }",
            timeout=90000,
        )
        print(
            page.locator("section").inner_text().replace("\n", " "),
            page.locator("#quest").inner_text(),
            flush=True,
        )

    wait_for("value('snow') > 45")

    def walk(key, seconds):
        start = page.evaluate("sample.hour")
        page.keyboard.down(key)
        page.wait_for_function(
            "end => sample.hour >= end", arg=start + seconds * 24 / 64
        )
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
    wait_for("sample.snow > 0.95 && sample.snowfall === 0")
    wait_for("value('snow') === 0 && value('wet') > 30 && value('tracks') === 0")
    wait_for("sample.growth > 0.95")
    wait_for("sample.rain === 1 && sample.wetness > 0.7")
    wait_for("value('leaves') >= 99")
    assert page.evaluate("window.strikes") == 2
    walk("ArrowLeft", 0.85)
    wait_for("sample.leaf_kicks > 0 && peakParticles > 0")
    wait_for("value('leaves') < 80 && value('snow') > 0")
    sounds = page.evaluate("""playback.map(({sound,hour})=>({
        hour, duration:sound.duration, loop:sound.loop, ended:sound.ended, muted:sound.muted,
        volume:sound.volume, time:sound.currentTime, paused:sound.paused
    }))""")
    print("Playback", sounds, flush=True)
    theme = [s for s in sounds if s["loop"]]
    thunder = [s for s in sounds if not s["loop"]]
    assert len(theme) == 1 and theme[0]["duration"] == 12 and not theme[0]["paused"]
    assert len(thunder) == 2 and all(s["ended"] for s in thunder)
    for sound, strike in zip(thunder, (38.4, 43.6)):
        elapsed = ((sound["hour"] - 14) % 24) * 64 / 24
        assert (
            abs(elapsed - strike - 0.85) < 0.5 and abs(sound["duration"] - 4.8) < 0.01
        )
    assert all(s["volume"] > 0 and not s["muted"] for s in sounds)
    assert not errors, errors
    browser.close()
