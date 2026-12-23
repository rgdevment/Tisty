import { ICONS, type Icon } from "../icons";

export default function Glyph({ name, className }: Readonly<{ name: Icon; className: string }>) {
  return (
    <svg
      viewBox="0 0 24 24"
      aria-hidden="true"
      className={`glyph shrink-0 ${className}`}
      // biome-ignore lint/security/noDangerouslySetInnerHtml: the markup is ours, from a fixed table
      dangerouslySetInnerHTML={{ __html: ICONS[name] }}
    />
  );
}
