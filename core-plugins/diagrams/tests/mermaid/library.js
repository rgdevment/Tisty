const lent = (globalThis.lent ??= { calls: [], held: [], log: [], failed: new Set() });
let settings = {};

const drawn = (source) => {
  const [, wide = "160", tall = "50"] = /%%size (\d+) (\d+)/.exec(source) ?? [];
  const role = source.trim().split(/\s/)[0].replace("sequenceDiagram", "sequence");
  const box = source.includes("%%unsized") ? "" : ` viewBox="0 0 ${wide} ${tall}"`;
  const style = source.includes("%%styled") ? ' style="max-width: 160px"' : "";
  const words = source.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
  return `<svg xmlns="http://www.w3.org/2000/svg" aria-roledescription="${role}"${style}${box}><desc>${words}</desc><text>lent ${settings.theme}</text></svg>`;
};

export default {
  initialize(said) {
    settings = said;
  },
  async render(name, source) {
    lent.calls.push({ name, source, settings });
    lent.log.push(`start ${name}`);
    if (source.includes("slowly") || lent.holding) await new Promise((done) => lent.held.push(done));
    lent.log.push(`end ${name}`);
    if (source.includes("unreadable")) throw new Error("Parse error");
    if (source.includes("onlylight") && settings.darkMode) throw new Error("Parse error");
    if (source.includes("hiccup") && !lent.failed.has(source)) {
      lent.failed.add(source);
      throw new Error("Parse error");
    }
    return { svg: drawn(source) };
  },
};
