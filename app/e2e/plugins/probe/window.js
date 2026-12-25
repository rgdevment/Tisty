// Writes its fence back on its own with blocks.write, or proposes the change for the person to accept.
var text = document.getElementById("text");
var said = document.getElementById("said");
probe.answer("block.decided", function (decided) {
  said.textContent = decided.answer === "done" ? "Accepted: " + decided.source : decided.answer === "failed" ? "Failed" : "Refused";
  text.value = decided.source;
});
probe.ready(function () {
  probe.call("block.get", {}).then(function (block) {
    text.value = block.source;
  });
});
document.getElementById("write").onclick = function () {
  probe.call("block.update", { source: text.value }).then(
    function () { said.textContent = "Written"; },
    function (why) { said.textContent = "Not written: " + why; },
  );
};
document.getElementById("propose").onclick = function () {
  probe.call("block.propose", { source: text.value }).then(
    function () { said.textContent = "Proposed"; },
    function (why) { said.textContent = "Not proposed: " + why; },
  );
};
