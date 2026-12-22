import { addEntry, hear, hello } from "./bridge";
import { whyNot, wordsIn } from "./words";

hear("capture", async ({ text }) => {
  const { look } = await hello();
  const words = wordsIn(look.language);
  try {
    await addEntry({ type: "ideas", text, title: words.ideas });
    return null;
  } catch (problem) {
    return { refused: whyNot(words, problem) };
  }
});
