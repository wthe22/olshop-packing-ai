// The Tauri bridge replaced by a fake, so a screen's state and commands run with no window: a test
// fakes the commands it needs and reads back the calls the module made. A screen's test runs in
// jsdom, whose own `window` takes the fake; a module's test runs in Node, where it is the whole window.

// Replace the bridge: `commands` maps a command name to a function of its arguments. Every call is
// recorded, in order, so a test can assert what the module asked the back end for.
export function useBackend(commands) {
  const calls = [];
  const callbacks = new Map();
  emitters.clear();
  let nextId = 1;
  globalThis.window ??= {};
  Object.assign(globalThis.window, {
    // The event plugin's own bookkeeping, which `listen`'s returned unlistener touches.
    __TAURI_EVENT_PLUGIN_INTERNALS__: { unregisterListener() {} },
    __TAURI_INTERNALS__: {
      async invoke(command, args) {
        calls.push({ command, args });
        const answer = commands[command] ?? eventPlugin[command];
        if (!answer) throw new Error(`the test faked no ${command} command`);
        if (command === "plugin:event|listen") {
          const handler = callbacks.get(args.handler);
          if (handler) emitters.set(args.event, [...(emitters.get(args.event) ?? []), handler]);
        }
        return answer(args);
      },
      transformCallback(callback) {
        const id = nextId++;
        callbacks.set(id, callback);
        return id;
      },
      unregisterCallback(id) {
        callbacks.delete(id);
      },
    },
  });
  return calls;
}

// The event plugin's commands, answered for every test that does not fake them itself.
const eventPlugin = {
  "plugin:event|listen": () => 1,
  "plugin:event|unlisten": () => undefined,
};

// The listeners the faked `listen` registered, by event name.
const emitters = new Map();

// Deliver an event the back end would send, so a screen's own handler for it runs.
export function emitEvent(event, payload) {
  for (const callback of emitters.get(event) ?? []) callback({ event, id: 0, payload });
}
