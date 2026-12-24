import { t } from "../locales";
import Joining from "./Joining";

// The same as Tisty shows over this view while it opens, so nothing changes when it lets go.
export default function Reading() {
  return (
    <p
      role="status"
      className="grid h-full place-content-center justify-items-center gap-4 text-[12.5px] text-faint"
    >
      <Joining />
      {t("brainstyReading")}
    </p>
  );
}
