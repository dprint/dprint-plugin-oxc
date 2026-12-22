// @ts-check
const assert = require("assert");
const createFromBuffer = require("@dprint/formatter").createFromBuffer;
const getBuffer = require("./index").getBuffer;

const formatter = createFromBuffer(getBuffer());
const result = formatter.formatText({
  filePath: "file.js",
  fileText: "console.log (   5 )",
});

assert.strictEqual(result, "console.log(5);\n");

// ensure the other formatters work in the Wasm build
for (
  const [filePath, fileText, expected] of [
    ["file.json", "{\"a\":1}", "{ \"a\": 1 }\n"],
    ["file.css", "a{b:c}", "a {\n  b: c;\n}\n"],
    ["file.graphql", "{a}", "{\n  a\n}\n"],
    ["file.yaml", "a:   1", "a: 1\n"],
    ["file.toml", "a=1", "a = 1\n"],
    ["Page.astro", "---\nconst a=1\n---\n<p>{a}</p>", "---\nconst a = 1;\n---\n\n<p>{a}</p>\n"],
    ["App.svelte", "<script>let a=1</script><p>{a}</p>", "<script>\n  let a = 1;\n</script>\n\n<p>{a}</p>\n"],
    ["file.ts", "const a = css`a{b:c}`;", "const a = css`\n  a {\n    b: c;\n  }\n`;\n"],
  ]
) {
  assert.strictEqual(formatter.formatText({ filePath, fileText }), expected, filePath);
}
