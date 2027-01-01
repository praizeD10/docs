import test from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import path from "node:path";

const repoRoot = process.cwd();
const fixtureDir = path.join(repoRoot, "scripts", "ckb-fixture");
const ckbMdx = path.join(repoRoot, "contracts", "ckb.mdx");
const modules = ["stealth_lock", "blake160", "names_type"];

const normalize = (s) => s.replace(/\r\n/g, "\n");

test("check-ckb-snippets: Cargo.toml pins real ckb-std and blake2b-ref as required dependencies", async () => {
  const cargoToml = await readFile(path.join(fixtureDir, "Cargo.toml"), "utf8");
  assert.match(cargoToml, /ckb-std\s*=\s*\{[^}]*version\s*=\s*"=0\.15\.3"/);
  assert.doesNotMatch(cargoToml, /optional\s*=\s*true/);
  assert.match(cargoToml, /blake2b-ref\s*=\s*"=0\.3\.1"/);
});

test("check-ckb-snippets: contracts/ckb.mdx Rust fences match fixture modules verbatim", async () => {
  const mdx = normalize(await readFile(ckbMdx, "utf8"));
  const fenceRe = /^```rust([^\n]*)\n([\s\S]*?)^```/gm;
  const fences = [...mdx.matchAll(fenceRe)];

  assert.equal(fences.length, modules.length);
  for (let i = 0; i < modules.length; i++) {
    const attrs = fences[i][1] ?? "";
    const code = fences[i][2];
    assert.doesNotMatch(attrs, /\bno-check\b/);
    const fixtureSource = normalize(
      await readFile(path.join(fixtureDir, "src", `${modules[i]}.rs`), "utf8"),
    );
    assert.equal(code, fixtureSource, `fence ${i} must match ${modules[i]}.rs`);
  }
});

test("check-ckb-snippets: contracts/ckb.mdx deployment example matches pinned manifest", async () => {
  const manifestPath = path.join(repoRoot, "scripts", "fixtures", "deployment-manifest", "manifest.json");
  const manifest = JSON.parse(await readFile(manifestPath, "utf8"));
  const ckb = manifest.deployments.find((d) => d.chain === "ckb");
  assert.ok(ckb, "manifest must contain a ckb deployment entry");

  const stealth = ckb.contracts.find((c) => c.name === "wraith-stealth-lock");
  const names = ckb.contracts.find((c) => c.name === "wraith-names-type");
  assert.ok(stealth, "manifest must contain wraith-stealth-lock");
  assert.ok(names, "manifest must contain wraith-names-type");

  const mdx = normalize(await readFile(ckbMdx, "utf8"));
  const match = mdx.match(/export const DEPLOYMENTS = \{[\s\S]*?\n\};/);
  assert.ok(match, "contracts/ckb.mdx must contain DEPLOYMENTS example");
  const block = match[0];

  assert.equal(
    block.match(/stealthLockCodeHash:\s*"([^"]+)"/)?.[1],
    stealth.id,
    "stealthLockCodeHash must match manifest",
  );
  assert.equal(
    block.match(/namesTypeCodeHash:\s*"([^"]+)"/)?.[1],
    names.id,
    "namesTypeCodeHash must match manifest",
  );
  assert.equal(
    block.match(/stealthLock:\s*\{\s*txHash:\s*"([^"]+)"/)?.[1],
    stealth.ckb.cellDep.txHash,
    "cellDeps.stealthLock.txHash must match manifest",
  );
  assert.equal(
    Number(block.match(/stealthLock:\s*\{\s*txHash:\s*"[^"]+",\s*index:\s*(\d+)/)?.[1]),
    stealth.ckb.cellDep.index,
    "cellDeps.stealthLock.index must match manifest",
  );
  assert.equal(
    block.match(/namesType:\s*\{\s*txHash:\s*"([^"]+)"/)?.[1],
    names.ckb.cellDep.txHash,
    "cellDeps.namesType.txHash must match manifest",
  );
  assert.equal(
    Number(block.match(/namesType:\s*\{\s*txHash:\s*"[^"]+",\s*index:\s*(\d+)/)?.[1]),
    names.ckb.cellDep.index,
    "cellDeps.namesType.index must match manifest",
  );
});
