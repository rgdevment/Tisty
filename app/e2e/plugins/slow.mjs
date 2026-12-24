// What a slow disk does to one call of the plugins: each reaches Tisty only after a while, one after another. What they
// call from then on is written down.
export const slowed = (browser, each, method = "docs.append") =>
  browser.execute(
    (ms, slow) => {
      const plain = window.__plainFetch ?? window.fetch.bind(window);
      window.__plainFetch = plain;
      window.__told = [];
      window.fetch = async (to, how) => {
        const body = how?.body;
        const said = typeof body === "string" ? body : body ? new TextDecoder().decode(body) : "";
        if (String(to?.url ?? to).includes("plugin_call")) {
          const { id, method } = JSON.parse(said);
          window.__told.push([id, method]);
          if (said.includes(slow)) await new Promise((done) => setTimeout(done, ms));
        }
        return plain(to, how);
      };
    },
    each,
    method,
  );

// Of one plugin: the others call on their own as Tisty starts.
export const told = (browser, plugin) =>
  browser.execute((one) => (window.__told ?? []).filter(([who]) => who === one).map(([, method]) => method), plugin);
