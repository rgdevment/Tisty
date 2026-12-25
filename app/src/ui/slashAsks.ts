import { open as pick } from "@tauri-apps/plugin-dialog";
import { useMemo } from "react";
import type { Asked, Asking } from "tisty-editor/edit";
import { allowedKinds, folderAllows, type Lodged } from "../folderAllows";
import { keptAll, pastedKept } from "../kept";
import { t } from "../locales";
import { makesDiagrams } from "../plugins/handed";
import { DIAGRAMS_PLUGIN, useHosted } from "../plugins/host";
import { openedOrWhy, standsIn, useWhereabouts, whereaboutsNow } from "../plugins/whereabouts";
import { saidPlainly } from "../refusal";
import { attachedPicked } from "../reshaping";
import type { Picked } from "./Picking";

const DIAGRAMS: ReadonlySet<Asked> = new Set<Asked>(["diagram", "diagramFrom"]);

type Asks = {
  readonly bolted: boolean;
  /** A document of its own, not a page of another, which alone takes new pages. */
  readonly leafy: boolean;
  readonly lodged: Lodged;
  readonly file: string | undefined;
  readonly tags: readonly string[];
  readonly linkable: Asking["linkable"];
  readonly headsOf: Asking["headsOf"];
  readonly onError: (problem: unknown) => void;
  readonly onPicked: (picked: Picked) => void;
};

const LEAFY: readonly Asked[] = [
  "newPage",
  "page",
  "doc",
  "newDoc",
  "newTask",
  "task",
  "icon",
  "file",
  "diagram",
  "diagramFrom",
];

const PAGED: readonly Asked[] = [
  "doc",
  "newDoc",
  "newTask",
  "task",
  "icon",
  "file",
  "diagram",
  "diagramFrom",
];

/** What a document's `/` may ask for, as its folder allows it, and how each ask is answered. */
export const useSlashAsks = ({
  bolted,
  leafy,
  lodged,
  file,
  tags,
  linkable,
  headsOf,
  onError,
  onPicked,
}: Asks): Asking | undefined => {
  const { agents, diary, agentFile } = lodged;
  const at = useWhereabouts(DIAGRAMS_PLUGIN);
  const diagrams = makesDiagrams(useHosted().plugins) || standsIn(at);
  return useMemo<Asking | undefined>(
    () =>
      bolted
        ? undefined
        : {
            kinds: allowedKinds(
              leafy ? LEAFY : PAGED,
              folderAllows({ agents, diary, agentFile }),
            ).filter((kind) => diagrams || !DIAGRAMS.has(kind)),
            tags,
            linkable,
            headsOf,
            pasted: (files) => pastedKept(files, onError),
            lost: (notice) => onError(notice ?? t("attachmentLost")),
            ask: (kind, at, put, first, before) => {
              if (kind === "file") {
                // An attachment as a document's first words would become its title.
                if (first) return onError(t("fileNeedsTitle"));
                pick({ multiple: true })
                  .then(attachedPicked)
                  .then((all) => keptAll(all, onError))
                  .then((text) => {
                    if (text && !put(text)) onError(t("attachmentLost"));
                  })
                  .catch((error_) => onError(saidPlainly(error_)));
                return;
              }
              // A card as a document's first words would become its title, which the core refuses.
              if (kind !== "icon" && first)
                return onError(
                  t(
                    kind.startsWith("diagram")
                      ? "diagramNeedsTitle"
                      : kind.startsWith("create:")
                        ? "pluginCreateNeedsTitle"
                        : kind === "task" || kind === "newTask"
                          ? "taskNeedsTitle"
                          : "leafNeedsTitle",
                  ),
                );
              const picked = () => onPicked({ kind, at, put, file, before });
              if (!DIAGRAMS.has(kind) || whereaboutsNow(DIAGRAMS_PLUGIN) === "open")
                return picked();
              void openedOrWhy(DIAGRAMS_PLUGIN).then((why) => (why ? onError(why) : picked()));
            },
          },
    [
      bolted,
      leafy,
      agents,
      diary,
      agentFile,
      diagrams,
      onError,
      onPicked,
      file,
      tags,
      linkable,
      headsOf,
    ],
  );
};
