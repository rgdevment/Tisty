import Glyph from "./Glyph";

export default function NewButton({
  label,
  title,
  onClick,
  joined = false,
}: {
  label: string;
  title?: string;
  onClick: () => void;
  joined?: boolean;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      title={title}
      className={`flex h-6 shrink-0 items-center gap-1 bg-accent-soft pr-1.5 pl-1.5 text-[11.5px] font-semibold text-accent hover:bg-active ${
        joined ? "rounded-l-md" : "rounded-md"
      }`}
    >
      <Glyph name="plus" className="h-[11px] w-[11px]" />
      {label}
    </button>
  );
}
