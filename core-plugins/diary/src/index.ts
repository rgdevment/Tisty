import { addEntry, hear, hello } from "./bridge";
import { whyNot, wordsIn } from "./words";

hear("capture", async ({ text }) => {
  try {
    await addEntry({ type: "diary", text });
    return null;
  } catch (problem) {
    const { look } = await hello();
    return { refused: whyNot(wordsIn(look.language), problem) };
  }
});
