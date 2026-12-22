import { useCallback, useEffect, useRef, useState } from "react";
import {
  type HeldByPlugin,
  type ShareParcel,
  type ShareWays,
  sharedByPlugin,
  shareLetGo,
  shareParcel,
  shareWayChosen,
  shareWays,
} from "../api/shareWays";
import { copied } from "../core";
import { PLUGINS } from "../featureFlags";
import { fill, perCount, t, type Word } from "../locales";
import { openPlugins } from "../plugins/host";
import { providerOf } from "../plugins/providing";
import { deleteThrough, ShareRefusal, type ShareRefused, shareThrough } from "../plugins/sharing";
import Modal from "./Modal";
import SecretsFound from "./SecretsFound";
import Sharing from "./Sharing";

const LASTS = [7, 30, 90];
const USUAL_DAYS = 30;

const QUIET = "h-8 rounded-md border border-line px-3 text-[12.5px] hover:bg-hover";
const MAIN =
  "h-8 rounded-md bg-accent px-3 text-[12.5px] font-semibold text-white disabled:opacity-50";

// A plugin that is gone has only its id left to be called by.
export const pluginNamed = (id: string): string =>
  openPlugins().find((one) => one.id === id)?.name ?? id;

const SAID: Partial<Record<ShareRefused, Word>> = {
  "too-big": "shareWaySaidTooBig",
  quota: "shareWaySaidQuota",
  busy: "shareWaySaidSlow",
  full: "shareWaySaidFull",
  absent: "shareWaySaidOff",
};

// A plugin's own no is said in Tisty's words; anything else it does is an answer that never came.
const saidBy = (plugin: string, problem: unknown): string => {
  const word = problem instanceof ShareRefusal ? SAID[problem.code] : undefined;
  return fill(word ?? "shareWaySaidNothing", pluginNamed(plugin));
};

const nothingStays = ({ stays }: ShareParcel) =>
  stays.pictures + stays.files + stays.pages + stays.languages === 0;

interface PickProps {
  readonly ways: ShareWays;
  readonly onPicked: (plugin: string | null) => void;
  readonly onClose: () => void;
}

function Pick({ ways, onPicked, onClose }: PickProps) {
  const { plugins, usual } = ways;
  const gone = usual !== null && !plugins.includes(usual);
  const [picked, setPicked] = useState<string | null | undefined>(gone ? undefined : usual);
  const row = (plugin: string | null) => (
    <label
      key={plugin ?? ""}
      className="flex cursor-pointer items-start gap-2 rounded-[10px] border border-hair px-3.5 py-2.5 has-[:checked]:border-accent"
    >
      <input
        type="radio"
        name="way"
        className="mt-0.5"
        checked={picked === plugin}
        onChange={() => setPicked(plugin)}
      />
      <span className="flex flex-col gap-0.5">
        <span className="text-[13px] font-medium">{plugin ? pluginNamed(plugin) : "Folio"}</span>
        <span className="text-[11.5px] leading-relaxed text-faint">
          {t(plugin ? "shareWayPluginWhy" : "shareWayFolioWhy")}
        </span>
      </span>
    </label>
  );
  return (
    <Modal title={t("shareTitle")} onClose={onClose} wide>
      <div className="flex flex-col gap-4">
        {gone && (
          <output className="text-[12.5px] leading-relaxed text-hue-amber">
            {fill("shareWayGone", pluginNamed(usual))}
          </output>
        )}
        <fieldset className="flex flex-col gap-2">
          <legend className="mb-2 text-[12.5px] font-semibold">{t("shareWayWith")}</legend>
          {[null, ...plugins].map(row)}
        </fieldset>
        <p className="text-[11.5px] leading-relaxed text-faint">{t("shareWayKept")}</p>
        <div className="flex justify-end gap-2">
          <button type="button" onClick={onClose} className={QUIET}>
            {t("shareCancel")}
          </button>
          <button
            type="button"
            disabled={picked === undefined}
            onClick={() => picked !== undefined && onPicked(picked)}
            className={MAIN}
          >
            {t("shareWayGo")}
          </button>
        </div>
      </div>
    </Modal>
  );
}

interface LookProps {
  readonly title: string;
  readonly parcel: ShareParcel;
  readonly trouble: string | null;
  readonly onSend: (days: number) => void;
  readonly onClose: () => void;
}

function Look({ title, parcel, trouble, onSend, onClose }: LookProps) {
  const [days, setDays] = useState(USUAL_DAYS);
  const risky = parcel.secrets.length > 0;
  return (
    <Modal title={t("shareTitle")} onClose={onClose} wide>
      <p className="-mt-2 mb-4 truncate text-[12.5px] text-soft">{title}</p>
      <div className="flex flex-col gap-4">
        {trouble && (
          <p role="alert" className="text-[12.5px] leading-relaxed text-hue-amber">
            {trouble}
          </p>
        )}
        <SecretsFound secrets={parcel.secrets} />
        <p className="text-[12.5px] leading-relaxed">
          {fill("shareWayGoes", pluginNamed(parcel.plugin), parcel.hosts.join(", "))}
        </p>
        {!nothingStays(parcel) && (
          <p className="text-[12.5px] leading-relaxed text-soft">{t("shareWayStays")}</p>
        )}
        <label className="flex items-center justify-between gap-3 text-[13px] font-medium">
          {t("shareWayLasts")}
          <select
            value={days}
            onChange={(e) => setDays(Number(e.target.value))}
            className="h-8 rounded-md border border-line bg-bg px-2 text-[12.5px] font-normal"
          >
            {LASTS.map((one) => (
              <option key={one} value={one}>
                {perCount("shareWayDays", one)}
              </option>
            ))}
          </select>
        </label>
        <div className="flex justify-end gap-2">
          <button type="button" onClick={onClose} className={QUIET}>
            {t("shareCancel")}
          </button>
          <button type="button" onClick={() => onSend(days)} className={MAIN}>
            {t(risky ? "shareGoAnyway" : "shareGo")}
          </button>
        </div>
      </div>
    </Modal>
  );
}

interface HoldingProps {
  readonly held: HeldByPlugin;
  readonly here: boolean;
  readonly again: boolean;
  readonly fresh: boolean;
  readonly trouble: string | null;
  readonly onAgain: () => void;
  readonly onStop: () => void;
  readonly onForget: () => void;
  readonly onClose: () => void;
}

function Holding(props: HoldingProps) {
  const { held, here, again, fresh, trouble, onAgain, onStop, onForget, onClose } = props;
  const [stopping, setStopping] = useState(false);
  const named = pluginNamed(held.plugin);
  const why = here ? t("shareWayHeldWhy") : fill("shareWayNotHere", named);
  return (
    <Modal title={fill("shareWayHeld", named)} onClose={onClose} wide>
      <div className="flex flex-col gap-4">
        {trouble && (
          <p role="alert" className="text-[12.5px] leading-relaxed text-hue-amber">
            {trouble}
          </p>
        )}
        {fresh && <output className="text-[12.5px] text-soft">{t("sharedDoneCopied")}</output>}
        <div className="flex flex-col gap-1">
          <div className="flex items-baseline justify-between gap-2 text-[12.5px] font-medium">
            <span>{t("shareLinkRead")}</span>
            <button
              type="button"
              onClick={() => void copied(held.link).catch(() => {})}
              className="text-[11.5px] font-normal text-accent"
            >
              {t("shareCopy")}
            </button>
          </div>
          <span className="truncate rounded-md bg-hover px-2 py-1.5 font-mono text-[11.5px] text-soft">
            {held.link}
          </span>
        </div>
        <p className="text-[12.5px] leading-relaxed text-soft">
          {stopping ? fill("shareWayStopAsk", named) : why}
        </p>
        <div className="flex justify-end gap-2">
          {stopping ? (
            <>
              <button type="button" onClick={() => setStopping(false)} className={QUIET}>
                {t("shareCancel")}
              </button>
              <button type="button" onClick={onStop} className={`${QUIET} text-hue-red`}>
                {t("shareStop")}
              </button>
            </>
          ) : (
            <>
              {(!here || trouble) && (
                <button type="button" onClick={onForget} className={`${QUIET} text-hue-red`}>
                  {t("shareWayForget")}
                </button>
              )}
              {here && (
                <button
                  type="button"
                  onClick={() => setStopping(true)}
                  className={`${QUIET} text-hue-red`}
                >
                  {t("shareStop")}
                </button>
              )}
              {again && (
                <button type="button" onClick={onAgain} className={QUIET}>
                  {t("shareWayAgain")}
                </button>
              )}
              <button type="button" onClick={onClose} className={MAIN}>
                {t("shareFinish")}
              </button>
            </>
          )}
        </div>
      </div>
    </Modal>
  );
}

type Step =
  | { at: "reading" }
  | { at: "folio" }
  | { at: "picking"; ways: ShareWays }
  | { at: "looking"; parcel: ShareParcel; trouble: string | null }
  | { at: "asking"; plugin: string }
  | {
      at: "held";
      held: HeldByPlugin;
      here: boolean;
      // Folio holds it too, or plugins may no longer take it: it can be stopped, never sent again.
      done: boolean;
      fresh: boolean;
      trouble: string | null;
    };

type Props = Parameters<typeof Sharing>[0];

const canAnswer = (ways: ShareWays, plugin: string) =>
  ways.plugins.includes(plugin) && providerOf(plugin) !== undefined;

// Asked before anything of Folio's is, so whoever shares another way never reaches it. With no plugin that shares,
// and Folio as the way, the person sees Folio's own dialog and nothing else.
function ShareAnyWay(props: Props) {
  const { doc, title, onClose, onError } = props;
  const [step, setStep] = useState<Step>({ at: "reading" });
  const live = useRef(true);
  const asked = useRef({ onClose, onError });
  asked.current = { onClose, onError };

  const failed = useCallback((problem: unknown) => {
    if (!live.current) return;
    asked.current.onClose();
    asked.current.onError?.(problem);
  }, []);

  const goTo = useCallback((next: Step) => {
    if (live.current) setStep(next);
  }, []);

  const lookOver = useCallback(
    () =>
      shareParcel(doc)
        .then((parcel) => goTo({ at: "looking", parcel, trouble: null }))
        .catch(failed),
    [doc, failed, goTo],
  );

  useEffect(() => {
    live.current = true;
    void shareWays(doc)
      .then((ways) => {
        const { held, usual, plugins, withFolio, keptFromPlugins } = ways;
        if (held) {
          const here = canAnswer(ways, held.plugin);
          const done = withFolio || keptFromPlugins;
          return goTo({ at: "held", held, here, done, fresh: false, trouble: null });
        }
        if (withFolio || keptFromPlugins || (usual === null && plugins.length === 0))
          return goTo({ at: "folio" });
        return goTo({ at: "picking", ways });
      })
      .catch(failed);
    return () => {
      live.current = false;
    };
  }, [doc, failed, goTo]);

  const picked = (plugin: string | null) => {
    goTo({ at: "reading" });
    void shareWayChosen(plugin)
      .then(() => (plugin === null ? goTo({ at: "folio" }) : lookOver()))
      .catch(failed);
  };

  // The words that go are the ones the person just looked at, and the link is kept before it is shown.
  const send = async (parcel: ShareParcel, days: number) => {
    const { plugin, hosts, share: was } = parcel;
    const provider = providerOf(plugin);
    const told = (trouble: string) => goTo({ at: "looking", parcel, trouble });
    if (!provider) return told(t("shareWayUnavailable"));
    goTo({ at: "asking", plugin });
    let sent: { share: string; link: string };
    try {
      sent = await shareThrough(
        provider,
        { id: plugin, hosts },
        {
          doc: parcel.doc,
          title: parcel.title || title,
          text: parcel.text,
          ttlDays: days,
          ...(was === null ? {} : { share: was }),
        },
      );
    } catch (problem) {
      return told(saidBy(plugin, problem));
    }
    try {
      const link = await sharedByPlugin(doc, { plugin, ...sent });
      const held = { plugin, share: sent.share, link };
      // A plugin that gave it another name still holds the one before, which nothing here would name any more.
      if (was !== null && was !== sent.share) void deleteThrough(provider, was).catch(() => {});
      if (live.current) void copied(link).catch(() => {});
      goTo({ at: "held", held, here: true, done: false, fresh: true, trouble: null });
    } catch (problem) {
      // A link this computer could not keep could never be stopped from here, so it is taken back at once.
      if (was === null) await deleteThrough(provider, sent.share).catch(() => {});
      failed(problem);
    }
  };

  const letGo = () => shareLetGo(doc).then(asked.current.onClose, failed);

  const stop = (was: Extract<Step, { at: "held" }>) => {
    const { held } = was;
    const provider = providerOf(held.plugin);
    const back = { ...was, here: provider !== undefined, fresh: false };
    if (!provider) return goTo({ ...back, trouble: null });
    const told = (problem: unknown) => goTo({ ...back, trouble: saidBy(held.plugin, problem) });
    goTo({ at: "asking", plugin: held.plugin });
    void deleteThrough(provider, held.share).then(letGo, told);
  };

  switch (step.at) {
    case "reading":
      return (
        <Modal title={t("shareTitle")} onClose={onClose} wide>
          <output className="text-[13px] text-soft">{t("shareLooking")}</output>
        </Modal>
      );
    case "folio":
      return <Sharing {...props} />;
    case "picking":
      return <Pick ways={step.ways} onPicked={picked} onClose={onClose} />;
    case "looking":
      return (
        <Look
          title={title}
          parcel={step.parcel}
          trouble={step.trouble}
          onSend={(days) => void send(step.parcel, days)}
          onClose={onClose}
        />
      );
    case "asking":
      return (
        <Modal title={t("shareTitle")} wide>
          <output className="text-[13px]">
            {fill("shareWaySending", pluginNamed(step.plugin))}
          </output>
        </Modal>
      );
    case "held":
      return (
        <Holding
          held={step.held}
          here={step.here}
          again={step.here && !step.done}
          fresh={step.fresh}
          trouble={step.trouble}
          onAgain={() => {
            goTo({ at: "reading" });
            void lookOver();
          }}
          onStop={() => stop(step)}
          onForget={() => void letGo()}
          onClose={onClose}
        />
      );
  }
}

// Folio's terms are asked again only for what it already holds, so that goes straight to it.
export default function ShareWay(props: Props) {
  return PLUGINS && !props.termsOnly ? <ShareAnyWay {...props} /> : <Sharing {...props} />;
}
