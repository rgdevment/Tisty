import { fill } from "../locales";

export default function OpenedBy({ name }: Readonly<{ name: string }>) {
  return <p className="mb-3 text-[12.5px] text-soft">{fill("pluginFormBy", name)}</p>;
}
