/**
 * Reconciles this plugin with a new Oxc release using OpenAI Codex, in two
 * stages that each run Codex in a session of its own:
 *
 *   1. a Codex agentic session edits the source and runs the checks until they
 *      pass (fixing breakage, wiring up new formatter options, and/or adding
 *      support for languages oxc gained a formatter for), then
 *   2. a SEPARATE reviewer session reviews the result with Codex, so it can
 *      investigate (read the upstream oxc source, grep the repo). It is
 *      instructed to review only and not modify anything. If it finds blocking
 *      issues they are fed back to the stage-1 Codex for another pass, bounded
 *      by `REVIEW_MAX_ROUNDS`. If it still isn't approved, this throws so the
 *      workflow fails and nothing is published.
 *
 * Two situations call this:
 *   - a patch bump that failed the checks (fix the breakage), and
 *   - any minor bump (review for new/renamed/removed options and newly
 *     supported languages even when it still compiles).
 *
 * Both stages use the default model of the Codex CLI, which is installed at
 * its latest version when it is missing, so they move to a new model when
 * Codex does. Set `CODEX_MODEL` or `REVIEW_MODEL` to pin the model of a stage.
 *
 * Codex must NOT commit or push -- `update.ts` captures the working tree
 * changes into the existing Oxc bump commit afterwards.
 */
import { $ } from "automation";

export interface AiFixOptions {
  /** true for a patch bump, false for a minor/major bump. */
  isPatchBump: boolean;
  /** Oxc tag currently in Cargo.toml (before the bump). */
  fromVersion: string;
  /** Oxc tag being upgraded to. */
  toVersion: string;
  /** Whether the checks (test + clippy + wasm build) already passed. */
  checksPassed: boolean;
  /** Combined output of the failing checks (empty when `checksPassed`). */
  checkOutput: string;
}

/** Max number of times the reviewer may send changes back to Codex. */
const REVIEW_MAX_ROUNDS = 2;

export async function aiFixOxcUpdate(options: AiFixOptions): Promise<void> {
  const apiKey = requireApiKey();
  await ensureCodexInstalled();
  await codexLogin(apiKey);

  // stage 1: let Codex reconcile the update.
  await runCodex(buildFixPrompt(options));

  // stage 2: independent second-model review, with a bounded refix loop.
  for (let round = 1;; round++) {
    const review = await reviewChanges(options);
    logReview(review);
    if (review.approved) {
      return;
    }
    if (round > REVIEW_MAX_ROUNDS) {
      const blocking = review.issues.filter((i) => i.severity === "blocking");
      throw new Error(
        `AI reviewer did not approve after ${REVIEW_MAX_ROUNDS} refix round(s). Blocking issues:\n`
          + blocking.map((i) => `  - ${i.description}`).join("\n"),
      );
    }
    $.logStep(`Reviewer requested changes — Codex refix round ${round}...`);
    await runCodex(buildRefixPrompt(review));
  }
}

// stage 1: Codex ---------------------------------------------------------------

async function runCodex(prompt: string): Promise<void> {
  const args = ["exec", "--dangerously-bypass-approvals-and-sandbox", "--skip-git-repo-check"];
  const model = Deno.env.get("CODEX_MODEL");
  if (model) {
    args.push("--model", model);
  }
  args.push(prompt);

  $.logStep("Running Codex...");
  await $`codex ${args}`;
}

function buildFixPrompt(options: AiFixOptions): string {
  const { isPatchBump, fromVersion, toVersion, checksPassed, checkOutput } = options;

  const situation = checksPassed
    ? `Oxc was upgraded from ${fromVersion} to ${toVersion} (a ${
      isPatchBump ? "patch" : "minor"
    } bump). The project already compiles and the checks pass, but a new Oxc version may have ADDED, RENAMED, or REMOVED formatter options that should be surfaced by this plugin, or ADDED a formatter for a NEW LANGUAGE that this plugin should start formatting.`
    : `Oxc was upgraded from ${fromVersion} to ${toVersion} and the checks fail (the project no longer builds, or \`cargo test\` or \`cargo clippy\` fails). This is almost always because the API of one of oxc's formatters (its options struct, related option enums, or entry point functions) changed.`;

  const failureOutput = checkOutput.trim().length > 0
    ? [
      ``,
      `The checks currently fail with the output below. Use it as your starting point instead of re-running the checks just to rediscover the errors:`,
      "```",
      truncateHead(checkOutput.trim()),
      "```",
    ]
    : [];

  return [
    `You are updating the "dprint-plugin-oxc" Rust crate, a dprint plugin that wraps oxc's formatters to format the same languages that oxfmt (oxc's formatter CLI) formats natively in Rust: ${describeLanguages()}.`,
    ``,
    situation,
    ...failureOutput,
    ``,
    `Your goal: make the checks pass AND keep this plugin in sync with oxfmt, meaning (a) its configuration surface matches the options of oxc's formatters and (b) it formats every language that oxfmt formats natively in Rust. Do NOT commit or push; only edit files in the working tree.`,
    ``,
    describeWiring(),
    ``,
    `To see exactly what changed in oxc, inspect the checked-out oxc source that cargo already downloaded (oxc is a git dependency), e.g.:`,
    `  find ~/.cargo/git/checkouts -maxdepth 4 -type d -name 'oxc_formatter'`,
    `The directory containing it is oxc's \`crates\` directory, and oxfmt is at \`apps/oxfmt\` in the same checkout. Read:`,
    `- the options struct and option enums of each formatter crate (\`JsFormatOptions\` in \`oxc_formatter\`, \`JsonFormatOptions\`, \`CssFormatOptions\`, \`GraphqlFormatOptions\`, \`YamlFormatOptions\`, \`MarkdownFormatOptions\`, and the shared types in \`oxc_formatter_core\`) and compare them against the \`build_*_options\` functions in \`src/options.rs\`.`,
    `- \`apps/oxfmt/src/core/options/*.rs\` for how oxfmt maps its config onto each formatter's options, and \`apps/oxfmt/src/core/oxfmtrc.rs\` for oxfmt's config. This plugin maps its config the same way, so a shared option (ex. \`quoteStyle\`) applies to the same languages as it does in oxfmt.`,
    `- \`apps/oxfmt/src/core/support.rs\` for the file extensions and file names oxfmt formats with each formatter, and compare them against \`src/file_kind.rs\`.`,
    `- \`apps/oxfmt/src/core/format.rs\` and \`apps/oxfmt/src/core/embed/*.rs\` for how oxfmt calls each formatter and formats embedded code, and compare them against \`src/format_text.rs\` and \`src/embed.rs\`.`,
    ``,
    `Rules:`,
    `1. If an option was RENAMED or REMOVED in a formatter's options, update the mapping in \`src/options.rs\` (and remove/rename the corresponding plugin config in the other files if it no longer exists upstream).`,
    `2. If an option was ADDED to a formatter's options, expose it as a new plugin config option across ALL of: \`configuration.rs\`, \`resolve_config.rs\`, \`options.rs\`, and \`deployment/schema.json\`, AND add a spec test under \`tests/specs/\` that exercises it. When oxfmt maps an existing shared config option onto the new formatter option, map this plugin's existing option the same way instead of adding a new one. Match the existing naming conventions (Rust snake_case fields, camelCase dprint keys).`,
    `3. Check for NEW LANGUAGES. List the formatter crates (\`ls\` the \`crates\` directory for \`oxc_formatter_*\`, ignoring \`oxc_formatter_core\` and \`oxc_formatter_tests\`) and the \`FileKind\` variants in \`apps/oxfmt/src/core/support.rs\` that are formatted in Rust (ignore the ones that delegate to Prettier, which need a JS runtime this plugin does not have). For each language this plugin does not format yet, add support for it across ALL of:`,
    `     - \`Cargo.toml\`: a dependency on the formatter crate using the SAME git tag as the other oxc crates (or the same crates.io version as oxc's workspace \`Cargo.toml\` when the plugin itself calls a crate that is not in the oxc repo, like \`sort-package-json\`; a crate only used inside an oxc formatter crate, like \`oxc-toml\`, comes with that crate and is not a dependency of the plugin). If oxc's workspace \`Cargo.toml\` has a new entry under \`[patch.crates-io]\`, mirror it using the git tag.`,
    `     - \`src/file_kind.rs\`: a \`FileKind\` variant, its classification in \`FileKind::from_path\` in the same order oxfmt checks it, and its extensions/file names in \`file_extensions()\`/\`file_names()\`, each paired with its \`Language\`, and the language of the variant in \`FileKind::language()\`.`,
    `     - the language's \`<language>.enabled\` option, which lets a user turn the language off: a \`Language\` variant, an \`Option<bool>\` \`<language>_enabled\` field on \`Configuration\` and its arm in \`Configuration::is_language_enabled\` in \`configuration.rs\`, the \`"<language>.enabled"\` key in \`resolve_config.rs\`, the property in \`deployment/schema.json\` (default \`true\`), and the language in the tests about disabled languages in \`src/file_kind.rs\` and \`tests/test.rs\`. Name the language after its VS Code language identifier (ex. \`jsonc\`, \`scss\`). A new variant of a language that is already supported only gets its own option when users would want to turn it off on its own, the way \`jsonc\` and \`scss\` do.`,
    `     - \`src/options.rs\`: a \`build_<language>_options\` function mirroring oxfmt's \`to_oxc_formatter_<language>\`.`,
    `     - \`src/format_text.rs\`: a \`format_<language>\` function called from \`format_text\`, mirroring how oxfmt calls the formatter.`,
    `     - \`src/embed.rs\`: a branch in the dispatcher when oxfmt's dispatcher (\`route\` in \`apps/oxfmt/src/core/embed/dispatcher.rs\`) routes the language to a Rust formatter.`,
    `     - \`tests/specs/<Language>.txt\` for the default formatting, \`tests/specs/Config<Language>.txt\` for the config options that apply to it, and the per-language lists in the tests in \`tests/test.rs\` (parse errors, whitespace only files, line endings).`,
    `     - \`deployment/schema.json\`: any new config options, and mention the language in the description of the shared options that now apply to it.`,
    `     - \`scripts/ai_fix.ts\`: add the language to \`describeLanguages()\` so later updates know about it.`,
    `   Also do this when oxfmt switches a language this plugin does not format (or formats differently) from Prettier to a Rust formatter. Likewise keep the extension and file name lists in \`src/file_kind.rs\` in sync with \`support.rs\` for the languages already supported.`,
    `   The \`<language>.enabled\` options are this plugin's own and have no counterpart in oxc or oxfmt, so do NOT remove or rename them because they are missing upstream. Only remove one when its language is removed.`,
    `4. Do NOT edit \`README.md\` except to add a newly supported language to its list of supported languages and to the list of languages under "Disabling languages". Its config documentation is maintained separately, so leave the rest untouched.`,
    `5. Preserve the existing code style. Keep non-test code above test modules. New comments start lowercase unless multiple sentences.`,
    `6. When done, ALL of these must pass (CI denies clippy warnings, and the wasm build is what actually ships) — iterate until they are all clean:`,
    `     cargo test`,
    `     cargo clippy --all-targets --all-features -- -D warnings`,
    `     cargo build --target wasm32-unknown-unknown --features wasm --release`,
    `7. Do not change the plugin's own version in Cargo.toml, do not run git commit, and do not push.`,
    ``,
    `Spec test format: each file in \`tests/specs/\` optionally starts with a \`-- file.ext --\` line that sets the file name (and so the language) of its specs, which defaults to \`file.ts\`. Then comes an optional \`~~ optionKey: value ~~\` config header line (or \`~~ { ...json } ~~\` for nested options), then \`== short description ==\` (\`!! short description !!\` in a spec whose file name ends with \`.md\`), the input code, a line containing \`[expect]\`, and the expected formatted output. Add or update specs for options you add or rename (follow the existing files as examples and the \`Config<Name>.txt\` naming), delete the spec for any removed option, and run \`cargo test\` to confirm they pass.`,
  ].join("\n");
}

function buildRefixPrompt(review: ReviewResult): string {
  return [
    `An independent reviewer examined your changes to dprint-plugin-oxc and found issues that must be fixed. Address every blocking issue below, keeping \`cargo test\` green. Do not commit or push.`,
    ``,
    `Reviewer summary: ${review.summary}`,
    ``,
    `Issues:`,
    ...review.issues.map((i) => `  - [${i.severity}] ${i.description}`),
    ``,
    describeWiring(),
  ].join("\n");
}

// the languages the plugin formats. Keep this in sync with `FileKind` in
// `src/file_kind.rs` (the fixer is told to update it when adding a language).
function describeLanguages(): string {
  return "JavaScript/TypeScript (`oxc_formatter`), JSON/JSONC/JSON5 (`oxc_formatter_json`), CSS/SCSS/Less (`oxc_formatter_css`), GraphQL (`oxc_formatter_graphql`), YAML (`oxc_formatter_yaml`), Markdown (`oxc_formatter_markdown`), TOML (`oxc_formatter_toml`, wrapping `oxc-toml`), and HTML/XHTML/Vue (`oxc_formatter_htmlish`). Markdown uses the same shared options oxfmt maps to it (`proseWrap` and `singleQuote`) and its native embedded-code formatting.";
}

function describeWiring(): string {
  return [
    `How the plugin is wired (keep all of these consistent with each other):`,
    `- \`Cargo.toml\` -> one git dependency per oxc crate, all on the same tag, plus a \`[patch.crates-io]\` entry that mirrors the one in oxc's workspace \`Cargo.toml\`. The crates the plugin calls that are not in the oxc repo (\`sort-package-json\`) are crates.io dependencies that must use the same version as oxc's workspace \`Cargo.toml\`; \`scripts/update.ts\` syncs the ones listed in its \`CRATES_IO_DEPENDENCIES\`, so add any new one there.`,
    `- \`src/file_kind.rs\` -> \`FileKind\` and \`FileKind::from_path\` decide which formatter handles a file based on its extension or name (mirroring \`apps/oxfmt/src/core/support.rs\`), and \`file_extensions()\`/\`file_names()\` are what the plugin tells dprint it formats, which leaves out the languages turned off with their \`<language>.enabled\` option. \`FileKind::language()\` is the \`Language\` whose option decides if a file is formatted, and \`format_text\` does not format a file of a language that is turned off.`,
    `- \`src/format_text.rs\` -> \`format_text\` calls the \`format_<language>\` function of the file's \`FileKind\` (mirroring \`apps/oxfmt/src/core/format.rs\`), including \`format_package_json\`, which sorts with \`sort-package-json\` before formatting. Like oxfmt, \`format_toml\` returns an error when the file has a syntax error; this plugin appends the line and column to parse errors.`,
    `- Tailwind class sorting: \`sort_tailwindcss\` is deliberately NOT set on any formatter's options and no \`tailwind_sorter\` is installed in \`src/embed.rs\`, because oxc only collects the classes and relies on a sorter the host provides, which oxfmt implements in JS. Leave this as-is unless oxc gains a sorter implemented in Rust, in which case wire it in (set \`sort_tailwindcss\` from the plugin's \`experimental_tailwindcss\` config, install the sorter in \`src/embed.rs\`, and add specs that show classes being reordered).`,
    `- \`src/options.rs\` -> the \`build_*_options\` functions map this plugin's \`Configuration\` onto the options of each formatter (mirroring \`apps/oxfmt/src/core/options/*.rs\`): \`build_core_options\` for the \`oxc_formatter_core\` types every formatter shares (\`IndentStyle\`, \`IndentWidth\`, \`LineEnding\`, \`LineWidth\`), \`build_js_options\` for \`JsFormatOptions\` and its option enums (\`ArrowParentheses\`, \`AttributePosition\`, \`Expand\`, \`OperatorPosition\`, \`QuoteProperties\`, \`QuoteStyle\`, \`Semicolons\`, \`TrailingCommas\`, \`SortOrder\`) and nested option structs (\`SortImportsOptions\`, \`JsdocOptions\`, \`CustomGroupDefinition\`, \`GroupEntry\`), and \`build_json_options\`, \`build_css_options\`, \`build_graphql_options\`, \`build_yaml_options\`, \`build_markdown_options\`, and \`build_toml_options\` for the other languages.`,
    `- \`src/embed.rs\` -> the services that format code embedded in a file, like CSS in a JS template literal (mirroring the non-napi build of \`apps/oxfmt/src/core/embed\`).`,
    `- \`src/configuration/configuration.rs\` -> the plugin's own \`Configuration\` struct and enums, including \`Language\` and a \`<language>_enabled\` field per language (the \`<language>.enabled\` options, which are the plugin's own and not options of oxc).`,
    `- \`src/configuration/resolve_config.rs\` -> reads each dprint config key (camelCase) into \`Configuration\`.`,
    `- \`deployment/schema.json\` -> the JSON schema of config options shown to users.`,
    `- \`tests/specs/*.txt\` -> spec tests (run by \`dprint_development::run_specs\` via \`tests/test.rs\`) that exercise each language and config option.`,
  ].join("\n");
}

// keep the tail of long check output -- the errors and the "could not compile"
// summary are at the end, which is the most useful part for the AI.
function truncateHead(text: string, max = 20_000): string {
  return text.length > max ? `... (truncated)\n${text.slice(text.length - max)}` : text;
}

// stage 2: independent reviewer ------------------------------------------------

interface ReviewResult {
  approved: boolean;
  summary: string;
  issues: ReviewIssue[];
}

interface ReviewIssue {
  severity: "blocking" | "nit";
  description: string;
}

// The reviewer runs Codex too so it can actually investigate (read the oxc
// source cargo downloaded, grep the repo, verify option names against the real
// upstream API). Its verdict is captured as JSON via --output-last-message.
//
// NOTE: we deliberately do NOT use `--sandbox read-only` here. That makes Codex
// wrap commands in bubblewrap, which cannot set up its network namespace on the
// GitHub Actions runner ("bwrap: loopback: Failed RTM_NEWADDR: Operation not
// permitted"), so every command the reviewer runs fails before executing. We
// use the same no-sandbox mode as the fixer and enforce read-only via the
// prompt instead. (CI is itself a throwaway VM, and the final check gate in
// update.ts re-verifies whatever ends up in the working tree.)
async function reviewChanges(options: AiFixOptions): Promise<ReviewResult> {
  // the reviewer starts without the context of the fixer, which is what makes
  // it a second opinion. It uses the default model of Codex unless one is set.
  const model = Deno.env.get("REVIEW_MODEL");

  // record intent-to-add so any files Codex created also show in `git diff`.
  await $`git add -N .`.quiet();

  const outputFile = await Deno.makeTempFile({ prefix: "codex-review-", suffix: ".json" });
  try {
    $.logStep(`Reviewing changes with Codex (${model ?? "default model"})...`);
    const args = ["exec", "--skip-git-repo-check", "--dangerously-bypass-approvals-and-sandbox"];
    if (model) {
      args.push("--model", model);
    }
    args.push("--output-last-message", outputFile, buildReviewPrompt(options));
    await $`codex ${args}`;
    return parseReview(await Deno.readTextFile(outputFile));
  } finally {
    await Deno.remove(outputFile).catch(() => {});
  }
}

function buildReviewPrompt(options: AiFixOptions): string {
  return [
    `You are an independent reviewer for dprint-plugin-oxc, a dprint plugin that wraps oxc's formatters to format the same languages that oxfmt (oxc's formatter CLI) formats natively in Rust: ${describeLanguages()}. Oxc was just upgraded from ${options.fromVersion} to ${options.toVersion} and another AI edited this plugin to reconcile it. Review the UNCOMMITTED working-tree changes.`,
    `IMPORTANT: this is REVIEW ONLY. Read any files and run read-only commands (git diff, cat, grep, find, etc.) to investigate, but you MUST NOT edit, create, or delete any files, and MUST NOT run git commit or git push. Leave the working tree exactly as you found it.`,
    ``,
    `Investigate as needed:`,
    `- Run \`git --no-pager diff\` (and \`git status\`) to see exactly what changed, including any new files.`,
    `- Verify against the REAL oxc ${options.toVersion} API by reading the source cargo downloaded (oxc is a git dependency):`,
    `    find ~/.cargo/git/checkouts -maxdepth 4 -type d -name 'oxc_formatter'`,
    `  then read the options struct and option enums of each formatter crate (\`oxc_formatter\`, the other \`oxc_formatter_*\` crates beside it, and \`oxc_formatter_core\`), and oxfmt at \`apps/oxfmt/src/core\` in the same checkout (\`support.rs\` for the files each formatter handles, \`options/*.rs\` for how config maps onto each formatter's options).`,
    `- Read the plugin files to confirm they are consistent with each other and with upstream.`,
    ``,
    describeWiring(),
    ``,
    `Verify specifically:`,
    `- Every field assigned on a formatter's options in the \`build_*_options\` functions in \`src/options.rs\` still exists with that exact name (catch removed/renamed options).`,
    `- Any formatter option newly added upstream is exposed through ALL layers: configuration.rs, resolve_config.rs, options.rs, and deployment/schema.json. A partial addition is a blocking issue.`,
    `- Every language that oxfmt ${options.toVersion} formats natively in Rust (the \`FileKind\` variants in \`apps/oxfmt/src/core/support.rs\` that do not delegate to Prettier, and the \`oxc_formatter_*\` crates) is formatted by this plugin. A language that upstream supports but the plugin is missing is a blocking issue.`,
    `- Any language added in this change is wired through ALL layers: Cargo.toml (same git tag as the other oxc crates), src/file_kind.rs (variant, classification, the extensions/file names reported to dprint, and \`FileKind::language()\`), its \`<language>.enabled\` option (\`Language\` variant, \`Configuration\` field, \`is_language_enabled\`, resolve_config.rs, schema, and the tests about disabled languages), src/options.rs, src/format_text.rs, src/embed.rs (when oxfmt's dispatcher routes it to a Rust formatter), deployment/schema.json, spec tests under tests/specs/, and \`describeLanguages()\` in scripts/ai_fix.ts. A partial addition is a blocking issue.`,
    `- The extensions and file names in \`src/file_kind.rs\` match the ones in oxfmt's \`support.rs\` for each language.`,
    `- Every config option or language added or renamed in this change has a spec test under \`tests/specs/\` exercising it (and any removed option's spec is deleted). A missing spec test is a blocking issue.`,
    `- Naming conventions are consistent (Rust snake_case fields, camelCase dprint keys, matching the schema).`,
    `- No \`<language>.enabled\` option was removed or renamed for a language the plugin still formats (they are the plugin's own and have no counterpart upstream), and every language reported to dprint in \`file_extensions()\`/\`file_names()\` is paired with the \`Language\` that \`FileKind::language()\` returns for its files.`,
    `- README.md was NOT modified other than adding a newly supported language to its list of supported languages and to the list of languages under "Disabling languages" (its config documentation is maintained separately); flag any other README.md change as a blocking issue.`,
    `- No obvious correctness bugs, and code style matches the surrounding code.`,
    ``,
    `When done, your FINAL message must be ONLY a JSON object (no markdown code fences, no extra prose) of exactly this shape:`,
    `{"approved": true|false, "summary": "one sentence", "issues": [{"severity": "blocking"|"nit", "description": "..."}]}`,
    `Set approved=false if there is any blocking issue; nits alone do not block.`,
  ].join("\n");
}

function parseReview(message: string): ReviewResult {
  const review = JSON.parse(extractJsonObject(message)) as ReviewResult;
  if (typeof review.approved !== "boolean" || !Array.isArray(review.issues)) {
    throw new Error(`Codex review returned malformed JSON:\n${message}`);
  }
  return review;
}

// Codex is instructed to emit only JSON, but tolerate an accidental code fence
// or surrounding prose by extracting the outermost { ... } object.
function extractJsonObject(text: string): string {
  const start = text.indexOf("{");
  const end = text.lastIndexOf("}");
  if (start === -1 || end === -1 || end < start) {
    throw new Error(`Could not find a JSON object in Codex review output:\n${text}`);
  }
  return text.slice(start, end + 1);
}

function logReview(review: ReviewResult): void {
  $.log(`Review: ${review.approved ? "approved" : "changes requested"} — ${review.summary}`);
  for (const issue of review.issues) {
    $.logLight(`  [${issue.severity}] ${issue.description}`);
  }
}

// setup ------------------------------------------------------------------------

function requireApiKey(): string {
  const apiKey = Deno.env.get("OPENAI_API_KEY");
  if (!apiKey) {
    throw new Error("OPENAI_API_KEY is not set. It is required to run the AI fixer and reviewer.");
  }
  return apiKey;
}

async function ensureCodexInstalled(): Promise<void> {
  const found = await $`codex --version`.noThrow().quiet();
  if (found.code === 0) {
    return;
  }
  $.logStep("Installing OpenAI Codex CLI...");
  await $`npm install -g @openai/codex`;
}

// `codex exec` does not read OPENAI_API_KEY on its own -- it needs credentials
// stored via `codex login` first, otherwise its requests go out with no auth
// header and the API returns 401. The key is piped over stdin so it never
// appears in the process arguments.
async function codexLogin(apiKey: string): Promise<void> {
  $.logStep("Authenticating Codex with the OpenAI API key...");
  await $`codex login --with-api-key`.stdinText(apiKey);
}
