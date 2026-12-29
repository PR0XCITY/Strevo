import { getCurrentWindow } from "@tauri-apps/api/window";

export const isDesktop = !/Android|iPhone|iPad/.test(navigator.userAgent);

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
