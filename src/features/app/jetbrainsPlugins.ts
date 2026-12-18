/**
 * JetBrains plugins (`installed.txt`, `disabled_plugins.txt`) → OpenIDEA: the marketplace
 * plugins that do the same job, offered for install, and IdeaVim as the built-in Vim emulation.
 */

/** JetBrains plugin id → the OpenIDEA marketplace plugin that does the same job. */
export const JETBRAINS_PLUGINS: Readonly<Record<string, string>> = {
  "String Manipulation": "bertyhell.string-manipulation",
  MavenRunHelper: "fsantomero.maven-helper",
  "com.nasller.CodeGlancePro": "ruyimg.codeglance-pro",
  "com.mallowigi": "mrboombastic.atom-material-icons",
  "lermitage.intellij.extra.icons": "song-cc-rock.extra-icons",
  "com.github.catppuccin.jetbrains": "jaw52.catppuccin-theme",
  "com.github.catppuccin.jetbrains_icons": "jaw52.catppuccin-icons",
  GrepConsole: "solhovoy.grep-console",
  "mobi.hsz.idea.gitignore": "aritti.ignore",
  "ru.adelf.idea.dotenv": "aritti.dotenv",
  "com.intellij.ideolog": "aritti.ideolog",
  "cn.yiiguxing.plugin.translate": "ruyimg.translation",
  "com.alibaba.p3c.smartfox": "alivop.p3c",
  "commit-template-idea-plugin": "chongchong59699.git-commit-template",
  Statistic: "jiusi.statistic",
  Dart: "xirf.dart",
  "io.flutter": "xirf.flutter",
};

const IDEAVIM = "IdeaVIM";
/** Plugins whose job OpenIDEA does without one (besides IdeaVim). */
const BUILT_IN: Readonly<Record<string, string>> = { "com.intellij.lang.jsgraphql": "GraphQL" };

export interface JetBrainsPluginsImport {
  /** IdeaVim is installed and enabled: turn on the Vim emulation. */
  vim: boolean;
  /** Plugins OpenIDEA covers without installing anything. */
  builtIn: string[];
  /** Plugins with a counterpart that are disabled in the JetBrains IDE (not offered). */
  disabled: string[];
  /** JetBrains plugin ids OpenIDEA knows no counterpart for. */
  unmapped: string[];
  /** [JetBrains id, marketplace id] of the plugins to look up in the marketplace. */
  candidates: [string, string][];
}

const ids = (text: string | undefined) =>
  (text ?? "")
    .split(/\r?\n/)
    .map((l) => l.trim())
    .filter(Boolean);

export function planJetBrainsPlugins(installed: string | undefined, disabledText: string | undefined) {
  const disabledIds = new Set(ids(disabledText));
  const out: JetBrainsPluginsImport = { vim: false, builtIn: [], disabled: [], unmapped: [], candidates: [] };
  for (const id of new Set(ids(installed))) {
    const off = disabledIds.has(id);
    const target = JETBRAINS_PLUGINS[id];
    if (id === IDEAVIM) {
      if (off) out.disabled.push(id);
      else out.vim = true;
    } else if (BUILT_IN[id]) out.builtIn.push(BUILT_IN[id]);
    else if (!target) out.unmapped.push(id);
    else if (off) out.disabled.push(id);
    else out.candidates.push([id, target]);
  }
  return out;
}
