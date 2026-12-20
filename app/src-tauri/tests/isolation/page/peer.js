// Builds a peer against the TURN and STUN listeners the test opened, and says what the engine made of it.
;(async () => {
  const out = { origin: self.origin, failures: [] }
  const said = () => window.parent.postMessage({ peer: out }, '*')
  if (typeof RTCPeerConnection !== 'function') {
    out.did = 'absent'
    return said()
  }
  const asked = new URLSearchParams(location.search)
  const peer = new RTCPeerConnection({
    iceServers: [
      {
        urls: [
          `turn:127.0.0.1:${asked.get('tcp')}?transport=tcp`,
          `turn:127.0.0.1:${asked.get('udp')}?transport=udp`,
          `stun:127.0.0.1:${asked.get('udp')}`,
        ],
        username: 'probe',
        credential: 'probe',
      },
    ],
  })
  peer.onicecandidateerror = ({ url, errorCode, errorText }) =>
    out.failures.push(`${url} ${errorCode} ${errorText}`)
  peer.createDataChannel('probe')
  await peer.setLocalDescription(await peer.createOffer())
  await new Promise((done) => setTimeout(done, 12000))
  peer.close()
  out.did = 'tried'
  said()
})().catch((error) =>
  window.parent.postMessage({ peer: { did: `crashed ${String(error?.stack ?? error)}` } }, '*'),
)
