import type { TaskCard } from "tisty-api";

const two = (part: number) => String(part).padStart(2, "0");

/** The day where the person is, as Tisty writes one. */
export const dayOf = (now: Date): string =>
  `${now.getFullYear()}-${two(now.getMonth() + 1)}-${two(now.getDate())}`;

/** Whether its deadline was before today. One due today is not late yet, whatever its hour. */
export const isOverdue = ({ deadline }: TaskCard, today: string): boolean =>
  deadline !== null && deadline.slice(0, 10) < today;
