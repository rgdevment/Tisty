// The two kinds Rust cannot draw come as the file itself, which no plugin may get: only what is drawn of it here.
const FILE = /^data:image\/(?:svg\+xml|avif);base64,/;
const LONGEST = 640;
const WITHIN_MS = 4_000;
const PIXELS_AT_MOST = 40_000_000;

const inTime = (work: Promise<void>): Promise<void> =>
  new Promise((done, failed) => {
    const late = setTimeout(() => failed(new Error("late")), WITHIN_MS);
    work.then(done, failed).finally(() => clearTimeout(late));
  });

// An image runs no script and asks for nothing outside itself, and the file never joins the page.
async function drawn(file: string): Promise<string | null> {
  const image = new Image();
  image.src = file;
  await inTime(image.decode());
  const wide = image.naturalWidth || LONGEST;
  const tall = image.naturalHeight || LONGEST;
  const vector = file.startsWith("data:image/svg");
  if (!vector && wide * tall > PIXELS_AT_MOST) return null;
  const longest = LONGEST / Math.max(wide, tall);
  const scale = vector ? longest : Math.min(1, longest);
  const canvas = document.createElement("canvas");
  canvas.width = Math.max(1, Math.round(wide * scale));
  canvas.height = Math.max(1, Math.round(tall * scale));
  const brush = canvas.getContext("2d");
  if (!brush) return null;
  brush.drawImage(image, 0, 0, canvas.width, canvas.height);
  const made = canvas.toDataURL("image/png");
  return made.startsWith("data:image/png;base64,") ? made : null;
}

export async function drawnHere(said: unknown): Promise<unknown> {
  const image = (said as { image?: unknown } | null)?.image;
  if (typeof image !== "string" || !FILE.test(image)) return said;
  const made = await drawn(image).catch(() => null);
  return made === null ? null : { image: made };
}
