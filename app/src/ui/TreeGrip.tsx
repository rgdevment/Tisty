import Glyph from "./Glyph";

/// The mark is the button: the icon gives way to the chevron under the pointer, so nothing appears
/// out of thin air and every row keeps one column before the name.
export default function TreeGrip({
  at,
  open,
  label,
  controls,
  onPress,
  children,
}: {
  at: number;
  open: boolean;
  label: string;
  controls: string;
  onPress: () => void;
  children: React.ReactNode;
}) {
  return (
    <button
      type="button"
      tabIndex={-1}
      onClick={onPress}
      aria-label={label}
      aria-expanded={open}
      aria-controls={controls}
      style={{ marginLeft: `${at}px` }}
      className="grid h-5 w-[18px] shrink-0 place-items-center rounded-md text-faint hover:text-ink"
    >
      <span className="col-start-1 row-start-1 flex items-center transition-opacity group-hover/row:opacity-0 group-has-[:focus-visible]/row:opacity-0 motion-reduce:transition-none">
        {children}
      </span>
      <Glyph
        name="chevron"
        className={`col-start-1 row-start-1 h-[13px] w-[13px] opacity-0 transition-[opacity,transform] group-hover/row:opacity-100 group-has-[:focus-visible]/row:opacity-100 motion-reduce:transition-none ${
          open ? "" : "-rotate-90"
        }`}
      />
    </button>
  );
}
