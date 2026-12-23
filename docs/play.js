const $ = selector => document.querySelector(selector)
const canvas = $('canvas'), ctx = canvas.getContext('2d')
const slider = $('input[type=range]'), cycle = $('#cycle'), quest = $('#quest')
const buttons = [...document.querySelectorAll('section button')].slice(0,5)
let weather = 0, minute = +slider.value, running = true, target = null
const keys = new Set()
buttons.forEach((button, i) => button.onclick = () => {
  weather = i
  buttons.forEach(b => b.setAttribute('aria-pressed', b === button))
})
buttons[0].click()
function clock(on) {
  running = on
  cycle.textContent = on ? 'Pause clock' : 'Run clock'
}
cycle.onclick = () => clock(!running)
slider.oninput = () => { minute = +slider.value; clock(false) }
window.onkeydown = e => {
  if (e.target === slider && e.key.startsWith('Arrow')) return
  if (['ArrowLeft','ArrowRight','KeyA','KeyD'].includes(e.code)) {
    e.preventDefault()
    keys.add(e.code)
  }
}
window.onkeyup = e => keys.delete(e.code)
window.onblur = () => { keys.clear(); target = null }
function aim(e) {
  const r = canvas.getBoundingClientRect()
  target = (e.clientX-r.left)*480/r.width
}
canvas.onpointerdown = e => { canvas.setPointerCapture(e.pointerId); aim(e) }
canvas.onpointermove = e => { if (canvas.hasPointerCapture(e.pointerId)) aim(e) }
canvas.onlostpointercapture = () => { target = null }
async function start() {
  const res = await fetch('emberwatch.wasm')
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
    const dx = target - (g.state() & 1023)
    const dir = target === null ? Number(keys.has('ArrowRight')||keys.has('KeyD'))-Number(keys.has('ArrowLeft')||keys.has('KeyA')) : Math.abs(dx)<3 ? 0 : Math.sign(dx)
    const ptr = g.frame(t,dt,minute/60,weather,$('#rays').checked,dir)
    ctx.putImageData(new ImageData(new Uint8ClampedArray(g.memory.buffer,ptr,480*270*4),480,270),0,0)
    const mask = g.state() >> 10
    if (last !== mask) {
      last = mask
      quest.textContent = mask===7 ? '✦ All three beacons lit. Safe passage!' : 'Light the pier · '+[1,2,4].filter(n=>mask&n).length+' / 3'
    }
    requestAnimationFrame(draw)
  }
  requestAnimationFrame(draw)
}
start().catch(e => { quest.textContent = 'Could not load the game. Check WebAssembly support and reload.'; console.error(e) })
