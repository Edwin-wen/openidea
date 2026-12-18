/** Remote run targets configured by the user. */
import { useWorkflowSettings, workflowSettings } from "./workflowSettings";

export function runTargets() {
  return workflowSettings().runTargets;
}

export function useRunTargets() {
  return useWorkflowSettings((s) => s.runTargets);
}
