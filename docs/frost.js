const $ = selector => document.querySelector(selector)
const video = $('video'), canvas = $('canvas'), ctx = canvas.getContext('2d')
const scrub = $('input'), buttons = [...document.querySelectorAll('nav button')]
const pairs = [
  [0,3,'Radial light','Full lighting','Follow the blue wisp past the rocks. Drag across the scene to compare all three effects with radial light alone.'],
  [0,1,'Radial light','Soft shadows','Watch the shadows turn behind the boulders beside the pond. Drag the divider across the wisp.'],
  [1,2,'Flat surface','Sprite relief','Look along the cobbles and snowy roofs. Surface normals turn toward the light and pick up small highlights.'],
  [2,3,'Direct light','One bounce','Look for a subtle blue lift in the snow beside the rocks. Pause and slide the divider across the glow.']
]
let mode = 0, split = false, position = 0.5, ready = false
function paint() {
  if (!ready || video.readyState < 2) return
  const cut = split ? Math.round(768 * position) : 0
  const draw = (tile,x,width) => {
    if (width) ctx.drawImage(video,(tile%2)*768+x,Math.floor(tile/2)*432,width,432,x,0,width,432)
  }
  draw(pairs[mode][0],0,cut)
  draw(pairs[mode][1],cut,768-cut)
  const n = Math.min(119,Math.floor(video.currentTime*15))
  scrub.value = n
  $('output').value = String(n+1).padStart(3,'0')+' / 120'
}
function compare(on) {
  split = on
  $('#compare').setAttribute('aria-pressed',on)
  $('#before').hidden = $('#divider').hidden = !on
  $('#divider').style.left = position*100+'%'
  paint()
}
buttons.forEach((button,i) => button.onclick = () => {
  mode = i
  buttons.forEach((b,j)=>b.setAttribute('aria-pressed',j===i))
  $('#before').textContent = pairs[i][2]
  $('#after').textContent = pairs[i][3]
  $('#hint').textContent = pairs[i][4]
  position = 0.5
  compare(i!==0)
})
buttons[0].click()
$('#compare').onclick = () => compare(!split)
const figure = $('figure')
function move(e) {
  const r = figure.getBoundingClientRect()
  position = Math.max(0.02,Math.min(0.98,(e.clientX-r.left)/r.width))
  compare(true)
}
figure.onpointerdown = e => { figure.setPointerCapture(e.pointerId); move(e) }
figure.onpointermove = e => { if (figure.hasPointerCapture(e.pointerId)) move(e) }
video.onpause = () => { $('#pause').textContent = 'Play' }
video.onplay = () => { $('#pause').textContent = 'Pause' }
function play() {
  video.play().catch(()=>{ $('#pause').textContent = 'Play' })
}
$('#pause').onclick = () => video.paused ? play() : video.pause()
scrub.oninput = () => {
  video.pause()
  video.currentTime = (Number(scrub.value)+0.1)/15
}
video.onseeked = paint
function start() {
  if (ready) return
  ready = true
  scrub.disabled = false
  $("#pause").disabled = false
  paint()
  if (video.requestVideoFrameCallback) {
    const next = () => { paint(); video.requestVideoFrameCallback(next) }
    video.requestVideoFrameCallback(next)
  } else video.ontimeupdate = paint
  if (matchMedia('(prefers-reduced-motion: reduce)').matches) $('#pause').textContent = 'Play'
  else play()
}
video.onloadeddata = start
if (video.readyState >= 2) start()
function unavailable() {
  $('#hint').textContent = 'The capture could not play here. The still shows the full lighting pass.'
  document.querySelectorAll('button,input').forEach(b=>b.disabled=true)
}
video.onerror = unavailable
if (video.error) unavailable()

// A blob keeps frame seeking available even on servers without byte ranges.
scrub.disabled = true
$('#pause').disabled = true
async function loadCapture() {
  const file = video.canPlayType('video/webm; codecs="vp9"') ? 'vale.webm' : 'vale.mp4'
  const response = await fetch(file)
  if (!response.ok) throw new Error(response.statusText)
  video.src = URL.createObjectURL(await response.blob())
}
loadCapture().catch(unavailable)
