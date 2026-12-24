import Laid from "./layout.worker.ts?worker&inline";
import type { Asked, Step } from "./settling.ts";

export type Laying = (step: Step) => void;

// The frame starts only a classic worker from a blob, so the worker travels inside the view.
export const startWorker = (): Worker => new Laid();

let waiting: Worker | null = null;

// The browser starts a worker only while the page is free, and building the canvas keeps it busy, so one is up before.
export function readyWorker(): void {
  if (waiting) return;
  const worker = startWorker();
  worker.onerror = () => {
    if (waiting === worker) waiting = null;
  };
  waiting = worker;
}

const takenWorker = (): Worker => {
  const worker = waiting ?? startWorker();
  waiting = null;
  return worker;
};

export function layOut(asked: Asked, onStep: Laying, worker: Worker = takenWorker()): () => void {
  let newest: Step | null = null;
  let frame = 0;
  const dropped = () => {
    cancelAnimationFrame(frame);
    frame = 0;
    newest = null;
  };
  // Many steps may wait behind a busy page, and only the newest is worth placing: one a frame, and the last at once.
  const shown = () => {
    const step = newest;
    dropped();
    if (step) onStep(step);
  };
  worker.onmessage = (heard: MessageEvent<Step>) => {
    newest = heard.data;
    if (heard.data.done) {
      worker.terminate();
      shown();
    } else if (frame === 0) frame = requestAnimationFrame(shown);
  };
  worker.onerror = () => {
    dropped();
    worker.terminate();
    onStep({ x: new Float32Array(), y: new Float32Array(), done: true, iterations: 0, ms: 0 });
  };
  worker.postMessage(asked, [
    asked.x.buffer,
    asked.y.buffer,
    asked.edges.buffer,
    ...(asked.weights ? [asked.weights.buffer] : []),
  ]);
  return () => {
    dropped();
    worker.onmessage = null;
    worker.onerror = null;
    worker.terminate();
  };
}
