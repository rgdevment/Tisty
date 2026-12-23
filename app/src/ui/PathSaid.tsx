import { Fragment } from "react";

// A path read whole: each name is set apart, so one written right to left never swaps places with the next, and
// blanks show as many as there are.
export default function PathSaid({ at }: { at: string }) {
  let start = 0;
  return (
    <span className="whitespace-pre-wrap [overflow-wrap:anywhere] font-mono">
      {at.split(/(?<=[\\/])/).map((name) => {
        const key = start;
        start += name.length;
        return (
          <Fragment key={key}>
            <bdi>{name}</bdi>
            <wbr />
          </Fragment>
        );
      })}
    </span>
  );
}
