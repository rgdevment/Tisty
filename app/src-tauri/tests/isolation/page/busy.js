// A plugin that never yields its thread: the window must keep its own clock meanwhile.
window.parent.postMessage({ busy: 'start' }, '*')
const from = Date.now()
while (Date.now() < from + 4000) {}
window.parent.postMessage({ busy: 'end', from, to: Date.now() }, '*')
