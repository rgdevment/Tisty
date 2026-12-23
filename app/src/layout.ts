import type { Chosen } from "./views";
import type { RightBar } from "./windowLook";

// The panel or the rail, with the same margin on both of its sides.
const PANEL_ROOM = 324;
const RAIL_ROOM = 92;

export const asideRoom = (side: RightBar): number => (side === "rail" ? RAIL_ROOM : PANEL_ROOM);

export const DOC_FROM = 928;
// The rail asks for so little that the page can stay beside it in the narrowest window.
const DOC_BY_RAIL_FROM = 784;

export const docFrom = (side: RightBar): number => (side === "rail" ? DOC_BY_RAIL_FROM : DOC_FROM);

export const DOC_ASIDE_FROM = DOC_FROM + PANEL_ROOM;
const TASK_BESIDE_FROM = 964;
// The days of the spread and a task whole beside them.
export const SPREAD_ROOM = 1264;

// Written whole, since the styles are gathered by reading these words.
const PANEL = {
  from: 884,
  lane: "@min-[884px]:pr-[324px]",
  shown: "hidden @min-[884px]:flex",
  narrow: "hidden @max-[884px]:block",
  corner: "right-3 @min-[884px]:right-[324px]",
  docCorner: "right-3 @min-[1440px]:right-[324px]",
};

const RAIL: typeof PANEL = {
  from: 652,
  lane: "@min-[652px]:pr-[92px]",
  shown: "hidden @min-[652px]:flex",
  narrow: "hidden @max-[652px]:block",
  corner: "right-3 @min-[652px]:right-[92px]",
  docCorner: "right-3 @min-[1440px]:right-[92px]",
};

interface Seen {
  chosen: Chosen;
  open: boolean;
  mode: "columns" | "sheet";
  tight: boolean;
  calm: boolean;
  docRoom?: number;
  side?: RightBar;
  /** The person put the upcoming panel away. */
  hidden?: boolean;
  /** What the window leaves past the sidebar. */
  across?: number;
}

export const layoutOf = ({
  chosen,
  open,
  mode,
  tight,
  calm,
  docRoom = DOC_ASIDE_FROM,
  side = "tabs",
  hidden = false,
  across = Number.POSITIVE_INFINITY,
}: Seen) => {
  const place = side === "rail" ? RAIL : PANEL;
  const outside =
    chosen.named === "docs" ||
    chosen.named === "keeping" ||
    chosen.named === "help" ||
    chosen.named === "brainsty";
  const spread = chosen.named === "spread";
  const whole = tight || (open && spread && across < SPREAD_ROOM);
  const sheet = open && !outside && (mode === "sheet" || whole);
  const beside = open && !outside && !sheet;
  const aside =
    (chosen.named === "tasks" || chosen.named === "tags" || chosen.list !== undefined) && !sheet;
  const quiet = calm && !open;
  const papered =
    chosen.named === "tasks" ||
    chosen.named === "tags" ||
    chosen.named === "archive" ||
    chosen.named === "lists" ||
    chosen.named === "spread" ||
    chosen.list !== undefined ||
    sheet;
  // An open task takes the place of what is upcoming, so only one of them stands there.
  const upcoming = aside && !beside && !hidden;
  const kept = beside ? "@min-[964px]:pr-[404px]" : upcoming ? place.lane : "";
  const lane = spread ? "" : kept;
  // Asked for even while the task covers the days, so a sidebar that can fold makes them room.
  const besideRoom =
    spread && open && mode !== "sheet" && !tight
      ? SPREAD_ROOM
      : beside
        ? TASK_BESIDE_FROM
        : upcoming
          ? place.from
          : 0;
  const room = chosen.named === "docs" ? (chosen.doc ? docRoom : 0) : besideRoom;
  const corner = upcoming ? place.corner : chosen.named === "docs" ? place.docCorner : "right-3";
  return {
    ...{ whole, sheet, beside, aside, quiet, papered, lane, room, upcoming, corner },
    ...{ upcomingShown: place.shown, stripShown: place.narrow },
  };
};
