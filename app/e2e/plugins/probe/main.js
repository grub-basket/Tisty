probe.answer("command", function (asked) {
  return probe.call("docs.list", {}).then(
    function (docs) { return { command: asked.command, doc: asked.doc || null, task: asked.task || null, docs: docs.length }; },
    function () { return { command: asked.command, docs: null }; }
  );
});
