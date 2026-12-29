import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

const h = process.env.TAURI_DEV_HOST;
const dbg = Boolean(process.env.TAURI_ENV_DEBUG);

export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  envPrefix: ["VITE_", "TAURI_ENV_"],
  server: {
    port: 5173,
    strictPort: true,
    host: h ?? false,
    hmr: h ? { protocol: "ws", host: h, port: 1421 } : undefined,
    watch: { ignored: ["**/src-tauri/**", "**/crates/**", "**/target/**", "**/personal/**"] },
  },
  build: { target: "chrome105", minify: !dbg, sourcemap: dbg },
  test: { include: ["src/**/*.test.{ts,tsx}", "tests/web/**/*.test.{ts,tsx}"] },
});
