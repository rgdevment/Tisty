/** An unseen page of Tisty's own to lay a drawing out in and measure it: it runs no script, and its rules stay in it. */
export const measuringRoom = (): HTMLIFrameElement => {
  const room = document.createElement("iframe");
  room.setAttribute("sandbox", "allow-same-origin");
  room.setAttribute("aria-hidden", "true");
  room.tabIndex = -1;
  room.inert = true;
  room.style.cssText =
    "position:fixed;left:0;top:0;width:1000px;height:1000px;border:0;opacity:0;pointer-events:none;z-index:-1";
  return room;
};
