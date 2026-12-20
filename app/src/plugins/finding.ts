import type { OpenAsked } from "tisty-api";
import { opened, shownInFolder } from "../api/attachments";
import { docAddress } from "../api/documents";
import { taskAddress, taskOf } from "../api/tasks";
import { type Desk, seeing } from "../desk";
import { saidPlainly } from "../refusal";
import type { Found } from "./opening";

type Hands = Pick<Desk, "papers" | "openDoc" | "setChosen" | "opening" | "setError" | "choose">;

// A doc is named by its docs.list id or by the file its links name; Rust reads it by the first.
export const finderOf =
  (desk: Hands) =>
  (asked: OpenAsked): Found | undefined => {
    if (asked.tag !== undefined) {
      const tag = asked.tag;
      return {
        read: ["links.card", `#${tag}`],
        open: () => desk.choose({ named: "tags", tags: [tag] }),
      };
    }
    if (asked.file !== undefined) {
      const file = asked.file;
      const open = asked.folder ? shownInFolder : opened;
      return {
        read: ["files.facts", file],
        open: () => open(file).catch((e: unknown) => desk.setError(saidPlainly(e))),
      };
    }
    const id = asked.task;
    if (id === undefined) {
      const doc = desk.papers.docs.find((one) => one.id === asked.doc || one.file === asked.doc);
      return (
        doc && {
          read: ["docs.read", doc.id],
          open: () => desk.openDoc(doc.file),
          address: () => docAddress(doc.file),
        }
      );
    }
    const open = () =>
      taskOf(id).then(
        (task) => {
          desk.setChosen(seeing(task));
          desk.opening(task);
        },
        (e: unknown) => desk.setError(saidPlainly(e)),
      );
    return { read: ["tasks.get", id], open, address: () => Promise.resolve(taskAddress(id)) };
  };
