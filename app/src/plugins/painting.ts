import type { Refusal } from "tisty-api";
import { BridgeRefusal } from "./bridge";

export const LONGEST_TEXT = 900_000;
const SAID_BY_TISTY: readonly Refusal[] = ["stopped", "invalid", "busy", "too-big"];
const SCALE = 2;
const MOST_SIDE = 16_384;
const MOST_AREA = 16_000_000;
const QUALITY = 0.92;

export const saidBy = (error: unknown) => {
  const code = (error as { code?: unknown } | null)?.code;
  return new BridgeRefusal(SAID_BY_TISTY.find((one) => one === code) ?? "failed");
};

const loaded = (svg: string): Promise<HTMLImageElement> =>
  new Promise((done, refuse) => {
    const image = new Image();
    image.onerror = () => refuse(new BridgeRefusal("invalid"));
    image.onload = () => done(image);
    image.src = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;
  });

const canvasOf = (width: number, height: number) => {
  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  return canvas;
};

export const painted = async (
  svg: string,
  type: "image/png" | "image/jpeg",
): Promise<Uint8Array> => {
  const image = await loaded(svg);
  const { naturalWidth: wide, naturalHeight: tall } = image;
  const scale = Math.min(
    SCALE,
    MOST_SIDE / wide,
    MOST_SIDE / tall,
    Math.sqrt(MOST_AREA / (wide * tall)),
  );
  const canvas = canvasOf(Math.ceil(wide * scale), Math.ceil(tall * scale));
  const pen = canvas.getContext("2d");
  if (!pen) throw new BridgeRefusal("invalid");
  if (type === "image/jpeg") {
    pen.fillStyle = "#ffffff";
    pen.fillRect(0, 0, canvas.width, canvas.height);
  }
  pen.drawImage(image, 0, 0, canvas.width, canvas.height);
  const blob = await new Promise<Blob | null>((done) => canvas.toBlob(done, type, QUALITY));
  if (!blob) throw new BridgeRefusal("invalid");
  return new Uint8Array(await blob.arrayBuffer());
};

/** The pixels of a drawing painted at that size: red, green, blue and how solid, one after another. */
export const pixelsOf = async (
  svg: string,
  width: number,
  height: number,
): Promise<Uint8ClampedArray> => {
  const image = await loaded(svg);
  const pen = canvasOf(width, height).getContext("2d", { willReadFrequently: true });
  if (!pen) throw new BridgeRefusal("invalid");
  pen.drawImage(image, 0, 0, width, height);
  return pen.getImageData(0, 0, width, height).data;
};
