import type { Channel, EventMap } from './types';

type Handler = (payload: never) => void;

export function createEmitter() {
  const map = new Map<string, Set<Handler>>();

  function on<C extends Channel>(channel: C, cb: (payload: EventMap[C]) => void) {
    let set = map.get(channel);
    if (!set) map.set(channel, (set = new Set()));
    set.add(cb as Handler);
    return () => set!.delete(cb as Handler);
  }

  function emit<C extends Channel>(channel: C, payload: EventMap[C]) {
    const set = map.get(channel);
    if (!set) return;
    for (const cb of set) {
      try {
        (cb as (p: EventMap[C]) => void)(payload);
      } catch (err) {
        console.error(`[bridge] ${channel} listener failed`, err);
      }
    }
  }

  return { on, emit };
}
