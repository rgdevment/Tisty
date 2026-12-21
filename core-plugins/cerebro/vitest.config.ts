// The app's own suite runs these tests too: here they run with nothing of the app beside them, as anyone building the plugin does.
export default {
  test: { environment: "jsdom", include: ["tests/**/*.test.ts?(x)"] },
};
