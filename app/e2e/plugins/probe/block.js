// The time it loaded shows whether an edit elsewhere drew the frame again; the bridge is its only way in.
var said = document.getElementById("loaded");
said.textContent = "Loaded " + new Date().toLocaleTimeString();
var internals = window.__TAURI_INTERNALS__;
var reached = internals && internals.invoke
  ? internals.invoke("plugins_open").then(function () { return "core reached"; }, function () { return "core refused"; })
  : Promise.resolve("no core");
Promise.race([reached, new Promise(function (done) { setTimeout(function () { done("core silent"); }, 3000); })])
  .then(function (how) { said.textContent += " · " + how; });
probe.ready(function () {
  probe.call("block.read", null).then(function (block) {
    document.getElementById("source").textContent = block.language + ": " + block.source;
    probe.call("block.size", { height: document.documentElement.scrollHeight });
  });
});
