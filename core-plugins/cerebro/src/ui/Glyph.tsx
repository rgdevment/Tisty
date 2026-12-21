import { markup } from "../files";

interface Props {
  name: string;
  className?: string;
}

const ROOM = 24;

export default function Glyph({ name, className = "h-4 w-4" }: Props) {
  const drawn = markup(name);
  if (!drawn) return null;
  return (
    <svg
      viewBox={`0 0 ${ROOM} ${ROOM}`}
      aria-hidden="true"
      className={`glyph shrink-0 ${className}`}
      // biome-ignore lint/security/noDangerouslySetInnerHtml: the markup is ours, from a fixed table
      dangerouslySetInnerHTML={{ __html: drawn }}
    />
  );
}
