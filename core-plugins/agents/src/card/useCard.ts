import { useCallback, useEffect, useRef, useState } from "react";
import type { AgentDoc, HookLook, HookMeter as Meter, SkillMeter } from "tisty-api";
import { whyNot, whyUnread } from "../refusals";
import { folderOf } from "../skillHead";
import { meterFor } from "../skillUse";
import { agentDoc, hookOf, meters, wordsOf } from "../tisty";
import { showTree } from "../tree";

export interface Read {
  readonly doc: AgentDoc;
  readonly body: string;
  readonly meter?: SkillMeter;
  readonly hook?: Hooked;
}

export interface Hooked {
  readonly look: HookLook;
  readonly meter?: Meter;
  readonly measured: boolean;
}

export interface Hands {
  readonly busy: boolean;
  /** Calls at once: Tisty only takes a question within a second of the click. */
  readonly ask: (question: () => Promise<{ answer: "done" | "declined" }>) => Promise<boolean>;
  readonly failed: (why: unknown) => void;
  readonly unread: (why: unknown) => void;
}

const metered = () => meters().catch(() => null);

const skillRead = async (doc: AgentDoc): Promise<Partial<Read>> => {
  const all = await metered();
  return { meter: all?.countsSkills ? meterFor(all.skills, folderOf(doc)) : undefined };
};

const hookRead = async (id: string): Promise<Partial<Read>> => {
  const [look, all] = await Promise.all([hookOf(id), metered()]);
  const meter = all?.hooks.find((one) => one.doc === id);
  return { hook: { look, meter, measured: all?.countsSkills ?? false } };
};

const readOf = async (id: string): Promise<Read | null> => {
  const doc = await agentDoc(id);
  if (!doc) return null;
  const more =
    doc.kind === "skill"
      ? skillRead(doc)
      : doc.kind === "hook"
        ? hookRead(id).catch(() => ({}))
        : {};
  const [body, rest] = await Promise.all([wordsOf(id), more]);
  return { doc, body, ...rest };
};

export function useCard(id: string, turn: number) {
  const [read, setRead] = useState<{ id: string; one: Read | null } | null>(null);
  const [refused, setRefused] = useState<string | null>(null);
  const [unread, setUnread] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const latest = useRef(0);
  const failed = useCallback((why: unknown) => setRefused(whyNot(why)), []);
  const unshown = useCallback((why: unknown) => setRefused(whyUnread(why)), []);
  const reread = useCallback(async () => {
    latest.current += 1;
    const mine = latest.current;
    try {
      const one = await readOf(id);
      if (mine !== latest.current) return;
      setRead({ id, one });
      setUnread(null);
    } catch (why) {
      if (mine === latest.current) setUnread(whyNot(why));
    }
  }, [id]);
  useEffect(() => {
    void reread();
    return () => {
      latest.current += 1;
    };
  }, [reread, turn]);
  useEffect(() => setRefused(null), [id]);
  const ask: Hands["ask"] = async (question) => {
    setRefused(null);
    setBusy(true);
    try {
      const { answer } = await question();
      await reread();
      void showTree();
      return answer === "done";
    } catch (why) {
      failed(why);
      return false;
    } finally {
      setBusy(false);
    }
  };
  const mine = read?.id === id ? read : null;
  const trouble = refused ?? unread;
  return {
    read: mine?.one ?? null,
    settled: mine !== null || trouble !== null,
    trouble,
    hands: { busy, ask, failed, unread: unshown },
  };
}
