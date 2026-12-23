// Goes elsewhere once its page is loaded, and says so if it is still there a while later.
window.parent.postMessage({ leaving: true }, '*')
window.addEventListener('load', () =>
  setTimeout(() => {
    location.href = new URLSearchParams(location.search).get('to')
    setTimeout(() => window.parent.postMessage({ stayed: true }, '*'), 1500)
  }, 300),
)
