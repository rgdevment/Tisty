import { ending, SEEABLE } from "./files";

export const pictured = (href: string): boolean => SEEABLE.includes(ending(href));
