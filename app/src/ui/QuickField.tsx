import { type ReactNode, useState } from "react";
import { saidPlainly } from "../refusal";
import Field from "./Field";

interface Props {
  icon: ReactNode;
  hint: string;
  most?: number;
  // Words that were not kept, back in the field to be sent again.
  start?: string;
  onTyped?: (text: string) => void;
  onKeep: (text: string) => Promise<unknown>;
  onError: (message: string) => void;
}

export default function QuickField({
  icon,
  hint,
  most,
  start = "",
  onTyped,
  onKeep,
  onError,
}: Props) {
  const [text, setText] = useState(start);
  return (
    <Field
      icon={icon}
      value={text}
      hint={hint}
      most={most}
      onChange={(now) => {
        setText(now);
        onTyped?.(now);
      }}
      onSubmit={() =>
        onKeep(text)
          .then(() => setText(""))
          .catch((problem) => onError(saidPlainly(problem)))
      }
    />
  );
}
