;(() => {
  if (self.origin !== 'null') return
  // The words of a shared document reach the page through these, and a link written in them would connect out.
  const TAG = /<(?=(?:link|meta|base)[\s/>])/gi
  const plain = (said) => (said === null ? '' : String(said).replace(TAG, '&lt;'))
  const written = (of, name) => {
    const was = of && Reflect.getOwnPropertyDescriptor(of.prototype, name)
    if (!was?.set) return
    Object.defineProperty(of.prototype, name, {
      ...was,
      configurable: false,
      set(said) {
        Reflect.apply(was.set, this, [plain(said)])
      },
    })
  }
  const called = (of, name, at) => {
    const was = of?.prototype[name]
    if (typeof was !== 'function') return
    Object.defineProperty(of.prototype, name, {
      value(...said) {
        if (at < said.length) said[at] = plain(said[at])
        return Reflect.apply(was, this, said)
      },
      writable: false,
      configurable: false,
    })
  }
  for (const of of [self.Element, self.ShadowRoot]) {
    written(of, 'innerHTML')
    written(of, 'outerHTML')
    called(of, 'setHTMLUnsafe', 0)
  }
  called(self.Element, 'insertAdjacentHTML', 1)
  called(self.Range, 'createContextualFragment', 0)
  called(self.DOMParser, 'parseFromString', 0)
  for (const name of ['write', 'writeln'])
    Object.defineProperty(self.Document.prototype, name, { value() {}, writable: false, configurable: false })
})()
