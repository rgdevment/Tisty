// A path read whole: each name is set apart, so one written right to left never swaps places with the next, and
// blanks show as many as there are.
export default function PathSaid({ at }: { at: string }) {
  let start = 0;
  return (
    <span className="whitespace-pre-wrap break-all font-mono">
      {at.split(/(?<=[\\/])/).map((name) => {
        const key = start;
        start += name.length;
        return <bdi key={key}>{name}</bdi>;
      })}
    </span>
  );
}
