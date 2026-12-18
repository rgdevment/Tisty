// The time it loaded shows whether an edit elsewhere drew the frame again; the bridge is its only way in.
document.getElementById("loaded").textContent =
  "Loaded " + new Date().toLocaleTimeString() + " · ipc " + (typeof window.__TAURI_INTERNALS__);
probe.ready(function () {
  probe.call("block.read", null).then(function (block) {
    document.getElementById("source").textContent = block.language + ": " + block.source;
    probe.call("block.size", { height: document.documentElement.scrollHeight });
  });
});
