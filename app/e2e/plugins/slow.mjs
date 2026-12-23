// What a slow disk does to the writes a plugin sends: each reaches Tisty only after a while, one after another.
export const slowed = (browser, each) =>
  browser.execute((ms) => {
    const plain = window.fetch.bind(window);
    window.fetch = async (to, how) => {
      const body = how?.body;
      const said = typeof body === "string" ? body : body ? new TextDecoder().decode(body) : "";
      if (String(to?.url ?? to).includes("plugin_call") && said.includes("docs.append")) await new Promise((done) => setTimeout(done, ms));
      return plain(to, how);
    };
  }, each);
