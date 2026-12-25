import { onAsked } from "../sdk/bridge.ts";
import { keepCapture } from "./handlers/keep-capture.ts";
import { wordsIn } from "./words/index.ts";

onAsked("capture.keep", ({ text }) => keepCapture(text, wordsIn(document.documentElement.lang)));
