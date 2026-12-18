probe.ready(function () {
  probe.call("docs.list", {}).then(
    function (docs) { document.getElementById("said").textContent = "Tisty answered: " + docs.length + " documents."; },
    function (why) { document.getElementById("said").textContent = "Tisty said no: " + why + "."; }
  );
});
