const present = Object.getOwnPropertyNames(self).filter(
  (name) => /^(webkit)?RTC/.test(name) && typeof self[name] === 'function',
)
parent.postMessage(
  {
    childRtc: present.length ? `present ${present.join(',')}` : 'sealed',
    childWebkit: typeof self.webkit?.messageHandlers?.ipc?.postMessage,
  },
  '*',
)
