import Laid from "./layout.worker.ts?worker&inline";
import type { Asked, Step } from "./settling";

export type Laying = (step: Step) => void;

// The frame starts only a classic worker from a blob, so the worker travels inside the view.
export const startWorker = (): Worker => new Laid();

export function layOut(asked: Asked, onStep: Laying, worker: Worker = startWorker()): () => void {
  worker.onmessage = (heard: MessageEvent<Step>) => {
    onStep(heard.data);
    if (heard.data.done) worker.terminate();
  };
  worker.onerror = () => {
    worker.terminate();
    onStep({ x: new Float32Array(), y: new Float32Array(), done: true, iterations: 0, ms: 0 });
  };
  worker.postMessage(asked, [
    asked.x.buffer,
    asked.y.buffer,
    asked.edges.buffer,
    ...(asked.weights ? [asked.weights.buffer] : []),
  ]);
  return () => worker.terminate();
}
