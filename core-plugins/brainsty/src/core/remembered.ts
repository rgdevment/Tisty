/** Does it again only when it is told something new, and gives back meanwhile what it gave last. */
export function remembered<A extends readonly unknown[], T>(
  run: (...told: A) => T,
): (...told: A) => T {
  let last: { readonly told: A; readonly value: T } | null = null;
  return (...told) => {
    if (!last || last.told.some((one, at) => !Object.is(one, told[at]))) {
      last = { told, value: run(...told) };
    }
    return last.value;
  };
}
