import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow, UserAttentionType } from "@tauri-apps/api/window";

export const isDesktop = !/Android|iPhone|iPad/.test(navigator.userAgent);

export const thisDevice = isDesktop ? "this computer" : "this phone";

export function readWindowLabel() {
  return getCurrentWindow().label;
}

export function followAsks(f: () => void) {
  return follow("asked", f);
}

export function follow(name: "asked" | "linked" | "synced", f: () => void) {
  const l = listen(name, f);
  return function stop() {
    void l.then(function drop(end) {
      end();
    });
  };
}

export function closeWindow() {
  return getCurrentWindow().close();
}

export function minimizeWindow() {
  return getCurrentWindow().minimize();
}

export function toggleMaximized() {
  return getCurrentWindow().toggleMaximize();
}

export function readMaximized() {
  return getCurrentWindow().isMaximized();
}

export function dragWindow() {
  return getCurrentWindow().startDragging();
}

export function askForAttention() {
  if (!isDesktop || document.hasFocus()) return;
  void getCurrentWindow().requestUserAttention(UserAttentionType.Informational);
}
