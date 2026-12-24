/** A day as Tisty writes it, `2026-12-21` or `2026-12-21T09:30`, as a person reads it. */
export function dayIn(language: string): (day: string) => string {
  const said = new Intl.DateTimeFormat(language, {
    day: "numeric",
    month: "short",
    year: "numeric",
  });
  // Read with an hour: a bare day would be taken for midnight in Greenwich, the day before in America.
  return (day) => said.format(new Date(`${day.slice(0, 10)}T12:00`));
}
