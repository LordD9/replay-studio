import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

const server = "http://127.0.0.1:17420";

// The UI shows dates in the viewer's time zone. Tests expect the one CI runs in, whatever the machine's.
process.env.TZ = "UTC";

export default defineConfig({
  plugins: [react()],
  server: { proxy: { "/api": server, "/mcp": server, "/healthz": server } },
  test: {
    include: ["src/**/*.test.{ts,tsx}"],
    environment: "jsdom",
    setupFiles: ["./src/test/setup.ts"],
  },
});
