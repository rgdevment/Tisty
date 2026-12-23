var words = document.getElementById("words");
words.addEventListener("input", function () {
  probe.call("store.set", { key: "words", value: words.value });
});
document.getElementById("open").onclick = function () {
  probe.call("block.open", {});
};
probe.ready(function () {
  probe.call("block.resize", { height: 160 });
  document.documentElement.dataset.ready = "yes";
});
