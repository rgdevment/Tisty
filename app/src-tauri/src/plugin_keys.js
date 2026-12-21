;(() => {
  // Strict, so no function of the plugin's can reach these through its caller and hand them a key pressed before.
  'use strict'
  // A plugin's frame hears the keys pressed in it and Tisty's window does not. This runs before anything of the plugin's,
  // so what is read here is taken now: the plugin shares these globals and may change any of them later.
  if (self.origin !== 'null' || self.parent === self || self.location.protocol === 'about:') return
  // Said before the plugin can say anything: the window listens to the first message of each frame and to no other. First here
  // too, so whatever fails below leaves the frame with no shortcuts and never the plugin with its turn to speak.
  const { port1, port2 } = new self.MessageChannel()
  self.parent.postMessage('tisty-keys', '*', [port2])
  // What tells a key pressed from one made has to be the event's own and beyond any change.
  const trust = Reflect.getOwnPropertyDescriptor(new self.Event('keydown'), 'isTrusted')
  if (!trust || trust.configurable) return
  const apply = Reflect.apply
  const getter = (of, name) => Reflect.getOwnPropertyDescriptor(of.prototype, name).get
  const KEYS = self.KeyboardEvent
  const keyOf = getter(KEYS, 'key')
  const codeOf = getter(KEYS, 'code')
  const shiftOf = getter(KEYS, 'shiftKey')
  const ctrlOf = getter(KEYS, 'ctrlKey')
  const metaOf = getter(KEYS, 'metaKey')
  const altOf = getter(KEYS, 'altKey')
  const repeatOf = getter(KEYS, 'repeat')
  const composingOf = getter(KEYS, 'isComposing')
  const dataOf = getter(self.MessageEvent, 'data')
  const editableOf = getter(self.HTMLElement, 'isContentEditable')
  const nameOf = getter(self.Element, 'localName')
  const { preventDefault, stopImmediatePropagation, composedPath } = self.Event.prototype
  const say = self.MessagePort.prototype.postMessage
  const letterAt = String.prototype.charCodeAt

  let list = []
  // Where a key writes no Latin letter, the one printed on it counts, as in Tisty's own window.
  const elsewhere = (key) => {
    if (key.length !== 1) return false
    const at = apply(letterAt, key, [0])
    return at >= 0x370 && (at < 0x1e00 || at > 0x1eff)
  }
  const asked = (event) => {
    const key = apply(keyOf, event, [])
    const code = apply(codeOf, event, [])
    const shift = apply(shiftOf, event, [])
    const ctrl = apply(ctrlOf, event, [])
    const meta = apply(metaOf, event, [])
    for (let at = 0; at < list.length; at += 1) {
      const one = list[at]
      const held = one.command === 'none' ? !ctrl && !meta : meta || (ctrl && one.command === 'ctrl')
      if (!held || (one.shift !== null && one.shift !== shift)) continue
      if (key === one.lower || key === one.upper || (one.printed && code === one.code && elsewhere(key))) return one
    }
    return null
  }
  // Words being written keep their own keys.
  const written = (event, keeps) => {
    if (keeps === 'nowhere') return false
    try {
      const at = apply(composedPath, event, [])[0]
      const name = apply(nameOf, at, [])
      if (name === 'input' || name === 'textarea' || name === 'select') return keeps === 'fields'
      return apply(editableOf, at, [])
    } catch {
      return false
    }
  }

  port1.onmessage = (event) => {
    list = apply(dataOf, event, [])
  }
  self.addEventListener(
    'keydown',
    (event) => {
      if (!event.isTrusted || apply(altOf, event, []) || apply(composingOf, event, [])) return
      const one = asked(event)
      if (!one || written(event, one.keeps)) return
      apply(preventDefault, event, [])
      apply(stopImmediatePropagation, event, [])
      if (!apply(repeatOf, event, [])) apply(say, port1, [one.name])
    },
    true,
  )
})()
