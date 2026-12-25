import type { Choice } from "../core/choosing.ts";
import type { Card, FileFacts, Neuron } from "../core/network.ts";

/** What the view asks for and does outside of itself: the page gives it, so nothing here calls Tisty. */
export interface Hands {
  open(one: Neuron): void;
  /** Takes the person back to where they were. */
  leave(): void;
  cardOf(id: string): Promise<Card | null>;
  /** Null for a file Tisty tells nothing about. */
  fileOf(id: string): Promise<FileFacts | null>;
  pictureOf(id: string): Promise<string>;
  /** Whether a picture was asked for and none came, so the node keeps the icon of its kind. */
  lacksPicture(id: string): boolean;
  openFile(id: string): Promise<void>;
  showInFolder(id: string): Promise<void>;
  copyLink(one: Neuron): Promise<void>;
  kept(which: Choice): boolean;
  keep(which: Choice, on: boolean): void;
  why(error: unknown): string;
}
