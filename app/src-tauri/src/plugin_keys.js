;(() => {
  'use strict'
  if (self.origin !== 'null' || self.parent === self || self.location.protocol === 'about:') return
  const { port1, port2 } = new self.MessageChannel()
  self.parent.postMessage('tisty-keys', '{{window}}', [port2])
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
  const buttonOf = getter(self.MouseEvent, 'button')
  const leftOf = getter(self.MouseEvent, 'clientX')
  const topOf = getter(self.MouseEvent, 'clientY')
  const wideOf = Reflect.getOwnPropertyDescriptor(self, 'innerWidth')?.get
  const tallOf = Reflect.getOwnPropertyDescriptor(self, 'innerHeight')?.get
  const editableOf = getter(self.HTMLElement, 'isContentEditable')
  const nameOf = getter(self.Element, 'localName')
  const { preventDefault, stopImmediatePropagation, composedPath } = self.Event.prototype
  const { dispatchEvent } = self.EventTarget.prototype
  const { toggleAttribute } = self.Element.prototype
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

  const writes = (event) => {
    try {
      const at = apply(composedPath, event, [])[0]
      const name = apply(nameOf, at, [])
      return name === 'input' || name === 'textarea' || apply(editableOf, at, [])
    } catch {
      return false
    }
  }

  const { performance: clock, navigator: { userActivation: activation } = {} } = self
  const { now } = clock
  const activeOf = activation && Reflect.getOwnPropertyDescriptor(Reflect.getPrototypeOf(activation), 'isActive')?.get
  const ACTIVE_MS = 5000

  let touched = -ACTIVE_MS
  // Over a block the menu is always Tisty's, and asking for it is no press the plugin may use.
  let menus = false
  let asking = false
  const real = (event) => event.isTrusted
  const touch = () => {
    touched = apply(now, clock, [])
  }
  const acted = () => apply(say, port1, ['acted'])
  const share = (event, placeOf, sizeOf) => (sizeOf ? apply(placeOf, event, []) / apply(sizeOf, self, []) : 0)
  const asksMenu = (event, key) => menus && (key === 'ContextMenu' || (key === 'F10' && apply(shiftOf, event, [])))
  // A step to the next button is a press, and leaves nothing done in the page.
  const stepped = () => apply(say, port1, ['stepped'])
  // Told apart from a key, which a page that took the focus by itself would hear too.
  const pressed = () => apply(say, port1, ['pressed'])
  const idle = (key) =>
    key === 'Escape' || key === 'Shift' || key === 'Control' || key === 'Alt' || key === 'AltGraph' || key === 'Meta'

  // A page that appears under a pointer at rest matches no :hover until it moves, so an attribute says it meanwhile.
  let pointed = false
  const points = (over) => {
    pointed = over
    apply(toggleAttribute, self.document.documentElement, ['data-pointed', over])
  }

  // Pressed in the window while the keys are elsewhere, and heard here as the page hears its own.
  const escaped = () =>
    apply(dispatchEvent, self.document, [
      new KEYS('keydown', { key: 'Escape', code: 'Escape', bubbles: true, cancelable: true }),
    ])

  port1.onmessage = (event) => {
    const told = apply(dataOf, event, [])
    if (told === 'menu') menus = true
    else if (told === 'escape') escaped()
    else if (told === 'over' || told === 'away') points(told === 'over')
    else list = told
  }
  self.addEventListener(
    'keydown',
    (event) => {
      if (!real(event)) return
      touch()
      const held = apply(altOf, event, []) || apply(composingOf, event, [])
      const one = held ? null : asked(event)
      if (!one || written(event, one.keeps)) {
        const key = apply(keyOf, event, [])
        if (!apply(repeatOf, event, []) && !idle(key) && !asksMenu(event, key)) (key === 'Tab' ? stepped : acted)()
        return
      }
      apply(preventDefault, event, [])
      apply(stopImmediatePropagation, event, [])
      if (!apply(repeatOf, event, [])) apply(say, port1, [one.name])
    },
    true,
  )
  self.addEventListener(
    'pointerdown',
    (event) => {
      if (!real(event)) return
      asking = false
      touch()
      pressed()
    },
    true,
  )
  self.addEventListener(
    'pointerup',
    (event) => {
      if (!real(event)) return
      touch()
      if (!asking && !(menus && apply(buttonOf, event, []) === 2)) acted()
    },
    true,
  )
  // A screen reader presses a button with no key nor pointer: its click counts if it alone can have woken the frame.
  self.addEventListener(
    'click',
    (event) => {
      if (!real(event) || apply(now, clock, []) - touched <= ACTIVE_MS) return
      if (!activeOf || !apply(activeOf, activation, [])) return
      touch()
      pressed()
      acted()
    },
    true,
  )
  const turned = (event) => {
    if (real(event)) apply(say, port1, ['turned'])
  }
  self.addEventListener('focus', turned)
  self.addEventListener('blur', turned)
  self.addEventListener(
    'contextmenu',
    (event) => {
      if (!menus || !real(event) || writes(event)) return
      asking = true
      apply(preventDefault, event, [])
      apply(stopImmediatePropagation, event, [])
      apply(say, port1, [['menu', share(event, leftOf, wideOf), share(event, topOf, tallOf)]])
    },
    true,
  )
  self.addEventListener(
    'pointermove',
    (event) => {
      if (pointed && real(event)) points(false)
    },
    true,
  )
  // Where the person left it is lost with the frame, so Tisty is told once that it moved.
  let moved = false
  self.addEventListener(
    'scroll',
    (event) => {
      if (moved || !real(event)) return
      moved = true
      apply(say, port1, ['moved'])
    },
    true,
  )
  // Heard on its way out, so the page's own parts meet the event before it is cancelled.
  self.addEventListener('contextmenu', (event) => {
    if (!writes(event)) apply(preventDefault, event, [])
  })
})()
