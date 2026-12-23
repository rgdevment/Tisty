import { opened, shownInFolder } from "../api/attachments";
import { docAddress } from "../api/documents";
import { taskAddress, taskOf } from "../api/tasks";
import { type Desk, seeing } from "../desk";
import { saidPlainly } from "../refusal";
import type { Found, Thing } from "./opening";

type Hands = Pick<Desk, "papers" | "openDoc" | "setChosen" | "opening" | "setError" | "choose">;

export const finderOf =
  (desk: Hands) =>
  ({ kind, id, inFolder }: Thing): Found | undefined => {
    if (kind === "tag")
      return {
        read: ["links.getCard", `#${id}`],
        open: () => desk.choose({ named: "tags", tags: [id] }),
      };
    if (kind === "file") {
      const open = inFolder ? shownInFolder : opened;
      return {
        read: ["links.getFile", id],
        open: () => open(id).catch((e: unknown) => desk.setError(saidPlainly(e))),
      };
    }
    if (kind === "doc") {
      const doc = desk.papers.docs.find((one) => one.file === id);
      return (
        doc && {
          read: ["docs.get", doc.file],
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
