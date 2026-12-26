import { defineConfig, type Plugin } from "vite";
import react from "@vitejs/plugin-react";

function excludeLocalSnapshotPlugin(): Plugin {
  return {
    name: "exclude-local-snapshot-for-public-demo",
    enforce: "pre",
    load(moduleId: string): string | null {
      if (moduleId.endsWith("/localSnapshot.json")) {
        return "{}";
      }
      return null;
    },
  };
}

const includePrivateLocalSnapshot =
  process.env["VITE_PRIVATE_LOCAL_SNAPSHOT"] === "true" &&
  process.env["VITE_PUBLIC_DEMO"] !== "true";

export default defineConfig({
  plugins: includePrivateLocalSnapshot
    ? [react()]
    : [excludeLocalSnapshotPlugin(), react()],
  server: {
    strictPort: true,
    port: 1420,
  },
});
