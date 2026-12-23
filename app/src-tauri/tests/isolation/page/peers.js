// Two frames with the same page, told apart only by their origin: the control keeps one of its own, the plugin's has none.
const plugin = 'http://tisty-plugin.localhost'
const ports = new URLSearchParams(location.search)
const frames = {
  control: {
    src: `${plugin}/free/peer.html?tcp=${ports.get('tcp')}&udp=${ports.get('udp')}`,
    sandbox: 'allow-scripts allow-same-origin',
  },
  plugin: {
    src: `http://tisty-plugin.packaged.addons.localhost/packaged/peer.html?tcp=${ports.get('pluginTcp')}&udp=${ports.get('pluginUdp')}`,
    sandbox: 'allow-scripts',
  },
}
const heard = {}
const byWindow = new Map()
let finished = false

function finish() {
  if (finished) return
  finished = true
  window.__TAURI_INTERNALS__.invoke('peers_done', { report: heard })
}

window.addEventListener('message', ({ data, source }) => {
  const name = byWindow.get(source)
  if (!name || !data?.peer) return
  heard[name] = data.peer
  if (Object.keys(frames).every((one) => one in heard)) finish()
})

for (const [name, { src, sandbox }] of Object.entries(frames)) {
  const element = document.createElement('iframe')
  element.setAttribute('sandbox', sandbox)
  element.src = src
  document.body.append(element)
  byWindow.set(element.contentWindow, name)
}
setTimeout(finish, 40000)
