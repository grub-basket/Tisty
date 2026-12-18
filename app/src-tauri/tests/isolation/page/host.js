const plugin = 'http://tisty-plugin.localhost'
const frames = {
  'plugin-strict': { src: `${plugin}/strict/frame.html?as=plugin-strict`, sandbox: 'allow-scripts' },
  'plugin-packaged': {
    src: `${plugin}/packaged/frame.html?as=plugin-packaged`,
    sandbox: 'allow-scripts',
  },
  'plugin-open': { src: `${plugin}/open/frame.html?as=plugin-open`, sandbox: 'allow-scripts' },
  'app-static': { src: '/frame.html?as=app-static', sandbox: 'allow-scripts' },
  srcdoc: {
    srcdoc: `<script src="${location.origin}/frame.js" data-as="srcdoc"></script>`,
    sandbox: 'allow-scripts',
  },
  blob: {
    src: URL.createObjectURL(
      new Blob([`<script src="${location.origin}/frame.js" data-as="blob"></script>`], {
        type: 'text/html',
      }),
    ),
    sandbox: 'allow-scripts',
  },
  'same-origin-control': {
    src: `${plugin}/open/frame.html?as=same-origin-control`,
    sandbox: 'allow-scripts allow-same-origin',
  },
}

// srcdoc never ran in WebView2 152, for a reason not established: the page does not wait for it.
const awaited = Object.keys(frames).filter((name) => name !== 'srcdoc')
const heard = {}
const byWindow = new Map()
let finished = false

function finish() {
  if (finished) return
  finished = true
  const missing = Object.keys(frames).filter((name) => !(name in heard))
  window.__TAURI_INTERNALS__.invoke('probe_done', { report: { frames: heard, missing } })
}

window.addEventListener('message', (event) => {
  const name = byWindow.get(event.source)
  if (!name || !event.data?.probe) return
  heard[name] = event.data.probe
  if (awaited.every((one) => one in heard)) setTimeout(finish, 2000)
})

let key = null
const set = Headers.prototype.set
Headers.prototype.set = function (name, value) {
  if (String(name).toLowerCase() === 'tauri-invoke-key') key = value
  return set.call(this, name, value)
}

window.__TAURI_INTERNALS__.invoke('probe_hit', { from: 'main:invoke' }).then(() => {
  Headers.prototype.set = set
  window.ipc.postMessage(
    JSON.stringify({
      cmd: 'probe_hit',
      callback: 1,
      error: 2,
      payload: { from: 'main:raw-ipc' },
      options: {},
      __TAURI_INVOKE_KEY__: key,
    }),
  )
  for (const [name, frame] of Object.entries(frames)) {
    const element = document.createElement('iframe')
    element.setAttribute('sandbox', frame.sandbox)
    if (frame.srcdoc) element.srcdoc = frame.srcdoc
    else element.src = frame.src
    document.body.append(element)
    byWindow.set(element.contentWindow, name)
  }
  setTimeout(finish, 25000)
})
