import { onCommands } from "../sdk/bridge.ts";
import { addReview } from "./handlers/add-review.ts";
import { wordsIn } from "./words/index.ts";

onCommands({
  "add-review": () => addReview(wordsIn(document.documentElement.lang)),
});
