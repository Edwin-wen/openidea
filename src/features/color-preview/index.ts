/**
 * Color swatches in the editor gutter: literals and resolved `var()` usages (Settings › Editor › General › Gutter Icons),
 * also painted behind their text with Settings › Editor › General › Appearance › Show CSS color preview as background.
 */
import { registerEditorContribution } from "@/editor/api";
import { lspColorPreview } from "./lspColors";
import { colorPreviewGutter } from "./gutter";
import { colorPreviewBackgrounds } from "./background";
import { closeColorPickerFor, disposeColorPicker } from "./ColorPicker";
import { ViewPlugin } from "@codemirror/view";

export function activate(): () => void {
  const unregister = registerEditorContribution({
    id: "colorPreview.gutter",
    order: 59,
    extensions: (ctx) => [
      colorPreviewGutter(ctx),
      colorPreviewBackgrounds(ctx),
      lspColorPreview(ctx),
      ViewPlugin.define((view) => ({ destroy: () => closeColorPickerFor(view) })),
    ],
  });
  return () => {
    unregister();
    disposeColorPicker();
  };
}
