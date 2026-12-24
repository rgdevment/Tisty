const NAMESPACE = "http://www.w3.org/2000/svg";

const NOTE = [
  "M21 9a2.4 2.4 0 0 0-.706-1.706l-3.588-3.588A2.4 2.4 0 0 0 15 3H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2z",
  "M15 3v5a1 1 0 0 0 1 1h5",
  "M8 13h.01",
  "M16 13h.01",
  "M10 16s.8 1 2 1c1.3 0 2-1 2-1",
];

const SEND = [
  "M14.536 21.686a.5.5 0 0 0 .937-.024l6.5-19a.496.496 0 0 0-.635-.635l-19 6.5a.5.5 0 0 0-.024.937l7.93 3.18a2 2 0 0 1 1.112 1.11z",
  "m21.854 2.147-10.94 10.939",
];

function drawn(paths: readonly string[]): SVGSVGElement {
  const picture = document.createElementNS(NAMESPACE, "svg");
  picture.setAttribute("viewBox", "0 0 24 24");
  picture.setAttribute("aria-hidden", "true");
  for (const path of paths) {
    const line = document.createElementNS(NAMESPACE, "path");
    line.setAttribute("d", path);
    picture.append(line);
  }
  return picture;
}

export const noteIcon = () => drawn(NOTE);
export const sendIcon = () => drawn(SEND);
