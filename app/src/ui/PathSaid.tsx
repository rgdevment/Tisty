import { Fragment } from "react";
import { plainToSee } from "./unseen";

// A path read whole: each name is set apart, so one written right to left never swaps places with the next, and
// blanks show as many as there are. What would hide or turn it around is spelled out.
export default function PathSaid({ at }: { at: string }) {
  let start = 0;
  return (
    <span className="whitespace-pre-wrap [overflow-wrap:anywhere] font-mono">
      {at.split(/(?<=[\\/])/).map((name) => {
        const key = start;
        start += name.length;
        return (
          <Fragment key={key}>
            <bdi>{plainToSee(name)}</bdi>
            <wbr />
          </Fragment>
        );
      })}
    </span>
  );
}
