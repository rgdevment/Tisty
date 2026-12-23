import type { Answered, UiSaveArgs } from "tisty-api";
import { t } from "../locales";
import type { Method, Methods } from "./bridge";
import { COPY_METHOD } from "./opening";
import { SAVE_METHOD } from "./saving";

const PICTURES: readonly string[] = ["png", "jpg", "svg"];

const saidOf = (method: string, args: unknown, answer: unknown): string | null => {
  if (method === SAVE_METHOD) {
    if ((answer as Answered | null)?.answer !== "done") return null;
    const picture = PICTURES.includes((args as UiSaveArgs).kind);
    return t(picture ? "pluginBlockImageSaved" : "pluginBlockFileSaved");
  }
  if (method !== COPY_METHOD) return null;
  const asked = args as Record<string, unknown>;
  if (asked.png !== undefined) return t("pluginBlockImageCopied");
  return asked.text === undefined ? null : t("pluginBlockTextCopied");
};

/** Tisty says what it did for the person, so the page needs no line of its own for it. */
export const tellsDone = (methods: Methods, tell: (said: string) => void): Methods =>
  Object.fromEntries(
    Object.entries(methods).map(([name, method]) => [
      name,
      {
        ...method,
        run: async (...given: Parameters<Method["run"]>) => {
          const [args, , waiting] = given;
          const work = method.run(...given);
          // The person chooses where in their own time, which is no silence of the page that waits for it.
          const answer = await (method.patient && waiting ? waiting(work) : work);
          const said = saidOf(name, args, answer);
          if (said) tell(said);
          return answer;
        },
      },
    ]),
  );
