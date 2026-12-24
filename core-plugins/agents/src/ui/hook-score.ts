import { made, place, say } from "../../sdk/draw.ts";
import type { Hooked } from "../core/card.ts";
import { calendar, hasSpark } from "../core/hook-meter.ts";
import type { Words } from "../words/index.ts";
import type { With } from "./actions.ts";
import { button, line, readOnly } from "./parts.ts";
import {
  adviceSaid,
  countsSaid,
  factsSaid,
  gradeOf,
  type Measured,
  partNamed,
  partSaid,
  restSaid,
  signalSaid,
  slowSaid,
  toolSaid,
  waitSaid,
  warningsSaid,
  weakestSaid,
} from "./saying/meter.ts";
import { sparkline } from "./sparkline.ts";

const GRADES = [1, 2, 3, 4, 5] as const;
const LOW = 2;

const warns = (said: string): HTMLElement =>
  made("span", { role: "note", className: "amber" }, said);

const dots = (grade: number): HTMLElement => {
  const all = made(
    "span",
    { className: grade <= LOW ? "dots low" : "dots", ariaHidden: "true" },
    ...GRADES.map((one) => made("i", { className: one <= grade ? "on" : "" })),
  );
  return all;
};

const section = (label: string, lines: readonly HTMLElement[]): HTMLElement[] =>
  lines.length > 0 ? [made("section", { ariaLabel: label }, made("h4", {}, label), ...lines)] : [];

/** What is said of a hook that ran an earlier version of its script, or slow, or unchecked. */
export function hookNotes({ look, meter }: Hooked, words: Words): HTMLElement[] {
  if (!meter) return [];
  const warned = warningsSaid(meter, words);
  const isOlder =
    look.state === "changed" && meter.version !== null && meter.version !== look.version;
  return [
    ...(isOlder ? [warns(words.t("hookMeterRunsOlder"))] : []),
    ...warned.map(warns),
    ...(warned.length > 0
      ? [made("span", { className: "only-you" }, words.t("hookMeterOnlyYou"))]
      : []),
  ];
}

const placeNamed = (name: string | null, { t, fill }: Words): string =>
  name === null ? t("agentHookSeatHere") : fill("agentHookInDistro", name);

function partsOf(of: Measured): HTMLElement[] {
  const rows = (of.meter.score?.parts ?? []).flatMap((part) => {
    const said = partSaid(part, of, true);
    if (part.grade === null && said === null) return [];
    const advice = adviceSaid(part, of.words);
    return [
      made("span", {}, partNamed(part.kind, of.words)),
      made("span", {}, String(part.grade ?? "–")),
      made("span", {}, said ?? "", ...(advice ? [made("small", {}, "→ ", advice)] : [])),
    ];
  });
  return of.meter.score?.parts.length ? [made("div", { className: "parts" }, ...rows)] : [];
}

function signalsOf({ meter, words }: Measured): HTMLElement[] {
  const signals = meter.score?.signals;
  if (!signals) return [];
  const said = signals.map((one) =>
    line(signalSaid(one, words), one.level === "medium" ? "" : "amber"),
  );
  return section(
    words.t("hookSignalsLabel"),
    said.length > 0 ? said : [line(words.t("hookSignalsNone"))],
  );
}

function versionsOf({ meter, words }: Measured, current: string | null): HTMLElement[] {
  const { t, fill, perCount } = words;
  const named = (name: string | null) =>
    name !== null && name === current
      ? t("hookMeterThisVersion")
      : fill("hookMeterOlderVersion", name ?? "");
  return meter.versions.map(({ name, calls }) => {
    const grade = gradeOf(meter, name, words);
    return made(
      "p",
      {},
      named(name),
      ...(grade ? [made("span", { className: "figures" }, " · ", grade)] : []),
      " · ",
      perCount("hookFactRan", calls),
    );
  });
}

/** Each part of the grade, what its script gives away, and where its time goes. */
function details(of: Measured, current: string | null): HTMLElement[] {
  const { meter, words } = of;
  const { t, perCount } = words;
  const unchecked = meter.unchecked > 0 ? countsSaid(meter.counts, words) : [];
  const rest = meter.toolsRest;
  const places = meter.seats.map(({ name, calls }) =>
    made("p", {}, placeNamed(name, words), " · ", perCount("hookFactRan", calls)),
  );
  const tools = meter.tools.map((one) => line(toolSaid(one, of)));
  return [
    ...partsOf(of),
    ...signalsOf(of),
    ...section(t("hookMoreTools"), [
      ...tools,
      ...(tools.length > 0 && rest ? [line(restSaid(rest, words))] : []),
    ]),
    ...section(
      t("hookMoreSlowest"),
      meter.slowest.map((one) => line(slowSaid(one, of), "figures")),
    ),
    ...section(t("hookMoreUnchecked"), unchecked.length > 0 ? [line(unchecked.join(" · "))] : []),
    ...section(t("hookMeterBySeat"), places.length > 1 ? places : []),
    ...section(t("hookMeterByVersion"), meter.versions.length > 1 ? versionsOf(of, current) : []),
  ];
}

function gradeSaid({ meter, words }: Measured): HTMLElement[] {
  const grade = meter.score?.grade ?? null;
  const before = meter.score?.before ?? null;
  return [
    ...(grade === null
      ? [made("span", {}, waitSaid(meter, words))]
      : [
          dots(grade),
          made("span", { className: "name" }, words.fill("hookScoreOf", String(grade))),
        ]),
    ...(before === null
      ? []
      : [made("small", {}, "· ", words.fill("hookScoreBefore", String(before)))]),
  ];
}

/** The grade of a hook with what weighs most in it, and the rest once it is asked for. */
export function hookScore(tools: With) {
  const more = button("link", () => (fold.open ? fold.close() : fold.show(true)));
  const fold = tools.fold<true>(more.one);
  const label = made("dt");
  const [grade, weakest, notes, bars] = [made("span"), made("span"), made("span"), made("span")];
  const [secret, ran] = [made("span"), made("span")];
  grade.className = "grade";
  notes.className = "notes";
  bars.className = "bars";
  ran.className = "ran";
  const open = made("span", { className: "open" });
  const value = made("dd");
  const all = made("dd", { className: "details" });
  const one = made("div", { className: "score" });

  return (hook: Hooked, of: Measured): HTMLElement => {
    const { meter, words } = of;
    const { score } = meter;
    const said = score?.grade == null ? null : weakestSaid(of);
    const hides =
      score?.cap === "secret" ? undefined : score?.signals?.find((each) => each.kind === "secret");
    const isOpen = fold.open !== null;
    say(label, words.t("hookScoreLabel"));
    readOnly(grade, gradeSaid(of));
    say(weakest, said ?? "");
    readOnly(secret, hides ? [warns(signalSaid(hides, words))] : []);
    say(ran, factsSaid(of).join(" · "));
    readOnly(bars, hasSpark(meter) ? [sparkline(calendar(meter), words.t("hookSparkSaid"))] : []);
    place(open, [
      hasSpark(meter) ? bars : null,
      more.draw({ label: words.t(isOpen ? "hookScoreLess" : "hookScoreMore"), expanded: isOpen }),
    ]);
    const noted = hookNotes(hook, words);
    readOnly(notes, noted);
    place(value, [
      grade,
      said ? weakest : null,
      hides ? secret : null,
      ran,
      open,
      noted.length > 0 ? notes : null,
    ]);
    if (isOpen) readOnly(all, details(of, hook.look.version));
    place(one, [label, value, isOpen ? all : null]);
    return one;
  };
}
