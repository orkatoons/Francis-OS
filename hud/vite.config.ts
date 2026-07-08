import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// Dev server settings friendly to Tauri: fixed port, no auto-open.
export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: { port: 5173, strictPort: true },
  build: { target: "es2021" },
});
