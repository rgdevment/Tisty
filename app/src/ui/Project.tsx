import { useAsked } from "../asked";
import { type Task, taskOf } from "../core";
import { fill, t } from "../locales";

interface Props {
  whole: string;
  tasks: Task[];
  onClear: () => void;
}

/// The project a view is narrowed to, named by its whole task and taken away in one click.
export default function Project({ whole, tasks, onClear }: Props) {
  const here = tasks.find((one) => one.id === whole)?.title;
  // A whole the view does not show (closed, or past the column) is asked for by its id.
  const asked = useAsked(
    () => (here ? Promise.resolve(here) : taskOf(whole).then((one) => one.title)),
    [whole, here],
    () => {},
  );
  const name = here ?? asked ?? t("projectOnly");
  return (
    <button
      type="button"
      aria-pressed={true}
      aria-label={fill("projectClear", name)}
      title={fill("projectClear", name)}
      onClick={onClear}
      className="flex min-w-0 max-w-[16rem] items-center gap-1 rounded-full border border-ink bg-ink px-2.5 py-0.5 text-[11.5px] text-bg"
    >
      <span className="truncate">{name}</span>
      <span aria-hidden="true" className="opacity-70">
        ×
      </span>
    </button>
  );
}
