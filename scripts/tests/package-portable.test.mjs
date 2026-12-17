import assert from "node:assert/strict";
import { test } from "node:test";
import { archiveNames, readVersions } from "../package-portable.mjs";

test("portable archive names follow the portable-releases convention", () => {
  assert.deepEqual(archiveNames("0.8.0"), {
    top: "argus-v0.8.0-windows-x64",
    zip: "argus-v0.8.0-windows-x64.zip",
    source: "argus-v0.8.0-source.zip",
    sourcePrefix: "argus-v0.8.0-source/",
  });
  assert.equal(archiveNames("1.2.3", "arm64").zip, "argus-v1.2.3-windows-arm64.zip");
});

test("the version source is consistent across package files", () => {
  assert.match(readVersions(), /^\d+\.\d+\.\d+/);
});
