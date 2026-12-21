// @vitest-environment node
import { describe, expect, it } from "vitest";
import { cargoVersion, parseVersion, setCargoVersion, setJsonVersion } from "./release-prepare.ts";

describe("versions", () => {
  it("accepts x.y.z with or without a leading v", () => {
    expect(parseVersion("0.1.62")).toBe("0.1.62");
    expect(parseVersion("v0.1.62")).toBe("0.1.62");
    expect(() => parseVersion("0.1")).toThrow();
    expect(() => parseVersion(undefined)).toThrow();
  });

  it("changes only the workspace version in Cargo.toml", () => {
    const toml = [
      "[workspace]",
      'members = ["crates/*"]',
      "",
      "[workspace.package]",
      'authors = ["a"]',
      'version = "0.1.61"',
      'edition = "2024"',
      "",
      "[workspace.dependencies]",
      'foo = { version = "0.1.61" }',
      "",
    ].join("\n");
    expect(cargoVersion(toml)).toBe("0.1.61");
    const next = setCargoVersion(toml, "0.1.62");
    expect(cargoVersion(next)).toBe("0.1.62");
    expect(next).toContain('foo = { version = "0.1.61" }');
    expect(next.split("\n")).toHaveLength(toml.split("\n").length);
  });

  it("keeps a JSON file's formatting", () => {
    const json = '{\n  "name": "openidea",\n  "version": "0.1.61",\n  "private": true\n}\n';
    expect(setJsonVersion(json, "0.1.62")).toBe(json.replace("0.1.61", "0.1.62"));
  });
});
