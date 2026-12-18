probe.ready(function () {
  probe.call("docs.list", {}).then(
    function (docs) {
      document.getElementById("said").textContent = "Tisty answered: " + docs.length + " documents.";
      var open = document.getElementById("open");
      open.hidden = docs.length === 0;
      open.onclick = function () { probe.call("ui.open", { doc: docs[0].id }); };
    },
    function (why) { document.getElementById("said").textContent = "Tisty said no: " + why + "."; }
  );
});
