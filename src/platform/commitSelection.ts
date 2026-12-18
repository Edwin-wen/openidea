/** What a window's Commit view would commit: per repository, the options `vcs_commit` gets. */
import type { CommitOptions } from "@/bindings";

export type CommitSelectionRepo = {
  root: string;
  options: CommitOptions;
};

export type CommitSelection = {
  /** Changes whenever the message, the included changes or Amend do. */
  revision: number;
  message: string;
  amend: boolean;
  repositories: CommitSelectionRepo[];
};
