/** Whether it runs on a Mac, for a shortcut that is another one there. */
export const onMac = (): boolean => /mac/i.test(navigator.userAgent);

/** Whether the key of the shortcuts is down: Command on a Mac, and Ctrl elsewhere. */
export const modKey = ({
  metaKey,
  ctrlKey,
}: Pick<KeyboardEvent, "metaKey" | "ctrlKey">): boolean => (onMac() ? metaKey : ctrlKey);
