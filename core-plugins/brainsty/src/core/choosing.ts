/** How the person left the view: what moves, whether the files of the agents show and whether the legend is open. */
export interface Choices {
  readonly travellers: boolean;
  readonly turning: boolean;
  readonly agents: boolean;
  readonly legend: boolean;
}
export type Choice = keyof Choices;

// Both motions come on until the person turns one off in the legend, whatever the system says of motion.
export const AT_FIRST: Choices = { travellers: true, turning: true, agents: false, legend: false };
