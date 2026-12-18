// The command opens where it was asked from, or the first document it reads.
probe.answer("command", function (asked) {
  return probe.call("docs.list", {}).then(function (docs) {
    var where = asked.task ? { task: asked.task } : { doc: asked.doc || (docs[0] && docs[0].id) };
    return probe.call("ui.open", where).then(function () {
      return { command: asked.command, docs: docs.length };
    });
  });
});
