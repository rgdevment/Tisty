// The time it loaded shows whether the same page is told of a change, or another one was opened.
document.getElementById("loaded").textContent = "Loaded " + new Date().toLocaleTimeString();
var show = function (card) {
  var words = card.doc + (card.locked ? " · locked" : "") + (card.editing ? " · editing" : "");
  document.getElementById("told").textContent = words;
  return probe.call("card.resize", { height: document.documentElement.scrollHeight });
};
probe.answer("card.changed", show);
window.addEventListener("message", function (event) {
  var hello = event.data;
  if (hello && hello.kind === "hello" && hello.card) probe.ready(function () { show(hello.card); });
});
