;(() => {
  'use strict'
  if (self.origin !== 'null' || self.parent === self || self.location.protocol === 'about:') return
  const { port1, port2 } = new self.MessageChannel()
  self.parent.postMessage('tisty-keys', '*', [port2])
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

  const real = (event) => event.isTrusted
  const acted = () => apply(say, port1, ['acted'])
  const idle = (key) =>
    key === 'Escape' || key === 'Shift' || key === 'Control' || key === 'Alt' || key === 'AltGraph' || key === 'Meta'

  port1.onmessage = (event) => {
    list = apply(dataOf, event, [])
  }
  self.addEventListener(
    'keydown',
    (event) => {
      if (!real(event)) return
      const held = apply(altOf, event, []) || apply(composingOf, event, [])
      const one = held ? null : asked(event)
      if (!one || written(event, one.keeps)) {
        if (!apply(repeatOf, event, []) && !idle(apply(keyOf, event, []))) acted()
        return
      }
      apply(preventDefault, event, [])
      apply(stopImmediatePropagation, event, [])
      if (!apply(repeatOf, event, [])) apply(say, port1, [one.name])
    },
    true,
  )
  self.addEventListener(
    'pointerup',
    (event) => {
      if (real(event)) acted()
    },
    true,
  )
})()
