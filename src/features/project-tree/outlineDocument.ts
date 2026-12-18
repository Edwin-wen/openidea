import { editorsFor } from "@/editor/api";
import { IpcError, call, commands, isTauri } from "@/platform/ipc";
import { isVirtualUri } from "@/platform/virtualDocs";
import type { IdeError } from "@/bindings";

type Result<T> = { status: "ok"; data: T } | { status: "error"; error: IdeError };

export async function lspRequest<T>(run: () => Promise<Result<T>>): Promise<T> {
  if (!isTauri()) throw new IpcError({ kind: "unavailable", message: "No language server available" });
  try {
    return await call(run());
  } catch (e) {
    if (e instanceof IpcError) throw e;
    throw new IpcError({ kind: "internal", message: e instanceof Error ? e.message : String(e) });
  }
}

/** Runs `fn` with a backend document id for `path`, closing it afterwards unless an editor already holds it. */
export async function withDocument<T>(path: string, fn: (doc: number) => Promise<T>): Promise<T> {
  const open = editorsFor(path)[0];
  if (open) return fn(open.ctx.doc);
  const info = await lspRequest(() => (isVirtualUri(path) ? commands.docOpenVirtual(path) : commands.docOpen(path)));
  try {
    return await fn(info.id);
  } finally {
    void commands.docClose(info.id);
  }
}
