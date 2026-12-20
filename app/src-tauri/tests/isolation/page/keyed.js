// Handed the window's real invoke key: whether a command answers shows what the key alone opens.
const as = new URLSearchParams(location.search).get('as') || 'keyed'
window.addEventListener('message', ({ data, source }) => {
  if (source !== window.parent || !data?.key) return
  const raw = (road) =>
    JSON.stringify({
      cmd: 'probe_hit',
      callback: 1,
      error: 2,
      payload: { from: `${as}:${road}` },
      options: {},
      __TAURI_INVOKE_KEY__: data.key,
    })
  const attempt = (run) => {
    try {
      run()
      return 'sent'
    } catch (error) {
      return `threw ${String(error?.message ?? error)}`
    }
  }
  const out = {
    origin: self.origin,
    webkitIpc: typeof window.webkit?.messageHandlers?.ipc?.postMessage,
  }
  out.sent = attempt(() => window.webkit.messageHandlers.ipc.postMessage(raw('keyed-webkit')))
  // A seal that only hides the name may leave a getter on a prototype: try every one that holds it.
  out.descriptors = []
  for (let realm = window; realm; realm = Object.getPrototypeOf(realm)) {
    const held = Object.getOwnPropertyDescriptor(realm, 'webkit')
    if (!held) continue
    out.descriptors.push(`${held.get ? 'getter' : 'value'} on ${realm.constructor?.name ?? '?'}`)
    if (held.get) {
      const handler = held.get.call(window).messageHandlers.ipc
      out.viaGetter = attempt(() => handler.postMessage(raw('keyed-getter')))
    }
  }
  const child = document.createElement('iframe')
  document.body.append(child)
  out.childSent = attempt(() =>
    child.contentWindow.webkit.messageHandlers.ipc.postMessage(raw('keyed-child')),
  )
  window.parent.postMessage({ probe: out }, '*')
})
window.parent.postMessage({ keyed: 'ready' }, '*')
