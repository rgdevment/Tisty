// The whole view asks a while after it is there, so what Tisty shows over it until then can be seen.
var LATE = document.body.dataset.view === "whole" ? 2500 : 0;
var asks = LATE ? ["docs.list", "links.getNetwork"] : ["docs.list"];
probe.ready(function () {
  setTimeout(function () {
    Promise.all(asks.map(function (method) { return probe.call(method, {}); })).then(
      function (got) { document.getElementById("said").textContent = "Tiene " + got.length + " respuestas, y " + got[0].items.length + " documentos."; },
      function (why) { document.getElementById("said").textContent = "Tisty dijo que no: " + why + "."; }
    );
  }, LATE);
});
