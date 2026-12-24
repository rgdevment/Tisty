import type { Choice } from "../core/choosing.ts";
import type { Card, FileFacts, Neuron } from "../core/network.ts";

/** What the view asks for and does outside of itself: the page gives it, so nothing here calls Tisty. */
export interface Hands {
  /** Takes the person to it. */
  open(one: Neuron): void;
  /** Takes the person back to where they were. */
  leave(): void;
  cardOf(id: string): Promise<Card | null>;
  /** Null for a file Tisty tells nothing about. */
  fileOf(id: string): Promise<FileFacts | null>;
  /** The address of the picture of a file. */
  pictureOf(id: string): Promise<string>;
  openFile(id: string): Promise<void>;
  showInFolder(id: string): Promise<void>;
  copyLink(one: Neuron): Promise<void>;
  /** What the person left chosen. */
  kept(which: Choice): boolean;
  keep(which: Choice, on: boolean): void;
  /** Why something was not done, in words for the person. */
  why(error: unknown): string;
}
