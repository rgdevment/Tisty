import { updateItem } from "../attention";
import type { Ready } from "../core";
import { parted, skippedHere } from "../skipped";
import { useStored } from "../stored";
import { useNoon } from "../today";

/** The update to announce outside its own page: none while the person put it off. By the day, so the window is not drawn each minute. */
export const useOffered = (ready: Ready | null): Ready | null => {
  const skips = useStored(skippedHere);
  const noon = useNoon();
  return parted(updateItem(ready), skips, noon).skipped.length > 0 ? null : ready;
};
