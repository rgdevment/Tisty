import { expect, it, vi } from "vitest";
import { t } from "../locales";
import type { Seat } from "../ui/pageWriter";
import { homeHands } from "../ui/sheetHome";

const homed = (over: { here?: boolean; ours?: boolean; keep?: boolean; now?: string } = {}) => {
  const { here = true, ours = true, keep = true, now = "uno\n" } = over;
  const said = { written: vi.fn(), kept: vi.fn(), told: vi.fn(), lost: vi.fn(), landed: vi.fn() };
  const seat: Seat = {
    current: (next) => {
      const words = next(now);
      if (words === null) return false;
      said.landed(words);
      return true;
    },
  };
  const hands = homeHands({
    home: { file: "uno.md", keep: keep ? said.kept : undefined },
    seat,
    here: () => here,
    ours: () => ours,
    written: said.written,
    told: said.told,
    lost: said.lost,
  });
  return { ...said, write: hands.write, late: hands.late ?? (() => {}) };
};

it("writes on the page while the sheet still shows the document", () => {
  const { write, written, kept } = homed();
  write("dos\n");
  expect(written).toHaveBeenCalledWith("dos\n");
  expect(kept).not.toHaveBeenCalled();
});

it("keeps the words in their own document once the sheet shows another", () => {
  const { write, late, written, kept } = homed({ here: false, ours: false });
  write("dos\n");
  late("uno\n", "tres\n");
  expect(kept.mock.calls).toEqual([["dos\n"], ["tres\n"]]);
  expect(written).not.toHaveBeenCalled();
});

it("tells whoever holds the page when it went away with nobody else to keep it", () => {
  const { write, told, lost } = homed({ here: false, keep: false });
  write("dos\n");
  expect(told).toHaveBeenCalledWith("dos\n");
  expect(lost).not.toHaveBeenCalled();
});

it("writes nothing into another document when nobody keeps the words, and says so", () => {
  const { write, written, told, lost } = homed({ here: false, ours: false, keep: false });
  write("dos\n");
  expect(written).not.toHaveBeenCalled();
  expect(told).not.toHaveBeenCalled();
  expect(lost).toHaveBeenCalledWith(t("keyNoPlace"));
});

it("lays late words over what the page says by then", () => {
  const { late, landed } = homed({ now: "antes\n\nuno\n" });
  late("uno\n", "uno más\n");
  expect(landed).toHaveBeenCalledWith("antes\n\nuno más\n");
});

it("says so when late words no longer find their place", () => {
  const { late, landed, lost } = homed({ now: "otra cosa\n" });
  late("uno\n", "dos\n");
  expect(landed).not.toHaveBeenCalled();
  expect(lost).toHaveBeenCalledWith(t("inPlaceUnwritten"));
});
