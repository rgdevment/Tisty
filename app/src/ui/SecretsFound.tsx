import { fill, t } from "../locales";

const SHOWN = 3;

interface Secret {
  readonly named: string;
  readonly under: string | null;
}

// What looks like a key or a password in what is about to leave, told before it goes.
export default function SecretsFound({ secrets }: { readonly secrets: readonly Secret[] }) {
  if (secrets.length === 0) return null;
  return (
    <div role="alert" className="flex flex-col gap-1 rounded-[10px] bg-hue-amber/10 px-3.5 py-2.5">
      <span className="text-[13px] font-semibold text-hue-amber">{t("shareSecrets")}</span>
      <ul className="text-[12.5px]">
        {secrets.slice(0, SHOWN).map((one) => (
          <li key={`${one.under}:${one.named}`}>
            {one.under ? fill("shareSecretUnder", one.under) : t("shareSecretTop")}
            {one.named && <code className="ml-1.5 font-mono text-[11.5px]">{one.named}</code>}
          </li>
        ))}
        {secrets.length > SHOWN && (
          <li>{fill("shareSecretsMore", String(secrets.length - SHOWN))}</li>
        )}
      </ul>
      <span className="text-[11.5px] leading-relaxed text-soft">{t("shareSecretsWhy")}</span>
    </div>
  );
}
