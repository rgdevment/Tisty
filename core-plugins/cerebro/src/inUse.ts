import { call } from "./bridge";

const made = new Map<string, Promise<string>>();

// A picture is asked of Tisty once, as a picture made anew from the file's own pixels.
export function serve(reference: string): Promise<string> {
  const had = made.get(reference);
  if (had) return had;
  const asked = call("files.thumb", { id: reference }).then((said) => {
    if (typeof said !== "string") throw new Error("no picture");
    return said;
  });
  asked.catch(() => made.delete(reference));
  made.set(reference, asked);
  return asked;
}
