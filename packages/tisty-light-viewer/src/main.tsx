import { render } from "@solidjs/web";
import "tisty-sheet/tokens.css";
import "tisty-sheet/page.css";
import "./frame.css";
import App from "./App";
import { closed } from "./host";
import { dictionaryFor, tongueOf } from "./words";

const asked = new URLSearchParams(location.search).get("locale");
document.documentElement.lang = tongueOf(asked);

document.addEventListener("contextmenu", (e) => {
  if (!(e.target as HTMLElement).closest("input")) e.preventDefault();
});

const dictionary = await dictionaryFor(asked);

render(
  () => <App asked={asked} dictionary={dictionary} close={() => void closed()} />,
  document.getElementById("root") as HTMLElement,
);
