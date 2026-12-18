// A plugin that never yields its thread: the window must keep its own clock meanwhile.
window.parent.postMessage({ busy: 'start' }, '*')
const until = Date.now() + 4000
while (Date.now() < until) {}
window.parent.postMessage({ busy: 'end' }, '*')
