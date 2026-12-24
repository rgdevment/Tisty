import { onAsked } from "../sdk/bridge.ts";
import { keepIdea } from "./handlers/keep-idea.ts";
import { wordsIn } from "./words/index.ts";

onAsked("capture.keep", ({ text }) => keepIdea(text, wordsIn(document.documentElement.lang)));
