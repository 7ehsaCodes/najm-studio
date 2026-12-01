import { useEffect, useRef, useState } from "react";
import { studioError, type StudioError, type Surface } from "./engine";

export function workQueue(limit: number) {
  let running = 0;
  const waiting: (() => void)[] = [];

  return function schedule<T>(work: () => Promise<T>, signal: AbortSignal): Promise<T> {
    return new Promise((resolve, reject) => {
      function cancel() {
        const index = waiting.indexOf(start);
        if (index !== -1) waiting.splice(index, 1);
        reject(signal.reason);
      }
      function start() {
        signal.removeEventListener("abort", cancel);
        running++;
        Promise.resolve().then(work).then(resolve, reject).finally(() => {
          running--;
          waiting.shift()?.();
        });
      }
      if (signal.aborted) cancel();
      else if (running < limit) start();
      else {
        waiting.push(start);
        signal.addEventListener("abort", cancel, { once: true });
      }
    });
  };
}

export function recentValues<T>(limit: number) {
  const entries = new Map<string, T>();
  return {
    get(key: string) {
      const value = entries.get(key);
      if (value !== undefined) {
        entries.delete(key);
        entries.set(key, value);
      }
      return value;
    },
    put(key: string, value: T) {
      entries.delete(key);
      entries.set(key, value);
      if (entries.size > limit) entries.delete(entries.keys().next().value!);
    },
  };
}

const schedulePreview = workQueue(1);

export function usePreview<T>(load: (() => Promise<T>) | undefined, surface?: Surface) {
  const [result, setResult] = useState<{ load: () => Promise<T>; value?: T; error?: StudioError }>();
  const previousSurface = useRef<Surface | undefined>(undefined);
  useEffect(() => {
    if (!load) return;
    const surfaceChanged = surface !== previousSurface.current;
    previousSurface.current = surface;
    const request = new AbortController();
    const timer = window.setTimeout(() => {
      schedulePreview(load, request.signal).then(
        (value) => { if (!request.signal.aborted) setResult({ load, value }); },
        (error: unknown) => {
          if (!request.signal.aborted) setResult({ load, error: studioError(error) });
        },
      );
    }, surfaceChanged ? 0 : 100);
    return () => {
      window.clearTimeout(timer);
      request.abort();
    };
  }, [load, surface]);
  return {
    value: result?.value,
    error: result?.load === load ? result?.error : undefined,
    pending: Boolean(load && result?.load !== load),
  };
}

export function svgUrl(svg: string) {
  return `data:image/svg+xml,${encodeURIComponent(svg)}`;
}

export async function decodedSvgUrl(svg: string) {
  const image = new Image();
  const url = svgUrl(svg);
  image.src = url;
  await image.decode();
  return url;
}
