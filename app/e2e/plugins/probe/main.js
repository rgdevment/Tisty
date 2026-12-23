// The command opens where it was asked from, or the first document it reads.
probe.answer("command.run", function (asked) {
  return probe.call("docs.list", {}).then(function (listed) {
    var docs = listed.items;
    var where = asked.task ? { kind: "task", id: asked.task } : { kind: "doc", id: asked.doc || (docs[0] && docs[0].id) };
    return probe.call("ui.open", where).then(function () {
      return { command: asked.command, docs: docs.length };
    });
  });
});
// It shares with no one: it answers as a plugin that did, with a link on the host it was approved for.
probe.answer("share.create", function (parcel) {
  if (parcel.text.indexOf("too big") >= 0) return probe.refuse(9, "too-big");
  var share = parcel.share || "probe-" + parcel.doc;
  return { share: share, link: "https://probe.example.com/" + share };
});
probe.answer("share.delete", function () {
  return null;
});
