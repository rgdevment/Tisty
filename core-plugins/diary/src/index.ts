import { addEntry, hear, hello, Unkept } from "./bridge";
import { whyNot, wordsIn } from "./words";

hear("capture.keep", async ({ text }) => {
  try {
    await addEntry({ type: "diary", text });
    return null;
  } catch (problem) {
    const { look } = await hello();
    throw new Unkept(whyNot(wordsIn(look.language), problem));
  }
});
