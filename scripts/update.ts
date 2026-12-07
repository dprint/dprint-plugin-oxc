/**
 * Checks for an Oxc `crates_v*` tag, moves the oxc git dependencies to it (and
 * the Rust toolchain and the crates.io dependencies shared with oxc to oxc's own),
 * and runs the checks. Exits 1 when they fail.
 *
 * The daily maintenance automation runs this locally, then does any fixing,
 * review, PR and release itself. Nothing is committed or pushed here.
 */
import { $, CargoToml, semver } from "automation";
import { Octokit } from "octokit";

// the dependencies that are not in the oxc repo, but that oxfmt formats with. These
// are not covered by the tag, so use the same versions as oxc's workspace Cargo.toml.
const CRATES_IO_DEPENDENCIES = ["sort-package-json"];

const rootDirPath = $.path(import.meta.dirname!).parentOrThrow();
const cargoToml = new CargoToml(rootDirPath.join("Cargo.toml"));
const cargoTomlVersion = getCargoTomlTag(cargoToml.text());

$.logStep("Getting latest version...");
const latestTag = await getLatestTag();
if (cargoTomlVersion.tag === latestTag.tag) {
  $.log("No new update found. Exiting.");
  Deno.exit(0);
}

$.log("Found new version.");

$.logStep("Updating rust-toolchain.toml...");
await updateRustToolchain(latestTag.tag);

$.logStep("Updating Cargo.toml...");
const isPatchBump = cargoTomlVersion.version.major === latestTag.version.major
  && cargoTomlVersion.version.minor === latestTag.version.minor;
cargoToml.replaceAll(cargoTomlVersion.tag, latestTag.tag);

$.logStep("Updating crates.io dependencies shared with oxc...");
await updateCratesIoDependencies(latestTag.tag);

$.logStep("Running checks (test + clippy + wasm build)...");
const checks = await runChecks();
const bumpKind = isPatchBump ? "patch" : "minor";
if (!checks.passed) {
  $.logError("Failed checks output:", checks.output);
}
$.log(
  `Updated Oxc ${cargoTomlVersion.tag} -> ${latestTag.tag} (${bumpKind}). Checks ${
    checks.passed ? "passed" : "failed"
  }.`,
);
Deno.exit(checks.passed ? 0 : 1);

// the checks that must pass before releasing. clippy is included because CI
// denies its warnings, and the wasm release build is included because that is
// what actually ships. `inheritPiped` + `captureCombined` streams the output
// live while also capturing it so the failures can be repeated at the end.
async function runChecks(): Promise<{ passed: boolean; output: string }> {
  const results = [];
  for (const command of checkCommands()) {
    results.push(await capture(command()));
  }
  const failures = results.filter((r) => r.code !== 0);
  return {
    passed: failures.length === 0,
    output: failures.map((r) => r.combined).join("\n\n"),
  };
}

function capture(command: ReturnType<typeof $>) {
  return command
    .stdout("inheritPiped")
    .stderr("inheritPiped")
    .captureCombined()
    .noThrow();
}

// a function (not a top-level const) so it is hoisted -- `runChecks` is called
// from top-level code above before a const declared here would be initialized.
function checkCommands() {
  return [
    () => $`cargo test`,
    () => $`cargo clippy --all-targets --all-features -- -D warnings`,
    () => $`cargo build --target wasm32-unknown-unknown --features wasm --release`,
  ];
}

function getCargoTomlTag(text: string) {
  const match = text.match(/git = \"https:\/\/github.com\/oxc-project\/oxc\", tag = \"([^\"]+)\"/);
  const tag = match?.[1];
  if (tag == null) {
    throw new Error("Could not find tag in Cargo.toml.");
  }
  $.logLight("Found tag in Cargo.toml:", tag);
  return {
    tag,
    version: tagToVersion(tag),
  };
}

async function getLatestTag() {
  const tags = await getGitTags();
  $.logLight("Found tags:\n" + tags.map(v => ` * ${v}`).join("\n"));
  const versionWithTag = tags
    .filter(tag => /^crates_v[0-9]+\.[0-9]+\.[0-9]+$/.test(tag))
    .map(tag => ({ tag, version: tagToVersion(tag) }));
  versionWithTag.sort((a, b) => semver.compare(a.version, b.version));
  const latestTag = versionWithTag.at(-1);
  if (latestTag == null) {
    throw new Error("Could not find tag.");
  }
  $.logLight("Latest tag:", latestTag.tag);
  return latestTag;
}

function tagToVersion(tag: string) {
  return semver.parse(tag.replace(/^crates_v/, ""));
}

async function updateRustToolchain(tag: string) {
  const client = new Octokit({ auth: Deno.env.get("GITHUB_TOKEN") });
  const response = await client.rest.repos.getContent({
    owner: "oxc-project",
    repo: "oxc",
    path: "rust-toolchain.toml",
    ref: tag,
  });
  if (!("content" in response.data)) {
    throw new Error("Could not fetch rust-toolchain.toml from oxc repo.");
  }
  const content = atob(response.data.content);
  const match = content.match(/channel\s*=\s*"([^"]+)"/);
  if (match == null) {
    throw new Error("Could not find channel in oxc's rust-toolchain.toml.");
  }
  const oxcChannel = match[1];
  const toolchainPath = rootDirPath.join("rust-toolchain.toml");
  const localContent = toolchainPath.readTextSync();
  const localMatch = localContent.match(/channel\s*=\s*"([^"]+)"/);
  if (localMatch == null) {
    throw new Error("Could not find channel in local rust-toolchain.toml.");
  }
  if (localMatch[1] !== oxcChannel) {
    $.log(`Updating Rust toolchain: ${localMatch[1]} -> ${oxcChannel}`);
    toolchainPath.writeTextSync(localContent.replace(localMatch[0], `channel = "${oxcChannel}"`));
  } else {
    $.log(`Rust toolchain already at ${oxcChannel}.`);
  }
}

async function updateCratesIoDependencies(tag: string) {
  const client = new Octokit({ auth: Deno.env.get("GITHUB_TOKEN") });
  const response = await client.rest.repos.getContent({
    owner: "oxc-project",
    repo: "oxc",
    path: "Cargo.toml",
    ref: tag,
  });
  if (!("content" in response.data)) {
    throw new Error("Could not fetch Cargo.toml from oxc repo.");
  }
  const oxcCargoToml = atob(response.data.content);
  const cargoTomlPath = rootDirPath.join("Cargo.toml");
  let text = cargoTomlPath.readTextSync();
  for (const name of CRATES_IO_DEPENDENCIES) {
    const pattern = new RegExp(`^${name} = "([^"]+)"`, "m");
    const oxcVersion = oxcCargoToml.match(pattern)?.[1];
    const localMatch = text.match(pattern);
    if (oxcVersion == null || localMatch == null) {
      // oxc may have stopped using the crate, which needs a look by hand
      $.logWarn(`Could not find a version of ${name} to compare.`);
      continue;
    }
    if (localMatch[1] !== oxcVersion) {
      $.log(`Updating ${name}: ${localMatch[1]} -> ${oxcVersion}`);
      text = text.replace(localMatch[0], `${name} = "${oxcVersion}"`);
    } else {
      $.log(`${name} already at ${oxcVersion}.`);
    }
  }
  cargoTomlPath.writeTextSync(text);
}

async function getGitTags(): Promise<string[]> {
  const client = new Octokit({ auth: Deno.env.get("GITHUB_TOKEN") });
  const tags = await client.paginate("GET /repos/{owner}/{repo}/tags", {
    owner: "oxc-project",
    repo: "oxc",
    per_page: 100,
  });
  return tags.map(tag => tag.name);
}
