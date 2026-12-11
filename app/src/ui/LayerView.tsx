import type { List, Task } from "../core";
import type { Layers } from "../layered";
import LayerHistory, { TaskLog } from "./LayerHistory";
import type { Layer } from "./LayerPages";
import LayerPr from "./LayerPr";
import LayerStep from "./LayerStep";

interface Props {
  task: Task;
  layers?: Layers;
  at: Layer;
  lists: List[];
  onGo: (layer: Layer) => void;
  onStepsSaid?: (keep: boolean, steps: string[]) => unknown;
  onUnmark?: (note: string) => void;
  onDoc?: (id: string) => void;
  onTask?: (id: string) => void;
  onError?: (problem: unknown) => void;
}

export default function LayerView({
  task,
  layers,
  at,
  lists,
  onGo,
  onStepsSaid,
  onUnmark,
  onDoc,
  onTask,
  onError,
}: Props) {
  switch (at.at) {
    case "step":
      return (
        <LayerStep
          task={task}
          layers={layers}
          step={at.step}
          onGo={onGo}
          onStepsSaid={task.status === "open" ? onStepsSaid : undefined}
          onUnmark={onUnmark}
          onDoc={onDoc}
          onTask={onTask}
          onError={onError}
        />
      );
    case "pr":
      return <LayerPr task={task} record={at.record} onGo={onGo} onError={onError} />;
    case "log":
      return (
        <TaskLog
          task={task}
          onGo={onGo}
          onError={onError}
          onDoc={onDoc}
          onTask={onTask}
          onUnmark={onUnmark}
        />
      );
    case "history":
      return (
        <LayerHistory task={task} lists={lists} step={at.step} onGo={onGo} onError={onError} />
      );
    default:
      return null;
  }
}
