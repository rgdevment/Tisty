// What the plugin asks of Mermaid, which Tisty brings and lends: the package carries no copy of its own.
interface Mermaid {
  initialize(settings: object): void;
  render(named: string, source: string): Promise<{ svg: string }>;
}
const LENT = "@uses/mermaid@12/library.js";

let loading: Promise<Mermaid> | null = null;

const lent = (): Promise<Mermaid> => {
  const address = new URL(LENT, document.baseURI).href;
  loading ??= import(/* @vite-ignore */ address)
    .then((one: { default: Mermaid }) => one.default)
    .catch((error: unknown) => {
      loading = null;
      throw error;
    });
  return loading;
};

/** Draws with the Mermaid Tisty lends, which keeps one configuration: ask it for one drawing at a time. */
export async function drawWithMermaid(
  source: string,
  named: string,
  settings: object,
): Promise<string> {
  const mermaid = await lent();
  mermaid.initialize(settings);
  return (await mermaid.render(named, source)).svg;
}
