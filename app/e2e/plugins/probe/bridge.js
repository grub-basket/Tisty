// The plugin's side of Tisty's bridge: one port, calls both ways, values as JSON text.
var probe = (function () {
  // Tisty's colors become this page's own CSS variables, and its language the page's.
  var dress = function (look) {
    Object.keys(look.theme || {}).forEach(function (token) {
      document.documentElement.style.setProperty("--" + token, look.theme[token]);
    });
    document.documentElement.lang = look.language || "";
    document.documentElement.dataset.dark = look.dark ? "yes" : "no";
  };
  var port = null;
  var asked = 0;
  var waiting = {};
  var answers = {};
  var ready = [];
  window.addEventListener("message", function (event) {
    if (port || !event.data || event.data.kind !== "hello" || !event.ports[0]) return;
    port = event.ports[0];
    if (event.data.look) dress(event.data.look);
    port.onmessage = function (heard) {
      var data = heard.data || {};
      if (data.kind === "reply" && waiting[data.id]) {
        var pending = waiting[data.id];
        delete waiting[data.id];
        if (data.ok) pending.done(JSON.parse(data.value));
        else pending.refuse(data.error);
      } else if (data.kind === "call") {
        var answer = data.method === "look" ? function (look) { dress(look); } : answers[data.method];
        var reply = function (ok, value) {
          port.postMessage(ok ? { kind: "reply", id: data.id, ok: true, value: JSON.stringify(value === undefined ? null : value) } : { kind: "reply", id: data.id, ok: false, error: "failed" });
        };
        if (!answer) return reply(false);
        Promise.resolve()
          .then(function () { return answer(JSON.parse(data.args)); })
          .then(function (value) { reply(true, value); }, function () { reply(false); });
      }
    };
    ready.forEach(function (one) { one(); });
  });
  return {
    call: function (method, args) {
      asked += 1;
      var id = asked;
      return new Promise(function (done, refuse) {
        waiting[id] = { done: done, refuse: refuse };
        port.postMessage({ kind: "call", id: id, method: method, args: JSON.stringify(args === undefined ? null : args) });
      });
    },
    answer: function (method, run) { answers[method] = run; },
    ready: function (then) { if (port) then(); else ready.push(then); },
  };
})();
