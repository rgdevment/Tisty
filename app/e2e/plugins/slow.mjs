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
          window.__told.push(JSON.parse(said).method);
          if (said.includes(slow)) await new Promise((done) => setTimeout(done, ms));
        }
        return plain(to, how);
      };
    },
    each,
    method,
  );

export const told = (browser) => browser.execute(() => [...(window.__told ?? [])]);
