import { useEffect, useRef, useState } from "react";
import { readFrame } from "../api";

const SIDE = 480;
const PAUSE_MS = 250;
const CHUNK = 8192;

function greyOf(d: Uint8ClampedArray) {
  let s = "";
  const g = new Uint8Array(d.length / 4);
  for (let k = 0; k < g.length; k++) {
    g[k] = ((d[k * 4] ?? 0) * 3 + (d[k * 4 + 1] ?? 0) * 6 + (d[k * 4 + 2] ?? 0)) / 10;
  }
  for (let k = 0; k < g.length; k += CHUNK) s += String.fromCharCode(...g.subarray(k, k + CHUNK));
  return btoa(s);
}

export function useScanner(onCode: (s: string) => void) {
  const video = useRef<HTMLVideoElement>(null);
  const [isBlocked, setBlocked] = useState(false);
  const found = useRef(onCode);

  useEffect(function keep() {
    found.current = onCode;
  });

  useEffect(function scan() {
    let stream: MediaStream | null = null;
    let timer: ReturnType<typeof setTimeout> | undefined;
    let isOver = false;
    const c = document.createElement("canvas");
    c.width = SIDE;
    c.height = SIDE;
    const x = c.getContext("2d", { willReadFrequently: true });

    async function look() {
      const v = video.current;
      if (v && x && v.videoWidth) {
        const n = Math.min(v.videoWidth, v.videoHeight);
        x.drawImage(v, (v.videoWidth - n) / 2, (v.videoHeight - n) / 2, n, n, 0, 0, SIDE, SIDE);
        const s = await readFrame(SIDE, SIDE, greyOf(x.getImageData(0, 0, SIDE, SIDE).data));
        if (isOver) return;
        if (s) {
          found.current(s);
          return;
        }
      }
      timer = setTimeout(look, PAUSE_MS);
    }

    async function start() {
      try {
        const s = await navigator.mediaDevices.getUserMedia({
          video: { facingMode: "environment", width: { ideal: 1280 }, height: { ideal: 720 } },
        });
        if (isOver) {
          stopTracks(s);
          return;
        }
        stream = s;
        if (video.current) {
          video.current.srcObject = s;
          await video.current.play();
        }
        await look();
      } catch {
        if (!isOver) setBlocked(true);
      }
    }

    void start();
    return function stop() {
      isOver = true;
      clearTimeout(timer);
      if (stream) stopTracks(stream);
    };
  }, []);

  return { video, isBlocked };
}

function stopTracks(s: MediaStream) {
  for (const t of s.getTracks()) t.stop();
}
