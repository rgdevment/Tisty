import { stored } from "./stored";

export const upcomingKept = stored<{ hidden: boolean }>("tisty.upcoming", (said) => ({
  hidden: said.hidden === true,
}));
