import path from "node:path"
import tailwindcss from "@tailwindcss/vite"
import react from "@vitejs/plugin-react"
import { defineConfig } from "vite"

// Tauri serves the built files; the dev server is only for `npm run tauri dev`.
export default defineConfig({
  plugins: [react(), tailwindcss()],
  resolve: { alias: { "@": path.resolve(__dirname, "./src") } },
  clearScreen: false,
  server: { port: 1420, strictPort: true },
  // A desktop window reads its files from disk: one bundle is fine.
  build: { target: "es2022", outDir: "dist", chunkSizeWarningLimit: 2000 },
})
