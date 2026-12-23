var LINES = 30;
document.getElementById("add").onclick = function () {
  for (var line = 1; line <= LINES; line += 1)
    probe.call("docs.append", { id: probe.sheet().doc, text: "linea " + line + "." });
};
probe.ready(function () {
  probe.call("docs.get", { id: probe.sheet().doc }).then(function (doc) {
    document.getElementById("first").textContent = doc.body.text;
    document.documentElement.dataset.ready = "yes";
  });
});
