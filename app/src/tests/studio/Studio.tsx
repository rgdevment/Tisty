import { writeText } from "@tauri-apps/plugin-clipboard-manager";
import { useState } from "react";
import { DiagramStudio } from "../../../../core-plugins/diagrams/src/ui/studio/studio";
import { drawing } from "../../../../packages/tisty-sheet/src/diagrams";

const LOOKS = { button: "" };

/** The studio Diagrams opens in its window, with nothing around it, for what is done on its board. */
export default function Studio({ source }: { readonly source: string }) {
  const [text, setText] = useState(source);
  return (
    <DiagramStudio
      text={text}
      onText={setText}
      dark={false}
      locale="en"
      draw={drawing}
      copy={writeText}
      looks={LOOKS}
    />
  );
}
