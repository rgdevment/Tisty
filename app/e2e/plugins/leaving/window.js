var words = document.getElementById("words");
words.addEventListener("input", function () {
  probe.call("block.hold", { source: words.value });
});
document.getElementById("save").onclick = function () {
  probe.call("block.write", { source: words.value }).then(function () {
    return probe.call("block.hold", { source: null });
  });
};
probe.ready(function () {
  probe.call("block.read", {}).then(function (block) {
    words.value = block.source;
    document.documentElement.dataset.ready = "yes";
  });
});
