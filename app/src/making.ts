import { HUES } from "tisty-editor/read";
import { docNewDiagram } from "./api/documents";
import { docNew, docs, docWrite, type Folded, folderAdd } from "./core";
import { fenced, type Start, startOf } from "./diagrams";
import { trail } from "./folders";
import { locale, t } from "./locales";
import { docCard } from "./markdown";
import { type Creating, startedAs } from "./plugins/creating";

export interface Born {
  id: string;
  said: string;
}

export const spawned = (name: string, folder?: string, pageOf?: string): Promise<Born> => {
  const said = name.trim();
  if (!said) return Promise.reject(new Error("untitled"));
  return docNew(folder, pageOf)
    .then((made) => docWrite(made.id, `# ${said}\n\n`).then(() => made))
    .then((made) => ({ id: made.id, said: docCard(made.id, said) }));
};

export interface Drafted {
  readonly id: string;
  readonly title: string;
  readonly folder: string;
  // In bytes, as the core counts, since the diagram window finds its block by it.
  readonly at: number;
  readonly source: string;
}

export const DIAGRAMS_ICON = "shapes";
export const DIAGRAMS_HUE = "purple";

interface Home {
  readonly title: string;
  readonly icon?: string;
  readonly hue?: string;
}

const diagramsHome = (): Home => ({
  title: t("diagramsFolder"),
  icon: DIAGRAMS_ICON,
  hue: DIAGRAMS_HUE,
});

// Diagrams made outside any folder gather in one, found by its name rather than a setting kept somewhere.
const homeOf = async (into: string | undefined, home: Home): Promise<string> => {
  if (into) return into;
  const named = home.title.normalize("NFC");
  // The list on screen may be a round behind, and a second folder of the same name is never refused.
  const { folders } = await docs();
  const found = folders.find((one) => !one.away && !one.parent && one.name === named);
  if (found) return found.id;
  return folderAdd(
    named,
    undefined,
    home.icon,
    HUES.find((one) => one === home.hue),
  );
};

const written = async <F extends string | undefined>(
  said: string,
  folder: F,
  source: string,
  fence: string,
) => {
  const head = `# ${said}\n\n`;
  const made = await docNewDiagram(folder);
  await docWrite(made.id, `${head}${fence}\n`);
  return { id: made.id, title: said, folder, at: new TextEncoder().encode(head).length, source };
};

export const draftedBy = async (
  name: string,
  create: Creating,
  start: string,
  into?: string,
): Promise<Omit<Drafted, "folder"> & { readonly folder?: string }> => {
  const said = name.trim();
  if (!said) throw new Error("untitled");
  const { source, fence } = await startedAs(create, start);
  const home = create.item.folder;
  const folder = home ? await homeOf(into, home) : into;
  return written(said, folder, source, fence);
};

export const drafted = async (name: string, kind: Start, into?: string): Promise<Drafted> => {
  const said = name.trim();
  if (!said) throw new Error("untitled");
  const folder = await homeOf(into, diagramsHome());
  const source = startOf(kind, locale());
  return written(said, folder, source, fenced(source));
};

// The window names the folder it was made in; one made a moment ago is not on the list yet.
export const placeOf = (folders: Folded[], folder: string, home = t("diagramsFolder")): string =>
  trail(folders, folder) || home;
