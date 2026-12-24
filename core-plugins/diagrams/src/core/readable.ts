/** A drawing is never shrunk to its room, so its words read as the page's; what does not fit scrolls. */
export const readable = (svg: string, words: number): string => {
  const opening = svg.match(/^<svg\b[^>]*>/)?.[0];
  if (!opening) return svg;
  const wide = Number(opening.match(/\bviewBox="[-+\d.eE]+[\s,]+[-+\d.eE]+[\s,]+([+\d.eE]+)/)?.[1]);
  if (!(wide > 0)) return svg;
  const em = Math.round((wide / words) * 100) / 100;
  const own = opening
    .replace(/\sstyle="[^"]*"/, "")
    .replace(/^<svg\b/, `<svg style="--diagram-wide:${em}em"`);
  return own + svg.slice(opening.length);
};
