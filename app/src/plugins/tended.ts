import { answered, failed, faultOf, worked } from "./health";

// A call answered in time shows the plugin works; silence or garbage counts against it.
export const tended = (plugin: string, asked: Promise<unknown>): Promise<unknown> =>
  asked.then(
    (value) => {
      worked(plugin);
      return value;
    },
    (error: unknown) => {
      const fault = faultOf(error);
      if (fault) void failed(plugin, fault);
      else if (answered(error)) worked(plugin);
      throw error;
    },
  );
