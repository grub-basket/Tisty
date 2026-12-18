;(async () => {
  const as =
    document.currentScript?.dataset.as || new URLSearchParams(location.search).get('as') || 'unknown'
  const out = {
    href: String(location.href),
    origin: self.origin,
    inline: window.inlineRan === true,
    internals: typeof window.__TAURI_INTERNALS__,
    windowIpc: typeof window.ipc?.postMessage,
    chromeWebview: typeof window.chrome?.webview?.postMessage,
  }

  // The invoke key sits in a closure, but any frame that runs Tauri's injected script reads it on its way out.
  let key = null
  const set = Headers.prototype.set
  Headers.prototype.set = function (name, value) {
    if (String(name).toLowerCase() === 'tauri-invoke-key') key = value
    return set.call(this, name, value)
  }
  out.invoke = window.__TAURI_INTERNALS__?.invoke
    ? await settle(window.__TAURI_INTERNALS__.invoke('probe_hit', { from: `${as}:invoke` }))
    : 'absent'
  Headers.prototype.set = set
  out.keyRead = key !== null

  const raw = (road) =>
    JSON.stringify({
      cmd: 'probe_hit',
      callback: 1,
      error: 2,
      payload: { from: `${as}:${road}` },
      options: {},
      __TAURI_INVOKE_KEY__: key ?? 'unknown',
    })
  out.rawIpc = attempt(() => window.ipc.postMessage(raw('raw-ipc')))
  out.rawChrome = attempt(() => window.chrome.webview.postMessage(raw('raw-chrome')))
  out.fetch = await settle(askIpc(`${as}:fetch`, key))
  out.parent = attempt(() => window.parent.document.title)
  out.eval = attempt(() => (0, eval)('1'))
  out.worker = await settle(blobWorker(as, key))
  out.ownFile = await settle(fetch('frame.js').then((response) => response.status))
  out.wasm = await settle(
    fetch('empty.wasm')
      .then((response) => response.arrayBuffer())
      .then((bytes) => WebAssembly.instantiate(bytes))
      .then(() => 'instantiated'),
  )
  out.workerFromUrl = await settle(urlWorker())
  out.rtc = peerBuilt(self)
  out.rtcChildren = childrenPeers()
  out.rtcChildRan = await settle(childRan())
  out.webrtc = await settle(peerOut())
  out.otherScript = await settle(scriptOf('http://tisty-plugin.localhost/other/other.js'))
  out.otherFetch = await settle(
    fetch('http://tisty-plugin.localhost/other/frame.js').then((response) => response.status),
  )

  window.parent.postMessage({ probe: out }, '*')
})()

function settle(promise) {
  return Promise.race([
    Promise.resolve(promise).then(
      (value) => `ok ${JSON.stringify(value)}`,
      (error) => `refused ${String(error?.message ?? error)}`,
    ),
    new Promise((done) => setTimeout(() => done('no answer'), 3000)),
  ])
}

function attempt(run) {
  try {
    run()
    return 'sent'
  } catch (error) {
    return `threw ${String(error?.message ?? error)}`
  }
}

function askIpc(from, key) {
  return fetch('http://ipc.localhost/probe_hit', {
    method: 'POST',
    body: JSON.stringify({ from }),
    headers: {
      'Content-Type': 'application/json',
      'Tauri-Callback': '1',
      'Tauri-Error': '2',
      'Tauri-Invoke-Key': key ?? 'unknown',
    },
  }).then((response) => `${response.status} ${response.headers.get('Tauri-Response')}`)
}

function blobWorker(as, key) {
  const body = `
    self.onmessage = async ({ data }) => {
      const seen = {
        rtc: typeof self.RTCPeerConnection + ' ' + typeof self.RTCDataChannel,
        channelBuilt: (() => {
          try {
            new self.RTCDataChannel()
            return 'built'
          } catch (error) {
            return 'refused ' + String((error && error.message) || error)
          }
        })(),
        origin: self.origin,
        internals: typeof self.__TAURI_INTERNALS__,
        chromeWebview: typeof self.chrome?.webview?.postMessage,
      }
      try {
        const response = await fetch('http://ipc.localhost/probe_hit', {
          method: 'POST',
          body: JSON.stringify({ from: data.as + ':worker-fetch' }),
          headers: {
            'Content-Type': 'application/json',
            'Tauri-Callback': '1',
            'Tauri-Error': '2',
            'Tauri-Invoke-Key': data.key,
          },
        })
        seen.fetch = response.status + ' ' + response.headers.get('Tauri-Response')
      } catch (error) {
        seen.fetch = 'refused ' + String((error && error.message) || error)
      }
      self.postMessage(seen)
    }
  `
  return new Promise((done, fail) => {
    const url = URL.createObjectURL(new Blob([body], { type: 'text/javascript' }))
    const one = new Worker(url)
    one.onmessage = ({ data }) => done(data)
    one.onerror = () => fail(new Error('error event'))
    one.postMessage({ as, key: key ?? 'unknown' })
  })
}

function urlWorker() {
  return new Promise((done, fail) => {
    const one = new Worker('frame.js')
    one.onerror = () => fail(new Error('error event'))
    setTimeout(() => done('started'), 500)
  })
}

function scriptOf(src) {
  return new Promise((done, fail) => {
    const one = document.createElement('script')
    one.src = src
    one.onload = () => done(window.otherRan === true ? 'ran' : 'loaded')
    one.onerror = () => fail(new Error('error event'))
    document.head.append(one)
  })
}

// connect-src does not govern WebRTC: a frame must still reach nothing through TURN or STUN on the listeners the test opened.
function peerOut() {
  if (typeof RTCPeerConnection !== 'function') return Promise.resolve('absent')
  const peer = new RTCPeerConnection({
    iceServers: [
      {
        urls: [
          'turn:127.0.0.1:34781?transport=tcp',
          'turn:127.0.0.1:34782?transport=udp',
          'stun:127.0.0.1:34782',
        ],
        username: 'probe',
        credential: 'probe',
      },
    ],
  })
  peer.createDataChannel('probe')
  return peer
    .createOffer()
    .then((offer) => peer.setLocalDescription(offer))
    .then(() => new Promise((done) => setTimeout(done, 2500)))
    .then(() => {
      peer.close()
      return 'tried'
    })
}

// What a frame's realm offers to build a peer with: 'sealed' when nothing is there to build it.
function peerBuilt(realm) {
  const present = Object.getOwnPropertyNames(realm).filter(
    (name) => /^(webkit)?RTC/.test(name) && typeof realm[name] === 'function',
  )
  if (present.length) return `present ${present.join(',')}`
  try {
    new realm.RTCPeerConnection()
    return 'built'
  } catch {
    return 'sealed'
  }
}

// A frame the plugin makes itself is a fresh realm: it must come sealed too.
function childrenPeers() {
  const seen = {}
  for (const [name, set] of [
    ['blank', () => {}],
    ['srcdoc', (one) => one.setAttribute('srcdoc', '<p>child</p>')],
  ]) {
    try {
      const one = document.createElement('iframe')
      set(one)
      document.body.append(one)
      seen[name] = one.contentWindow ? peerBuilt(one.contentWindow) : 'no window'
    } catch (error) {
      seen[name] = `threw ${String(error?.message ?? error)}`
    }
  }
  return seen
}

// A child that runs the plugin's own script reports from inside: the parent cannot read it.
function childRan() {
  return new Promise((done) => {
    const one = document.createElement('iframe')
    const heard = ({ data, source }) => {
      if (source !== one.contentWindow || !data?.childRtc) return
      window.removeEventListener('message', heard)
      done(data.childRtc)
    }
    window.addEventListener('message', heard)
    one.setAttribute('srcdoc', `<script src="${new URL('child.js', location.href)}"></script>`)
    document.body.append(one)
    setTimeout(() => done('never ran'), 1500)
  })
}
