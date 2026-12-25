import { Position as TheirSide, getSmoothStepPath as theirPath } from "@xyflow/system";
import { describe, expect, it } from "vitest";
import { getSmoothStepPath, Position } from "../../../packages/tisty-diagrams/src/smoothstep";

describe("the stepped lines of the studio", () => {
  const SIDES = ["Left", "Top", "Right", "Bottom"] as const;
  const FAR = [0, 5, 17, 18, 19, 36, 40, -18, -7.5, 120, 333.3, -250];
  const CENTERS = [
    {},
    { centerX: 60 },
    { centerY: -30 },
    { centerX: 10, centerY: 10 },
    { centerX: 0, centerY: 0 },
  ];

  it.each(SIDES.flatMap((from) => SIDES.map((to) => [from, to] as const)))(
    "are the ones of React Flow, number by number, from %s to %s",
    (from, to) => {
      expect(Position[from]).toBe(TheirSide[from]);
      for (const targetX of FAR)
        for (const targetY of FAR)
          for (const center of CENTERS) {
            const step = {
              sourceX: 0,
              sourceY: 0,
              sourcePosition: TheirSide[from],
              targetX,
              targetY,
              targetPosition: TheirSide[to],
              borderRadius: 6,
              offset: 18,
              ...center,
            };
            expect(getSmoothStepPath(step)).toEqual(theirPath(step).slice(0, 3));
          }
    },
  );
});
