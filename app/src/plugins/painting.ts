import type { Refusal } from "tisty-api";
import { BridgeRefusal } from "./bridge";

export const LONGEST_TEXT = 900_000;
const SAID_BY_TISTY: readonly Refusal[] = ["denied", "invalid", "busy", "too-big"];
const SCALE = 2;
const MOST_SIDE = 16_384;
const MOST_AREA = 16_000_000;
const QUALITY = 0.92;

export const saidBy = (error: unknown) => {
  const code = (error as { code?: unknown } | null)?.code;
  return new BridgeRefusal(SAID_BY_TISTY.find((one) => one === code) ?? "failed");
};

export const painted = (svg: string, type: "image/png" | "image/jpeg"): Promise<Uint8Array> =>
  new Promise((done, refuse) => {
    const failed = () => refuse(new BridgeRefusal("invalid"));
    const image = new Image();
    image.onerror = failed;
    image.onload = () => {
      const { naturalWidth: wide, naturalHeight: tall } = image;
      const scale = Math.min(
        SCALE,
        MOST_SIDE / wide,
        MOST_SIDE / tall,
        Math.sqrt(MOST_AREA / (wide * tall)),
      );
      const canvas = document.createElement("canvas");
      canvas.width = Math.ceil(wide * scale);
      canvas.height = Math.ceil(tall * scale);
      const pen = canvas.getContext("2d");
      if (!pen) return failed();
      if (type === "image/jpeg") {
        pen.fillStyle = "#ffffff";
        pen.fillRect(0, 0, canvas.width, canvas.height);
      }
      pen.drawImage(image, 0, 0, canvas.width, canvas.height);
      canvas.toBlob(
        (blob) =>
          blob ? blob.arrayBuffer().then((bytes) => done(new Uint8Array(bytes)), failed) : failed(),
        type,
        QUALITY,
      );
    };
    image.src = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;
  });
