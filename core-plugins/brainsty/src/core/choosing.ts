export interface Choices {
  readonly travellers: boolean;
  readonly turning: boolean;
  readonly agents: boolean;
  readonly legend: boolean;
}
export type Choice = keyof Choices;

// Both motions come on until the person turns one off in the legend, whatever the system says of motion.
export const AT_FIRST: Choices = { travellers: true, turning: true, agents: false, legend: false };
