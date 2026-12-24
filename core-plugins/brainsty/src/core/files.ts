export type KindWord =
  | "kindArchive"
  | "kindAudio"
  | "kindData"
  | "kindExcel"
  | "kindImage"
  | "kindMarkdown"
  | "kindPage"
  | "kindPdf"
  | "kindSheet"
  | "kindSlides"
  | "kindText"
  | "kindVideo"
  | "kindWord";

// What each ending is called and which family draws it, as Tisty's own pages say it.
export const KINDS: Readonly<Record<string, KindWord>> = {
  pdf: "kindPdf",
  md: "kindMarkdown",
  markdown: "kindMarkdown",
  txt: "kindText",
  rtf: "kindText",
  doc: "kindWord",
  docx: "kindWord",
  odt: "kindWord",
  xls: "kindExcel",
  xlsx: "kindExcel",
  ods: "kindExcel",
  ppt: "kindSlides",
  pptx: "kindSlides",
  odp: "kindSlides",
  zip: "kindArchive",
  rar: "kindArchive",
  "7z": "kindArchive",
  gz: "kindArchive",
  tar: "kindArchive",
  csv: "kindSheet",
  json: "kindData",
  xml: "kindData",
  yml: "kindData",
  yaml: "kindData",
  toml: "kindData",
  png: "kindImage",
  jpg: "kindImage",
  jpeg: "kindImage",
  gif: "kindImage",
  svg: "kindImage",
  html: "kindPage",
  htm: "kindPage",
  webp: "kindImage",
  avif: "kindImage",
  heic: "kindImage",
  mp4: "kindVideo",
  webm: "kindVideo",
  m4v: "kindVideo",
  mov: "kindVideo",
  ogv: "kindVideo",
  mp3: "kindAudio",
  m4a: "kindAudio",
  wav: "kindAudio",
  ogg: "kindAudio",
  oga: "kindAudio",
  aac: "kindAudio",
  flac: "kindAudio",
};

const FAMILIES: Readonly<Record<KindWord, string>> = {
  kindPdf: "pdf",
  kindWord: "word",
  kindExcel: "sheet",
  kindSheet: "sheet",
  kindSlides: "slides",
  kindArchive: "archive",
  kindData: "data",
  kindImage: "image",
  kindPage: "page",
  kindVideo: "video",
  kindAudio: "audio",
  kindMarkdown: "text",
  kindText: "text",
};

export const family = (kind: string): string => FAMILIES[KINDS[kind]] ?? "plain";

export const ending = (href: string): string => {
  const name = href.split(/[?#]/)[0].split("/").pop() ?? "";
  const dot = name.lastIndexOf(".");
  return dot > 0 ? name.slice(dot + 1).toLowerCase() : "";
};

const SEEABLE = ["png", "jpg", "jpeg", "gif", "svg", "webp", "avif"];

const DRAWN_BY_TISTY = "heic";

/** Whether Tisty has a picture of this file to show. */
export const pictured = (href: string): boolean => {
  const kind = ending(href);
  return SEEABLE.includes(kind) || kind === DRAWN_BY_TISTY;
};
