import { addEntry, hear, hello, Unkept } from "./bridge";
import { whyNot, wordsIn } from "./words";

hear("capture.keep", async ({ text }) => {
  const { look } = await hello();
  const words = wordsIn(look.language);
  try {
    await addEntry({ type: "ideas", text, title: words.ideas });
    return null;
  } catch (problem) {
    throw new Unkept(whyNot(words, problem));
  }
});
