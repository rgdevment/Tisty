// Never shown: it answers with the block as a drawing, one bar for each line of its text.
probe.answer("block.picture", function (asked) {
  var lines = asked.source.split("\n").filter(Boolean);
  var wide = Math.min(asked.width, 480);
  var clean = function (text) { return text.replace(/&/g, "&amp;").replace(/</g, "&lt;"); };
  var bars = lines.map(function (line, at) {
    var y = 8 + at * 28;
    return '<rect x="8" y="' + y + '" width="' + Math.min(wide - 16, 40 + line.length * 12) + '" height="20" rx="4" fill="#9a3412"/>'
      + '<text x="14" y="' + (y + 14) + '" font-size="12" font-family="sans-serif" fill="#ffffff">' + clean(line) + "</text>";
  });
  return { svg: '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ' + wide + " " + (16 + lines.length * 28) + '">' + bars.join("") + "</svg>" };
});
