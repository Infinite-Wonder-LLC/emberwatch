const $ = selector => document.querySelector(selector)
const canvas = $('canvas'), ctx = canvas.getContext('2d')
const slider = $('input[type=range]'), cycle = $('#cycle'), quest = $('#quest')
const buttons = [...document.querySelectorAll('[aria-label="Weather"] button')]
const seasons = [...document.querySelectorAll('[aria-label="Season"] button')]
let season = 0
let weather = 0, minute = +slider.value, running = true, target = null
const keys = new Set()
buttons.forEach((button, i) => button.onclick = () => {
  weather = i
  buttons.forEach(b => b.setAttribute('aria-pressed', b === button))
})
seasons.forEach((button, i) => button.onclick = () => {
  season = i
  seasons.forEach(b => b.setAttribute('aria-pressed', b === button))
  buttons[i === 0 ? 3 : 0].click()
})
seasons[0].click()
function clock(on) {
  running = on
  cycle.textContent = on ? 'Pause clock' : 'Run clock'
}
cycle.onclick = () => clock(!running)
slider.oninput = () => { minute = +slider.value; clock(false) }
window.onkeydown = e => {
  if (e.target === slider && e.key.startsWith('Arrow')) return
  if (['ArrowLeft','ArrowRight','KeyA','KeyD','KeyW','KeyS','ArrowUp','ArrowDown'].includes(e.code)) {
    e.preventDefault()
    keys.add(e.code)
  }
}
window.onkeyup = e => keys.delete(e.code)
window.onblur = () => { keys.clear(); target = null }
function aim(e) {
  const r = canvas.getBoundingClientRect()
  target = [(e.clientX-r.left)*480/r.width,(e.clientY-r.top)*270/r.height]
}
canvas.onpointerdown = e => { canvas.setPointerCapture(e.pointerId); aim(e) }
canvas.onpointermove = e => { if (canvas.hasPointerCapture(e.pointerId)) aim(e) }
canvas.onlostpointercapture = () => { target = null }
async function start() {
  const res = await fetch('emberwatch.wasm?v=2')
  if (!res.ok) throw Error(res.status)
  const {instance:{exports:g}} = await WebAssembly.instantiate(await res.arrayBuffer())
  $('#restart').onclick = () => g.reset()
  let prev = performance.now(), t = 0, last = -1
  function draw(now) {
    const dt = Math.min(0.08,(now-prev)/1000)
    prev = now
    t += dt
    if (running) minute = (minute + dt*6)%1440
    slider.value = Math.floor(minute)
    $('output').value = [Math.floor(minute/60),Math.floor(minute%60)].map(n=>String(n).padStart(2,'0')).join(':')
    const state = g.state()
    const axis = (plus, minus) => Number(plus.some(key=>keys.has(key))) - Number(minus.some(key=>keys.has(key)))
    let dx = axis(['ArrowRight','KeyD'],['ArrowLeft','KeyA'])
    let dy = axis(['ArrowDown','KeyS'],['ArrowUp','KeyW'])
    if (target) {
      dx = target[0] - (state & 511)
      dy = target[1] - ((state >> 9) & 511)
      if (Math.hypot(dx,dy) < 4) dx = dy = 0
    }
    const ptr = g.frame(t,dt,minute/60,weather,$('#rays').checked,dx,dy,season)
    ctx.putImageData(new ImageData(new Uint8ClampedArray(g.memory.buffer,ptr,480*270*4),480,270),0,0)
    const mask = g.state() >> 18
    if (last !== mask) {
      last = mask
      quest.textContent = mask===7 ? '✦ All three beacons lit. The village glows!' : 'Light the village · '+[1,2,4].filter(n=>mask&n).length+' / 3'
    }
    requestAnimationFrame(draw)
  }
  requestAnimationFrame(draw)
}
start().catch(e => { quest.textContent = 'Could not load the game. Check WebAssembly support and reload.'; console.error(e) })
