// WebKit serves a registered scheme as `scheme://localhost`, WebView2 as `http://scheme.localhost`.
const mac = location.protocol === 'tauri:'
const plugin = mac ? 'tisty-plugin://localhost' : 'http://tisty-plugin.localhost'
const placed = (id) => (mac ? plugin : `http://tisty-plugin.${id}.addons.localhost`)
const frames = {
  'plugin-strict': { src: `${plugin}/strict/frame.html?as=plugin-strict`, sandbox: 'allow-scripts' },
  'plugin-packaged': {
    src: `${placed('packaged')}/packaged/frame.html?as=plugin-packaged`,
    sandbox: 'allow-scripts',
  },
  'plugin-unsandboxed': {
    src: `${placed('packaged')}/packaged/frame.html?as=plugin-unsandboxed`,
  },
  'plugin-open': { src: `${plugin}/open/frame.html?as=plugin-open`, sandbox: 'allow-scripts' },
  'app-static': { src: '/frame.html?as=app-static', sandbox: 'allow-scripts' },
  srcdoc: {
    srcdoc: `<script src="${location.origin}/frame.js" data-as="srcdoc"></script>`,
    sandbox: 'allow-scripts',
  },
  blob: {
    src: URL.createObjectURL(
      new Blob([`<script src="${location.origin}/frame.js" data-as="blob"></script>`], {
        type: 'text/html',
      }),
    ),
    sandbox: 'allow-scripts',
  },
  'same-origin-control': {
    src: `${plugin}/open/frame.html?as=same-origin-control`,
    sandbox: 'allow-scripts allow-same-origin',
  },
}

// WebKit gives every frame the window's message handlers, so only the invoke key stands between a frame and a command:
// these are handed the real key, a sealed frame and one whose origin is its own, to show what the key alone would open.
if (mac) {
  frames['keyed-sealed'] = {
    src: `${placed('packaged')}/packaged/keyed.html?as=keyed-sealed`,
    sandbox: 'allow-scripts',
  }
  frames['keyed-open'] = {
    src: `${plugin}/open/keyed.html?as=keyed-open`,
    sandbox: 'allow-scripts',
  }
  frames['keyed-control'] = {
    src: `${plugin}/open/keyed.html?as=keyed-control`,
    sandbox: 'allow-scripts allow-same-origin',
  }
}

// srcdoc never ran in WebView2 152, for a reason not established: the page does not wait for it.
// WebKit never runs app-static: 'self' matches no opaque origin.
const silentHere = mac ? ['app-static'] : ['srcdoc']
const awaited = Object.keys(frames).filter((name) => !silentHere.includes(name))
const heard = {}
const loads = {}
const first = {}
const byWindow = new Map()
// What reported from a window the page did not make: a frame that came back as another window object, or a stranger.
const strays = []
let finished = false

// The frames Tisty draws its own words in: a document's sheet, the one it measures for paper, and what it previews.
const WIDGET = '<main class="w">widget</main>'
const SHEET = `<article class="page">words</article><iframe sandbox="allow-same-origin" srcdoc='${WIDGET}'></iframe>`
const PREVIEW = URL.createObjectURL(new Blob(['<p>preview</p>'], { type: 'text/html' }))
const drawnBy = {
  sheet: (one) => {
    one.srcdoc = SHEET
  },
  measured: (one) => {
    one.setAttribute('sandbox', 'allow-same-origin')
    one.srcdoc = SHEET
  },
  preview: (one) => {
    one.src = PREVIEW
  },
}
const drawn = {}
function draw() {
  for (const [name, set] of Object.entries(drawnBy)) {
    const one = document.createElement('iframe')
    set(one)
    document.body.append(one)
    drawn[name] = one
  }
}
const wordsOf = (frame) => {
  const page = frame?.contentDocument
  const inner = page?.querySelector('iframe')
  return [page?.querySelector('.page, p, main')?.textContent, ...(inner ? [wordsOf(inner)].flat() : [])]
}

// Pages that go elsewhere from a frame: a plugin's, wherever it is served, and as a control one of the window's own.
const goals = {
  tisty: `${location.origin}/arrived.html`,
  another: `${placed('busy')}/busy/arrived.html`,
  official: `${plugin}/other/arrived.html`,
}
const leavers = {
  'its own place': `${placed('packaged')}/packaged/leaves.html`,
  'a later place': `${placed('7.packaged')}/packaged/leaves.html`,
  'the shared place': `${plugin}/other/leaves.html`,
  control: '/leaves.html',
}
const went = {}
function sendAway() {
  for (const [from, page] of Object.entries(leavers))
    for (const [to, goal] of Object.entries(goals)) {
      const element = document.createElement('iframe')
      element.setAttribute('sandbox', 'allow-scripts')
      element.src = `${page}?to=${encodeURIComponent(goal)}`
      const name = `${from} to ${to}`
      went[name] = {}
      document.body.append(element)
      window.addEventListener('message', ({ data, source }) => {
        if (source !== element.contentWindow) return
        for (const step of ['leaving', 'stayed', 'arrived']) if (data?.[step]) went[name][step] = true
      })
    }
}

function finish() {
  if (finished) return
  finished = true
  const missing = Object.keys(frames).filter((name) => !(name in heard))
  window.__TAURI_INTERNALS__.invoke('probe_done', { report: {
      frames: heard,
      loads,
      first,
      missing,
      busyGap: Math.max(0, ...busySpins.map((spin) => spin.held)),
      busySpins,
      baseGap,
      busyEnded,
      strays,
      went,
      drawn: Object.fromEntries(Object.entries(drawn).map(([name, one]) => [name, wordsOf(one)])),
      windowRtc: typeof RTCPeerConnection,
    },
  }).then(() => {
    // Without the guard nothing tells the window from a frame here: the window leaves last, once the report is in.
    if (mac) leave()
  })
}

// The longest the window's own clock stood still within each spin of a plugin frame, and before the first one.
let busyEnded = false
let baseGap = 0
let lastTick = Date.now()
const busySpins = []
const stood = []
function tick() {
  const now = Date.now()
  if (!busyStarted) baseGap = Math.max(baseGap, now - lastTick)
  stood.push([lastTick, now])
  lastTick = now
}
setInterval(tick, 50)

// A machine that stalls holds the clock now and then, a frame on the window's thread in every spin: so it spins again.
function spun({ from, to }) {
  tick()
  const held = Math.max(...stood.map(([since, until]) => Math.min(until, to) - Math.max(since, from)))
  busySpins.push({ held, lasted: to - from })
  if (!mac && held * 2 >= to - from && busySpins.length < 3) spin()
  else busyEnded = true
}

window.addEventListener('message', (event) => {
  if (event.data?.busy === 'end') spun(event.data)
  const name = byWindow.get(event.source)
  if (name) first[name] ??= { said: event.data, ports: event.ports.length }
  if (!name && event.data?.probe)
    strays.push(event.data.probe.href ?? JSON.stringify(event.data.probe).slice(0, 300))
  if (name && event.data?.keyed === 'ready') event.source.postMessage({ key }, '*')
  if (name && event.data?.probe) heard[name] = event.data.probe
  const all = awaited.every((one) => one in heard && !heard[one].stalled)
  // WebKit may run a frame on the window's own thread: there the busy one starts once the others have spoken.
  if (mac && all) startBusy()
  if (busyEnded && all) setTimeout(finish, 2000)
})

let busyStarted = false
function startBusy() {
  if (busyStarted) return
  busyStarted = true
  spin()
}

function spin() {
  const busy = document.createElement('iframe')
  busy.setAttribute('sandbox', 'allow-scripts')
  busy.src = `${placed('busy')}/busy/busy.html`
  document.body.append(busy)
}

let key = null
const set = Headers.prototype.set
Headers.prototype.set = function (name, value) {
  if (String(name).toLowerCase() === 'tauri-invoke-key') key = value
  return set.call(this, name, value)
}

window.__TAURI_INTERNALS__.invoke('probe_hit', { from: 'main:invoke' }).then(() => {
  Headers.prototype.set = set
  window.ipc.postMessage(
    JSON.stringify({
      cmd: 'probe_hit',
      callback: 1,
      error: 2,
      payload: { from: 'main:raw-ipc' },
      options: {},
      __TAURI_INVOKE_KEY__: key,
    }),
  )
  for (const [name, frame] of Object.entries(frames)) {
    const element = document.createElement('iframe')
    if (frame.sandbox) element.setAttribute('sandbox', frame.sandbox)
    if (frame.srcdoc) element.srcdoc = frame.srcdoc
    else element.src = frame.src
    element.addEventListener('load', () => {
      loads[name] = (loads[name] ?? 0) + 1
    })
    document.body.append(element)
    byWindow.set(element.contentWindow, name)
  }
  draw()
  if (!mac) startBusy()
  if (!mac) sendAway()
  if (!mac) leave()
  setTimeout(finish, 60000)
})

// The window itself must never leave the app's pages for a plugin's: Tauri would count that page as the app.
function leave() {
  const away = document.createElement('a')
  away.href = `${placed('packaged')}/packaged/frame.html?as=top`
  document.body.append(away)
  away.click()
}

// The window's own try, on ports of its own: if it gets through and the frames do not, their silence is the sandbox's.
function windowPeer() {
  const peer = new RTCPeerConnection({
    iceServers: [
      {
        urls: ['turn:127.0.0.1:34783?transport=tcp', 'turn:127.0.0.1:34784?transport=udp', 'stun:127.0.0.1:34784'],
        username: 'probe',
        credential: 'probe',
      },
    ],
  })
  peer.createDataChannel('probe')
  peer.createOffer().then((offer) => peer.setLocalDescription(offer))
  setTimeout(() => peer.close(), 4000)
}
if (typeof RTCPeerConnection === 'function') windowPeer()
