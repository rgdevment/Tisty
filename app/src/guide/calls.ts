import { invoke } from "@tauri-apps/api/core";

export interface HelpEntry {
  slug: string;
  title: string;
  section: string;
  order: number;
}

export interface HelpPictures {
  weighs: number;
  missing: number;
  kept: Record<string, string>;
}

export const helpPages = (lang: string): Promise<HelpEntry[]> =>
  invoke("help_pages", { lang });
export const helpPage = (lang: string, slug: string): Promise<string | null> =>
  invoke("help_page", { lang, slug });
export const helpPictures = (lang: string): Promise<HelpPictures> =>
  invoke("help_pictures", { lang });
export const helpPicturesFetch = (lang: string): Promise<HelpPictures> =>
  invoke("help_pictures_fetch", { lang });

export const helpReferenceHere = (lang: string): Promise<string> =>
  invoke("help_reference_here", { lang });
export const helpReference = (lang: string): Promise<string> =>
  invoke("help_reference", { lang });
export const helpDrawn = (body: string): Promise<string> => invoke("help_drawn", { body });
export const helpAnchors = (bodies: string[]): Promise<string[][]> =>
  invoke("help_anchors", { bodies });
