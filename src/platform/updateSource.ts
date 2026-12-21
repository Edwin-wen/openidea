import type { UpdateSource } from "@/platform/ipc";

/**
 * System Settings > Updates > Update source. The slim fork publishes updates only on its own
 * GitHub Releases; legacy `auto` and `cnb` preferences from older installs resolve there too.
 */
export function updateSource(): UpdateSource {
  return "github";
}
