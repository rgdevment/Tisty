import Glyph from "./Glyph";

export default function Action({
  glyph,
  label,
  onClick,
}: {
  glyph: string;
  label: string;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className="flex items-center gap-1.5 rounded-md border border-line px-2.5 py-1 text-[12.5px] text-ink hover:bg-hover"
    >
      <Glyph name={glyph} className="h-[13px] w-[13px]" />
      {label}
    </button>
  );
}
