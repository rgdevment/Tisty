import { useRef, useState } from "react";
import type { SheetWay } from "../api/pluginSheets";
import { fill, t } from "../locales";
import { useHosted } from "../plugins/host";
import { chooseSheet, kindNamed, settleSheet, useSheetWays } from "../plugins/sheets";
import { saidPlainly } from "../refusal";
import type { Word as Heard } from "./Card";
import Card from "./Card";
import Modal from "./Modal";
import { mild, strong } from "./Rows";

const COMMON = "";

const useNames = () => {
  const { plugins } = useHosted();
  return (id: string) => plugins.find((one) => one.id === id)?.name ?? id;
};

export default function PluginSheets({ fail }: { fail: (word?: Heard) => void }) {
  const ways = useSheetWays();
  const named = useNames();
  if (ways.length === 0) return null;
  const choose = (kind: string, plugin: string) =>
    void chooseSheet(kind, plugin || null).catch((e: unknown) =>
      fail({ card: "pluginSheets", text: saidPlainly(e) }),
    );
  return (
    <Card row="pluginSheets" which="pluginSheets">
      <p className="text-[12.5px] leading-snug text-soft">{t("pluginSheetsWhy")}</p>
      <ul>
        {ways.map((way) => (
          <li key={way.kind} className="mt-2">
            <label className="flex items-center gap-3 text-[13px]">
              <span className="min-w-0 flex-1">{kindNamed(way.kind)}</span>
              <select
                value={way.plugin ?? COMMON}
                onChange={(event) => choose(way.kind, event.target.value)}
                className="min-w-0 rounded-md border border-line bg-bg px-1.5 py-0.5 text-[12.5px]"
              >
                <option value={COMMON}>{t("pluginSheetCommon")}</option>
                {[...(way.plugin ? [way.plugin] : []), ...way.others].map((id) => (
                  <option key={id} value={id}>
                    {named(id)}
                  </option>
                ))}
              </select>
            </label>
          </li>
        ))}
      </ul>
    </Card>
  );
}

function Asked({ way }: { way: SheetWay }) {
  const named = useNames();
  const stay = useRef<HTMLButtonElement>(null);
  const [trouble, setTrouble] = useState<string>();
  const [busy, setBusy] = useState(false);
  const holds = way.plugin ? named(way.plugin) : t("pluginSheetCommon");
  const done = (work: Promise<void>) => {
    setBusy(true);
    work.catch((e: unknown) => setTrouble(saidPlainly(e))).finally(() => setBusy(false));
  };
  const keep = () => done(settleSheet(way.kind));
  return (
    <Modal title={fill("pluginSheetAskTitle", kindNamed(way.kind))} first={stay} onClose={keep}>
      <p className="text-[13px] leading-relaxed">{fill("pluginSheetAskNow", holds)}</p>
      <p className="mt-1 text-[12.5px] leading-relaxed text-faint">{t("pluginSheetAskWhy")}</p>
      {trouble && (
        <p role="alert" className="mt-3 text-[12.5px] text-urgent">
          {trouble}
        </p>
      )}
      <div className="mt-5 flex flex-wrap justify-end gap-2">
        {way.fresh.map((id) => (
          <button
            key={id}
            type="button"
            disabled={busy}
            className={mild}
            onClick={() => done(chooseSheet(way.kind, id))}
          >
            {fill("pluginSheetAskUse", named(id))}
          </button>
        ))}
        <button ref={stay} type="button" disabled={busy} className={strong} onClick={keep}>
          {fill("pluginSheetAskKeep", holds)}
        </button>
      </div>
    </Modal>
  );
}

export function PluginSheetAsk() {
  const way = useSheetWays().find((one) => one.fresh.length > 0);
  return way ? <Asked key={way.kind} way={way} /> : null;
}
