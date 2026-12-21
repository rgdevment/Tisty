export const followTheme = (retheme: () => void): (() => void) => {
  const watching = new MutationObserver(retheme);
  watching.observe(document.documentElement, {
    attributes: true,
    attributeFilter: ["data-theme", "style"],
  });
  return () => watching.disconnect();
};
