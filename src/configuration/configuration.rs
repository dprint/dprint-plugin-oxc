use dprint_core::configuration::ParseConfigurationError;
use dprint_core::generate_str_to_from;
use serde::Deserialize;
use serde::Serialize;

#[derive(Clone, PartialEq, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LineEnding {
  Lf,
  Cr,
  Crlf,
  /// Uses the line ending of the last line in each file.
  Auto,
}

generate_str_to_from![LineEnding, [Lf, "lf"], [Cr, "cr"], [Crlf, "crlf"], [Auto, "auto"]];

#[derive(Clone, PartialEq, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum IndentStyle {
  Tab,
  Space,
}

generate_str_to_from![IndentStyle, [Tab, "tab"], [Space, "space"]];

#[derive(Clone, PartialEq, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Semicolons {
  Always,
  AsNeeded,
}

generate_str_to_from![Semicolons, [Always, "always"], [AsNeeded, "asNeeded"]];

#[derive(Clone, PartialEq, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum QuoteStyle {
  Single,
  Double,
}

generate_str_to_from![QuoteStyle, [Single, "single"], [Double, "double"]];

#[derive(Clone, PartialEq, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum QuoteProperties {
  AsNeeded,
  Preserve,
  Consistent,
}

generate_str_to_from![
  QuoteProperties,
  [AsNeeded, "asNeeded"],
  [Preserve, "preserve"],
  [Consistent, "consistent"]
];

#[derive(Clone, PartialEq, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ArrowParentheses {
  Always,
  AsNeeded,
}

generate_str_to_from![ArrowParentheses, [Always, "always"], [AsNeeded, "asNeeded"]];

#[derive(Clone, PartialEq, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TrailingCommas {
  All,
  Es5,
  None,
}

generate_str_to_from![TrailingCommas, [All, "all"], [Es5, "es5"], [None, "none"]];

#[derive(Clone, PartialEq, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ObjectWrap {
  Preserve,
  Collapse,
}

generate_str_to_from![ObjectWrap, [Preserve, "preserve"], [Collapse, "collapse"]];

#[derive(Clone, PartialEq, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AstroCompressHtml {
  Jsx,
  Html,
  None,
}

generate_str_to_from![AstroCompressHtml, [Jsx, "jsx"], [Html, "html"], [None, "none"]];

#[derive(Clone, PartialEq, Copy, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SvelteSortOrder {
  OptionsScriptsMarkupStyles,
  OptionsScriptsStylesMarkup,
  OptionsMarkupStylesScripts,
  OptionsMarkupScriptsStyles,
  OptionsStylesMarkupScripts,
  OptionsStylesScriptsMarkup,
  ScriptsOptionsMarkupStyles,
  ScriptsOptionsStylesMarkup,
  MarkupOptionsStylesScripts,
  MarkupOptionsScriptsStyles,
  StylesOptionsMarkupScripts,
  StylesOptionsScriptsMarkup,
  ScriptsMarkupOptionsStyles,
  ScriptsStylesOptionsMarkup,
  MarkupStylesOptionsScripts,
  MarkupScriptsOptionsStyles,
  StylesMarkupOptionsScripts,
  StylesScriptsOptionsMarkup,
  ScriptsMarkupStylesOptions,
  ScriptsStylesMarkupOptions,
  MarkupStylesScriptsOptions,
  MarkupScriptsStylesOptions,
  StylesMarkupScriptsOptions,
  StylesScriptsMarkupOptions,
  None,
}

generate_str_to_from![
  SvelteSortOrder,
  [OptionsScriptsMarkupStyles, "options-scripts-markup-styles"],
  [OptionsScriptsStylesMarkup, "options-scripts-styles-markup"],
  [OptionsMarkupStylesScripts, "options-markup-styles-scripts"],
  [OptionsMarkupScriptsStyles, "options-markup-scripts-styles"],
  [OptionsStylesMarkupScripts, "options-styles-markup-scripts"],
  [OptionsStylesScriptsMarkup, "options-styles-scripts-markup"],
  [ScriptsOptionsMarkupStyles, "scripts-options-markup-styles"],
  [ScriptsOptionsStylesMarkup, "scripts-options-styles-markup"],
  [MarkupOptionsStylesScripts, "markup-options-styles-scripts"],
  [MarkupOptionsScriptsStyles, "markup-options-scripts-styles"],
  [StylesOptionsMarkupScripts, "styles-options-markup-scripts"],
  [StylesOptionsScriptsMarkup, "styles-options-scripts-markup"],
  [ScriptsMarkupOptionsStyles, "scripts-markup-options-styles"],
  [ScriptsStylesOptionsMarkup, "scripts-styles-options-markup"],
  [MarkupStylesOptionsScripts, "markup-styles-options-scripts"],
  [MarkupScriptsOptionsStyles, "markup-scripts-options-styles"],
  [StylesMarkupOptionsScripts, "styles-markup-options-scripts"],
  [StylesScriptsOptionsMarkup, "styles-scripts-options-markup"],
  [ScriptsMarkupStylesOptions, "scripts-markup-styles-options"],
  [ScriptsStylesMarkupOptions, "scripts-styles-markup-options"],
  [MarkupStylesScriptsOptions, "markup-styles-scripts-options"],
  [MarkupScriptsStylesOptions, "markup-scripts-styles-options"],
  [StylesMarkupScriptsOptions, "styles-markup-scripts-options"],
  [StylesScriptsMarkupOptions, "styles-scripts-markup-options"],
  [None, "none"]
];

#[derive(Clone, PartialEq, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OperatorPosition {
  Start,
  End,
}

generate_str_to_from![OperatorPosition, [Start, "start"], [End, "end"]];

#[derive(Clone, PartialEq, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HtmlWhitespaceSensitivity {
  Css,
  Strict,
  Ignore,
}

generate_str_to_from![
  HtmlWhitespaceSensitivity,
  [Css, "css"],
  [Strict, "strict"],
  [Ignore, "ignore"]
];

#[derive(Clone, PartialEq, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProseWrap {
  Preserve,
  Always,
  Never,
}

generate_str_to_from![ProseWrap, [Preserve, "preserve"], [Always, "always"], [Never, "never"]];

#[derive(Clone, PartialEq, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EmbeddedLanguageFormatting {
  Auto,
  Off,
}

generate_str_to_from![EmbeddedLanguageFormatting, [Auto, "auto"], [Off, "off"]];

#[derive(Clone, PartialEq, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SortOrder {
  Asc,
  Desc,
}

generate_str_to_from![SortOrder, [Asc, "asc"], [Desc, "desc"]];

#[derive(Clone, PartialEq, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CommentLineStrategy {
  SingleLine,
  Multiline,
  Keep,
}

generate_str_to_from![
  CommentLineStrategy,
  [SingleLine, "singleLine"],
  [Multiline, "multiline"],
  [Keep, "keep"]
];

#[derive(Clone, PartialEq, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LineWrappingStyle {
  Greedy,
  Balance,
}

generate_str_to_from![LineWrappingStyle, [Greedy, "greedy"], [Balance, "balance"]];

#[derive(Clone, PartialEq, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ImportSelector {
  Type,
  SideEffectStyle,
  SideEffect,
  Style,
  Index,
  Sibling,
  Parent,
  Subpath,
  Internal,
  Builtin,
  External,
  Import,
}

generate_str_to_from![
  ImportSelector,
  [Type, "type"],
  [SideEffectStyle, "side_effect_style"],
  [SideEffect, "side_effect"],
  [Style, "style"],
  [Index, "index"],
  [Sibling, "sibling"],
  [Parent, "parent"],
  [Subpath, "subpath"],
  [Internal, "internal"],
  [Builtin, "builtin"],
  [External, "external"],
  [Import, "import"]
];

#[derive(Clone, PartialEq, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ImportModifier {
  SideEffect,
  Type,
  Value,
  Default,
  Wildcard,
  Named,
}

generate_str_to_from![
  ImportModifier,
  [SideEffect, "side_effect"],
  [Type, "type"],
  [Value, "value"],
  [Default, "default"],
  [Wildcard, "wildcard"],
  [Named, "named"]
];

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SortImportsOptions {
  #[serde(default)]
  pub partition_by_newline: bool,
  #[serde(default)]
  pub partition_by_comment: bool,
  #[serde(default)]
  pub sort_side_effects: bool,
  pub order: Option<SortOrder>,
  pub ignore_case: Option<bool>,
  pub newlines_between: Option<bool>,
  #[serde(default)]
  pub newline_boundary_overrides: Vec<Option<bool>>,
  #[serde(default)]
  pub internal_pattern: Vec<String>,
  #[serde(default)]
  pub groups: Vec<Vec<String>>,
  #[serde(default)]
  pub custom_groups: Vec<crate::configuration::CustomGroupDefinition>,
}

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomGroupDefinition {
  #[serde(default)]
  pub group_name: String,
  #[serde(default)]
  pub element_name_pattern: Vec<String>,
  pub selector: Option<ImportSelector>,
  #[serde(default)]
  pub modifiers: Vec<ImportModifier>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SortPackageJsonOptions {
  #[serde(default = "default_true")]
  pub enabled: bool,
  #[serde(default)]
  pub sort_scripts: bool,
}

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TailwindcssOptions {
  #[serde(default)]
  pub functions: Vec<String>,
  #[serde(default)]
  pub attributes: Vec<String>,
  #[serde(default)]
  pub preserve_whitespace: bool,
}

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JsdocOptions {
  #[serde(default = "default_true")]
  pub capitalize_descriptions: bool,
  pub comment_line_strategy: Option<CommentLineStrategy>,
  #[serde(default)]
  pub separate_tag_groups: bool,
  #[serde(default)]
  pub separate_returns_from_param: bool,
  #[serde(default)]
  pub bracket_spacing: bool,
  #[serde(default)]
  pub description_with_dot: bool,
  #[serde(default = "default_true")]
  pub add_default_to_description: bool,
  #[serde(default)]
  pub prefer_code_fences: bool,
  pub line_wrapping_style: Option<LineWrappingStyle>,
  #[serde(default)]
  pub description_tag: bool,
  #[serde(default)]
  pub keep_unparsable_example_indent: bool,
}

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AstroOptions {
  #[serde(rename = "compressHTML")]
  pub compress_html: Option<AstroCompressHtml>,
  pub allow_shorthand: Option<bool>,
  #[serde(default)]
  pub skip_frontmatter: bool,
}

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SvelteOptions {
  pub sort_order: Option<SvelteSortOrder>,
  pub allow_shorthand: Option<bool>,
  pub indent_script_and_style: Option<bool>,
}

const fn default_true() -> bool {
  true
}

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Configuration {
  pub line_ending: Option<LineEnding>,
  pub indent_style: Option<IndentStyle>,
  pub indent_width: Option<u8>,
  pub line_width: Option<u16>,
  pub semicolons: Option<Semicolons>,
  pub quote_style: Option<QuoteStyle>,
  pub jsx_quote_style: Option<QuoteStyle>,
  pub quote_properties: Option<QuoteProperties>,
  pub arrow_parentheses: Option<ArrowParentheses>,
  pub trailing_commas: Option<TrailingCommas>,
  pub bracket_spacing: Option<bool>,
  pub bracket_same_line: Option<bool>,
  pub single_attribute_per_line: Option<bool>,
  pub object_wrap: Option<ObjectWrap>,
  pub operator_position: Option<OperatorPosition>,
  pub html_whitespace_sensitivity: Option<HtmlWhitespaceSensitivity>,
  pub html_whitespace_sensitivity_ignore: Option<bool>,
  pub prose_wrap: Option<ProseWrap>,
  pub embedded_language_formatting: Option<EmbeddedLanguageFormatting>,
  pub insert_final_newline: Option<bool>,
  /// Options for sorting `package.json` files, which are sorted when this is `None`.
  pub sort_package_json: Option<SortPackageJsonOptions>,
  pub experimental_sort_imports: Option<SortImportsOptions>,
  pub experimental_tailwindcss: Option<TailwindcssOptions>,
  pub jsdoc: Option<JsdocOptions>,
  pub javascript_enabled: Option<bool>,
  pub typescript_enabled: Option<bool>,
  pub json_enabled: Option<bool>,
  pub jsonc_enabled: Option<bool>,
  pub json5_enabled: Option<bool>,
  pub graphql_enabled: Option<bool>,
  pub css_enabled: Option<bool>,
  pub scss_enabled: Option<bool>,
  pub less_enabled: Option<bool>,
  pub yaml_enabled: Option<bool>,
  pub markdown_enabled: Option<bool>,
  pub toml_enabled: Option<bool>,
  pub html_enabled: Option<bool>,
  pub vue_enabled: Option<bool>,
  pub vue_indent_script_and_style: Option<bool>,
  pub astro_enabled: Option<bool>,
  pub astro: Option<AstroOptions>,
  pub svelte_enabled: Option<bool>,
  pub svelte: Option<SvelteOptions>,
}

impl Configuration {
  /// Gets if the files of the language are formatted, which is the case
  /// unless the language was turned off with its `<language>.enabled` option.
  pub fn is_language_enabled(&self, language: Language) -> bool {
    let enabled = match language {
      Language::JavaScript => self.javascript_enabled,
      Language::TypeScript => self.typescript_enabled,
      Language::Json => self.json_enabled,
      Language::Jsonc => self.jsonc_enabled,
      Language::Json5 => self.json5_enabled,
      Language::Graphql => self.graphql_enabled,
      Language::Css => self.css_enabled,
      Language::Scss => self.scss_enabled,
      Language::Less => self.less_enabled,
      Language::Yaml => self.yaml_enabled,
      Language::Markdown => self.markdown_enabled,
      Language::Toml => self.toml_enabled,
      Language::Html => self.html_enabled,
      Language::Vue => self.vue_enabled,
      Language::Astro => self.astro_enabled,
      Language::Svelte => self.svelte_enabled,
    };
    enabled != Some(false)
  }
}

/// A language that can be turned off with its `<language>.enabled` option.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
  JavaScript,
  TypeScript,
  Json,
  Jsonc,
  Json5,
  Graphql,
  Css,
  Scss,
  Less,
  Yaml,
  Markdown,
  Toml,
  Html,
  Vue,
  Astro,
  Svelte,
}
