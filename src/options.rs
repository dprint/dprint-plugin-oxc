use oxc_formatter::ArrowParentheses;
use oxc_formatter::CommentLineStrategy;
use oxc_formatter::CustomGroupDefinition;
use oxc_formatter::GroupEntry;
use oxc_formatter::ImportModifier;
use oxc_formatter::ImportSelector;
use oxc_formatter::JsFormatOptions;
use oxc_formatter::JsdocOptions;
use oxc_formatter::LineWrappingStyle;
use oxc_formatter::ObjectWrap;
use oxc_formatter::OperatorPosition;
use oxc_formatter::QuoteProperties;
use oxc_formatter::QuoteStyle;
use oxc_formatter::Semicolons;
use oxc_formatter::SortImportsOptions;
use oxc_formatter::SortOrder;
use oxc_formatter::TrailingCommas;
use oxc_formatter_core::CoreFormatOptions;
use oxc_formatter_core::FormatOptions;
use oxc_formatter_core::IndentStyle;
use oxc_formatter_core::IndentWidth;
use oxc_formatter_core::LineEnding;
use oxc_formatter_core::LineWidth;
use oxc_formatter_css::CssFormatOptions;
use oxc_formatter_css::CssVariant;
use oxc_formatter_graphql::GraphqlFormatOptions;
use oxc_formatter_htmlish::AstroCompressHtml;
use oxc_formatter_htmlish::HtmlishFormatOptions;
use oxc_formatter_htmlish::HtmlishVariant;
use oxc_formatter_htmlish::SvelteSection;
use oxc_formatter_htmlish::SvelteSortOrder;
use oxc_formatter_htmlish::WhitespaceSensitivity;
use oxc_formatter_json::JsonFormatOptions;
use oxc_formatter_json::JsonVariant;
use oxc_formatter_markdown::MarkdownFormatOptions;
use oxc_formatter_toml::TomlFormatOptions;
use oxc_formatter_yaml::YamlFormatOptions;

use crate::configuration::Configuration;

// The functions in this file map this plugin's configuration onto the options of each
// of oxc's formatters the same way oxfmt maps its configuration onto them (see
// `apps/oxfmt/src/core/options` in the oxc repo). The options are shared between the
// languages, so for example `quoteStyle` applies to JS, CSS, JSON5, YAML, and Markdown.

/// Builds the options every formatter shares.
pub fn build_core_options(config: &Configuration) -> CoreFormatOptions {
  let mut options = CoreFormatOptions::default();

  if let Some(line_ending) = config.line_ending {
    options.line_ending = match line_ending {
      crate::configuration::LineEnding::Lf => LineEnding::Lf,
      crate::configuration::LineEnding::Cr => LineEnding::Cr,
      crate::configuration::LineEnding::Crlf => LineEnding::Crlf,
      // this is resolved for each file in `format_text`, so it's only here when there's no file
      crate::configuration::LineEnding::Auto => LineEnding::Lf,
    };
  }

  if let Some(indent_style) = config.indent_style {
    options.indent_style = match indent_style {
      crate::configuration::IndentStyle::Tab => IndentStyle::Tab,
      crate::configuration::IndentStyle::Space => IndentStyle::Space,
    };
  }

  if let Some(value) = config.indent_width
    && let Ok(width) = IndentWidth::try_from(value)
  {
    options.indent_width = width;
  }

  if let Some(value) = config.line_width
    && let Ok(width) = LineWidth::try_from(value)
  {
    options.line_width = width;
  }

  options
}

pub fn build_js_options(config: &Configuration) -> JsFormatOptions {
  let mut options = JsFormatOptions::default();
  options.apply_core(build_core_options(config));

  if let Some(semicolons) = config.semicolons {
    options.semicolons = match semicolons {
      crate::configuration::Semicolons::Always => Semicolons::Always,
      crate::configuration::Semicolons::AsNeeded => Semicolons::AsNeeded,
    };
  }

  if let Some(quote_style) = config.quote_style {
    options.quote_style = match quote_style {
      crate::configuration::QuoteStyle::Single => QuoteStyle::Single,
      crate::configuration::QuoteStyle::Double => QuoteStyle::Double,
    };
  }

  if let Some(quote_style) = config.jsx_quote_style {
    options.jsx_quote_style = match quote_style {
      crate::configuration::QuoteStyle::Single => QuoteStyle::Single,
      crate::configuration::QuoteStyle::Double => QuoteStyle::Double,
    };
  }

  if let Some(quote_properties) = config.quote_properties {
    options.quote_properties = match quote_properties {
      crate::configuration::QuoteProperties::AsNeeded => QuoteProperties::AsNeeded,
      crate::configuration::QuoteProperties::Preserve => QuoteProperties::Preserve,
      crate::configuration::QuoteProperties::Consistent => QuoteProperties::Consistent,
    };
  }

  if let Some(arrow_parens) = config.arrow_parentheses {
    options.arrow_parentheses = match arrow_parens {
      crate::configuration::ArrowParentheses::Always => ArrowParentheses::Always,
      crate::configuration::ArrowParentheses::AsNeeded => ArrowParentheses::AsNeeded,
    };
  }

  if let Some(trailing_commas) = config.trailing_commas {
    options.trailing_commas = match trailing_commas {
      crate::configuration::TrailingCommas::All => TrailingCommas::All,
      crate::configuration::TrailingCommas::Es5 => TrailingCommas::Es5,
      crate::configuration::TrailingCommas::None => TrailingCommas::None,
    };
  }

  if let Some(bracket_spacing) = config.bracket_spacing {
    options.bracket_spacing = bracket_spacing.into();
  }

  if let Some(bracket_same_line) = config.bracket_same_line {
    options.bracket_same_line = bracket_same_line;
  }

  if let Some(single_attribute_per_line) = config.single_attribute_per_line {
    options.single_attribute_per_line = single_attribute_per_line;
  }

  if let Some(object_wrap) = config.object_wrap {
    options.object_wrap = match object_wrap {
      crate::configuration::ObjectWrap::Preserve => ObjectWrap::Preserve,
      crate::configuration::ObjectWrap::Collapse => ObjectWrap::Collapse,
    };
  }

  if let Some(operator_position) = config.operator_position {
    options.operator_position = match operator_position {
      crate::configuration::OperatorPosition::Start => OperatorPosition::Start,
      crate::configuration::OperatorPosition::End => OperatorPosition::End,
    };
  }

  if let Some(html_whitespace_sensitivity_ignore) = config.html_whitespace_sensitivity_ignore {
    options.html_whitespace_sensitivity_ignore = html_whitespace_sensitivity_ignore;
  }

  if let Some(sensitivity) = config.html_whitespace_sensitivity {
    options.html_whitespace_sensitivity_ignore =
      matches!(sensitivity, crate::configuration::HtmlWhitespaceSensitivity::Ignore);
  }

  options.sort_imports = config
    .experimental_sort_imports
    .as_ref()
    .map(build_sort_imports_options);

  // `sort_tailwindcss` is left off because the classes it collects are ordered by a
  // sorter the host provides, which oxc only has an implementation of in JS. Collecting
  // without sorting would only normalize the whitespace of the classes, so like oxfmt's
  // pure Rust build nothing is collected until a sorter exists.

  if let Some(ref jsdoc) = config.jsdoc {
    options.jsdoc = Some(JsdocOptions {
      capitalize_descriptions: jsdoc.capitalize_descriptions,
      comment_line_strategy: jsdoc
        .comment_line_strategy
        .map(|strategy| match strategy {
          crate::configuration::CommentLineStrategy::SingleLine => CommentLineStrategy::SingleLine,
          crate::configuration::CommentLineStrategy::Multiline => CommentLineStrategy::Multiline,
          crate::configuration::CommentLineStrategy::Keep => CommentLineStrategy::Keep,
        })
        .unwrap_or_default(),
      separate_tag_groups: jsdoc.separate_tag_groups,
      separate_returns_from_param: jsdoc.separate_returns_from_param,
      bracket_spacing: jsdoc.bracket_spacing,
      description_with_dot: jsdoc.description_with_dot,
      add_default_to_description: jsdoc.add_default_to_description,
      prefer_code_fences: jsdoc.prefer_code_fences,
      line_wrapping_style: jsdoc
        .line_wrapping_style
        .map(|style| match style {
          crate::configuration::LineWrappingStyle::Greedy => LineWrappingStyle::Greedy,
          crate::configuration::LineWrappingStyle::Balance => LineWrappingStyle::Balance,
        })
        .unwrap_or_default(),
      description_tag: jsdoc.description_tag,
      keep_unparsable_example_indent: jsdoc.keep_unparsable_example_indent,
    });
  }

  options
}

pub fn build_sort_imports_options(sort_imports: &crate::configuration::SortImportsOptions) -> SortImportsOptions {
  SortImportsOptions {
    partition_by_newline: sort_imports.partition_by_newline,
    partition_by_comment: sort_imports.partition_by_comment,
    sort_side_effects: sort_imports.sort_side_effects,
    order: sort_imports
      .order
      .map(|o| match o {
        crate::configuration::SortOrder::Asc => SortOrder::Asc,
        crate::configuration::SortOrder::Desc => SortOrder::Desc,
      })
      .unwrap_or_default(),
    ignore_case: sort_imports.ignore_case.unwrap_or(true),
    newlines_between: sort_imports.newlines_between.unwrap_or(true),
    internal_pattern: sort_imports.internal_pattern.clone(),
    groups: sort_imports
      .groups
      .iter()
      .map(|group| group.iter().map(|s| GroupEntry::parse(s)).collect())
      .collect(),
    custom_groups: sort_imports
      .custom_groups
      .iter()
      .map(|g| CustomGroupDefinition {
        group_name: g.group_name.clone(),
        element_name_pattern: g.element_name_pattern.clone(),
        selector: g.selector.map(|selector| match selector {
          crate::configuration::ImportSelector::Type => ImportSelector::Type,
          crate::configuration::ImportSelector::SideEffectStyle => ImportSelector::SideEffectStyle,
          crate::configuration::ImportSelector::SideEffect => ImportSelector::SideEffect,
          crate::configuration::ImportSelector::Style => ImportSelector::Style,
          crate::configuration::ImportSelector::Index => ImportSelector::Index,
          crate::configuration::ImportSelector::Sibling => ImportSelector::Sibling,
          crate::configuration::ImportSelector::Parent => ImportSelector::Parent,
          crate::configuration::ImportSelector::Subpath => ImportSelector::Subpath,
          crate::configuration::ImportSelector::Internal => ImportSelector::Internal,
          crate::configuration::ImportSelector::Builtin => ImportSelector::Builtin,
          crate::configuration::ImportSelector::External => ImportSelector::External,
          crate::configuration::ImportSelector::Import => ImportSelector::Import,
        }),
        modifiers: g
          .modifiers
          .iter()
          .map(|modifier| match modifier {
            crate::configuration::ImportModifier::SideEffect => ImportModifier::SideEffect,
            crate::configuration::ImportModifier::Type => ImportModifier::Type,
            crate::configuration::ImportModifier::Value => ImportModifier::Value,
            crate::configuration::ImportModifier::Default => ImportModifier::Default,
            crate::configuration::ImportModifier::Wildcard => ImportModifier::Wildcard,
            crate::configuration::ImportModifier::Named => ImportModifier::Named,
          })
          .collect(),
      })
      .collect(),
    newline_boundary_overrides: sort_imports.newline_boundary_overrides.clone(),
  }
}

pub fn build_json_options(config: &Configuration, variant: JsonVariant) -> JsonFormatOptions {
  let mut options = JsonFormatOptions {
    variant,
    ..Default::default()
  };
  options.apply_core(build_core_options(config));

  // "all" and "es5" are indistinguishable for JSON
  if let Some(trailing_commas) = config.trailing_commas {
    options.trailing_commas = match trailing_commas {
      crate::configuration::TrailingCommas::All | crate::configuration::TrailingCommas::Es5 => {
        oxc_formatter_json::TrailingCommas::Always
      }
      crate::configuration::TrailingCommas::None => oxc_formatter_json::TrailingCommas::Never,
    };
  }

  if let Some(bracket_spacing) = config.bracket_spacing {
    options.bracket_spacing = bracket_spacing.into();
  }

  if let Some(object_wrap) = config.object_wrap {
    options.object_wrap = match object_wrap {
      crate::configuration::ObjectWrap::Preserve => oxc_formatter_json::ObjectWrap::Preserve,
      crate::configuration::ObjectWrap::Collapse => oxc_formatter_json::ObjectWrap::Collapse,
    };
  }

  if let Some(quote_style) = config.quote_style {
    options.quote_style = match quote_style {
      crate::configuration::QuoteStyle::Single => oxc_formatter_json::QuoteStyle::Single,
      crate::configuration::QuoteStyle::Double => oxc_formatter_json::QuoteStyle::Double,
    };
  }

  if let Some(quote_properties) = config.quote_properties {
    options.quote_properties = match quote_properties {
      crate::configuration::QuoteProperties::AsNeeded => oxc_formatter_json::QuoteProperties::AsNeeded,
      crate::configuration::QuoteProperties::Preserve => oxc_formatter_json::QuoteProperties::Preserve,
      crate::configuration::QuoteProperties::Consistent => oxc_formatter_json::QuoteProperties::Consistent,
    };
  }

  options
}

pub fn build_css_options(config: &Configuration, variant: CssVariant) -> CssFormatOptions {
  // `sort_tailwindcss` is left off for the same reason as in `build_js_options`
  let mut options = CssFormatOptions {
    variant,
    ..Default::default()
  };
  options.apply_core(build_core_options(config));

  if let Some(quote_style) = config.quote_style {
    options.quote_style = match quote_style {
      crate::configuration::QuoteStyle::Single => oxc_formatter_css::QuoteStyle::Single,
      crate::configuration::QuoteStyle::Double => oxc_formatter_css::QuoteStyle::Double,
    };
  }

  // "all" and "es5" are indistinguishable for CSS, where this only applies to SCSS maps
  if let Some(trailing_commas) = config.trailing_commas {
    options.trailing_commas = match trailing_commas {
      crate::configuration::TrailingCommas::All | crate::configuration::TrailingCommas::Es5 => {
        oxc_formatter_css::TrailingCommas::Always
      }
      crate::configuration::TrailingCommas::None => oxc_formatter_css::TrailingCommas::Never,
    };
  }

  options
}

pub fn build_graphql_options(config: &Configuration) -> GraphqlFormatOptions {
  let mut options = GraphqlFormatOptions::default();
  options.apply_core(build_core_options(config));

  if let Some(bracket_spacing) = config.bracket_spacing {
    options.bracket_spacing = bracket_spacing.into();
  }

  options
}

pub fn build_yaml_options(config: &Configuration) -> YamlFormatOptions {
  let mut options = YamlFormatOptions::default();
  options.apply_core(build_core_options(config));

  if let Some(prose_wrap) = config.prose_wrap {
    options.prose_wrap = match prose_wrap {
      crate::configuration::ProseWrap::Preserve => oxc_formatter_yaml::ProseWrap::Preserve,
      crate::configuration::ProseWrap::Always => oxc_formatter_yaml::ProseWrap::Always,
      crate::configuration::ProseWrap::Never => oxc_formatter_yaml::ProseWrap::Never,
    };
  }

  if let Some(quote_style) = config.quote_style {
    options.quote_style = match quote_style {
      crate::configuration::QuoteStyle::Single => oxc_formatter_yaml::QuoteStyle::Single,
      crate::configuration::QuoteStyle::Double => oxc_formatter_yaml::QuoteStyle::Double,
    };
  }

  if let Some(bracket_spacing) = config.bracket_spacing {
    options.bracket_spacing = bracket_spacing.into();
  }

  // "all" and "es5" are indistinguishable for YAML, where this only applies to flow collections
  if let Some(trailing_commas) = config.trailing_commas {
    options.trailing_commas = match trailing_commas {
      crate::configuration::TrailingCommas::All | crate::configuration::TrailingCommas::Es5 => {
        oxc_formatter_yaml::TrailingCommas::Always
      }
      crate::configuration::TrailingCommas::None => oxc_formatter_yaml::TrailingCommas::Never,
    };
  }

  options
}

pub fn build_markdown_options(config: &Configuration) -> MarkdownFormatOptions {
  let mut options = MarkdownFormatOptions::default();
  options.apply_core(build_core_options(config));

  if let Some(prose_wrap) = config.prose_wrap {
    options.prose_wrap = match prose_wrap {
      crate::configuration::ProseWrap::Preserve => oxc_formatter_markdown::ProseWrap::Preserve,
      crate::configuration::ProseWrap::Always => oxc_formatter_markdown::ProseWrap::Always,
      crate::configuration::ProseWrap::Never => oxc_formatter_markdown::ProseWrap::Never,
    };
  }

  if let Some(quote_style) = config.quote_style {
    options.quote_style = match quote_style {
      crate::configuration::QuoteStyle::Single => oxc_formatter_markdown::QuoteStyle::Single,
      crate::configuration::QuoteStyle::Double => oxc_formatter_markdown::QuoteStyle::Double,
    };
  }

  options
}

pub fn build_toml_options(config: &Configuration) -> TomlFormatOptions {
  let mut options = TomlFormatOptions::default();
  options.apply_core(build_core_options(config));

  // "all" and "es5" are indistinguishable for TOML arrays
  if let Some(trailing_commas) = config.trailing_commas {
    options.trailing_commas = match trailing_commas {
      crate::configuration::TrailingCommas::All | crate::configuration::TrailingCommas::Es5 => {
        oxc_formatter_toml::TrailingCommas::Always
      }
      crate::configuration::TrailingCommas::None => oxc_formatter_toml::TrailingCommas::Never,
    };
  }

  options
}

pub fn build_html_options(config: &Configuration, variant: HtmlishVariant) -> HtmlishFormatOptions {
  let mut options = HtmlishFormatOptions {
    variant,
    ..Default::default()
  };
  options.apply_core(build_core_options(config));
  if let Some(sensitivity) = config.html_whitespace_sensitivity {
    options.whitespace_sensitivity = match sensitivity {
      crate::configuration::HtmlWhitespaceSensitivity::Css => WhitespaceSensitivity::Css,
      crate::configuration::HtmlWhitespaceSensitivity::Strict => WhitespaceSensitivity::Strict,
      crate::configuration::HtmlWhitespaceSensitivity::Ignore => WhitespaceSensitivity::Ignore,
    };
  } else if config.html_whitespace_sensitivity_ignore == Some(true) {
    options.whitespace_sensitivity = WhitespaceSensitivity::Ignore;
  }
  if let Some(value) = config.bracket_same_line {
    options.bracket_same_line = value;
  }
  if let Some(value) = config.single_attribute_per_line {
    options.single_attribute_per_line = value;
  }
  if let Some(value) = config.vue_indent_script_and_style {
    options.vue_indent_script_and_style = value;
  }
  if let Some(quote_style) = config.jsx_quote_style {
    options.jsx_single_quote = quote_style == crate::configuration::QuoteStyle::Single;
  }
  if let Some(ref astro) = config.astro {
    if let Some(compress_html) = astro.compress_html {
      options.astro_compress_html = match compress_html {
        crate::configuration::AstroCompressHtml::Jsx => AstroCompressHtml::Jsx,
        crate::configuration::AstroCompressHtml::Html => AstroCompressHtml::Html,
        crate::configuration::AstroCompressHtml::None => AstroCompressHtml::None,
      };
    }
    options.astro_allow_shorthand = astro.allow_shorthand;
    options.astro_skip_frontmatter = astro.skip_frontmatter;
  }
  if let Some(ref svelte) = config.svelte {
    if let Some(sort_order) = svelte.sort_order {
      options.svelte_sort_order = build_svelte_sort_order(sort_order);
    }
    // `None` and `Some(true)` both mean `true` in `oxc_formatter_htmlish`
    if svelte.allow_shorthand == Some(false) {
      options.svelte_allow_shorthand = Some(false);
    }
    if svelte.indent_script_and_style == Some(false) {
      options.svelte_indent_script_and_style = Some(false);
    }
  }
  options
}

fn build_svelte_sort_order(sort_order: crate::configuration::SvelteSortOrder) -> SvelteSortOrder {
  use crate::configuration::SvelteSortOrder as ConfigOrder;
  use SvelteSection::Markup;
  use SvelteSection::Options;
  use SvelteSection::Scripts;
  use SvelteSection::Styles;

  match sort_order {
    ConfigOrder::OptionsScriptsMarkupStyles => SvelteSortOrder::Sections([Options, Scripts, Markup, Styles]),
    ConfigOrder::OptionsScriptsStylesMarkup => SvelteSortOrder::Sections([Options, Scripts, Styles, Markup]),
    ConfigOrder::OptionsMarkupStylesScripts => SvelteSortOrder::Sections([Options, Markup, Styles, Scripts]),
    ConfigOrder::OptionsMarkupScriptsStyles => SvelteSortOrder::Sections([Options, Markup, Scripts, Styles]),
    ConfigOrder::OptionsStylesMarkupScripts => SvelteSortOrder::Sections([Options, Styles, Markup, Scripts]),
    ConfigOrder::OptionsStylesScriptsMarkup => SvelteSortOrder::Sections([Options, Styles, Scripts, Markup]),
    ConfigOrder::ScriptsOptionsMarkupStyles => SvelteSortOrder::Sections([Scripts, Options, Markup, Styles]),
    ConfigOrder::ScriptsOptionsStylesMarkup => SvelteSortOrder::Sections([Scripts, Options, Styles, Markup]),
    ConfigOrder::MarkupOptionsStylesScripts => SvelteSortOrder::Sections([Markup, Options, Styles, Scripts]),
    ConfigOrder::MarkupOptionsScriptsStyles => SvelteSortOrder::Sections([Markup, Options, Scripts, Styles]),
    ConfigOrder::StylesOptionsMarkupScripts => SvelteSortOrder::Sections([Styles, Options, Markup, Scripts]),
    ConfigOrder::StylesOptionsScriptsMarkup => SvelteSortOrder::Sections([Styles, Options, Scripts, Markup]),
    ConfigOrder::ScriptsMarkupOptionsStyles => SvelteSortOrder::Sections([Scripts, Markup, Options, Styles]),
    ConfigOrder::ScriptsStylesOptionsMarkup => SvelteSortOrder::Sections([Scripts, Styles, Options, Markup]),
    ConfigOrder::MarkupStylesOptionsScripts => SvelteSortOrder::Sections([Markup, Styles, Options, Scripts]),
    ConfigOrder::MarkupScriptsOptionsStyles => SvelteSortOrder::Sections([Markup, Scripts, Options, Styles]),
    ConfigOrder::StylesMarkupOptionsScripts => SvelteSortOrder::Sections([Styles, Markup, Options, Scripts]),
    ConfigOrder::StylesScriptsOptionsMarkup => SvelteSortOrder::Sections([Styles, Scripts, Options, Markup]),
    ConfigOrder::ScriptsMarkupStylesOptions => SvelteSortOrder::Sections([Scripts, Markup, Styles, Options]),
    ConfigOrder::ScriptsStylesMarkupOptions => SvelteSortOrder::Sections([Scripts, Styles, Markup, Options]),
    ConfigOrder::MarkupStylesScriptsOptions => SvelteSortOrder::Sections([Markup, Styles, Scripts, Options]),
    ConfigOrder::MarkupScriptsStylesOptions => SvelteSortOrder::Sections([Markup, Scripts, Styles, Options]),
    ConfigOrder::StylesMarkupScriptsOptions => SvelteSortOrder::Sections([Styles, Markup, Scripts, Options]),
    ConfigOrder::StylesScriptsMarkupOptions => SvelteSortOrder::Sections([Styles, Scripts, Markup, Options]),
    ConfigOrder::None => SvelteSortOrder::None,
  }
}

#[cfg(test)]
mod test {
  use dprint_core::configuration::ConfigKeyMap;
  use dprint_core::configuration::GlobalConfiguration;
  use oxc_formatter_css::CssVariant;
  use oxc_formatter_htmlish::HtmlishVariant;
  use oxc_formatter_json::JsonVariant;
  use pretty_assertions::assert_eq;
  use serde_json::json;

  use super::*;
  use crate::configuration::EmbeddedLanguageFormatting;
  use crate::configuration::Language;
  use crate::configuration::resolve_config;

  /// Checks that setting each option to its default in `deployment/schema.json` formats
  /// the same as not setting it, which catches the schema drifting from oxc's defaults.
  #[test]
  fn should_have_schema_defaults_matching_resolved_config() {
    let schema: serde_json::Value = serde_json::from_str(include_str!("../deployment/schema.json")).unwrap();
    let default_options = effective_options(json!({}));
    for (key, property) in schema["properties"].as_object().unwrap() {
      let property = match property["$ref"].as_str() {
        Some(path) => &schema["definitions"][path.trim_start_matches("#/definitions/")],
        None => property,
      };
      if let Some(default) = property.get("default") {
        assert_eq!(
          effective_options(json!({ key: default })),
          default_options,
          "default of {key}"
        );
      }

      // the defaults of an option that's an object of options are compared to it being enabled
      let objects = property["oneOf"].as_array().into_iter().flatten().chain([property]);
      for object in objects {
        for (name, nested) in object["properties"].as_object().into_iter().flatten() {
          if let Some(default) = nested.get("default") {
            let baseline = if property.get("oneOf").is_some() {
              effective_options(json!({ key: true }))
            } else {
              default_options.clone()
            };
            assert_eq!(
              effective_options(json!({ key: { name: default } })),
              baseline,
              "default of {key}.{name}"
            );
          }
        }
      }
    }
  }

  #[test]
  fn svelte_sort_order_variants_match_oxc_parser() {
    let schema: serde_json::Value = serde_json::from_str(include_str!("../deployment/schema.json")).unwrap();
    let values = schema["properties"]["svelte"]["properties"]["sortOrder"]["enum"]
      .as_array()
      .unwrap();
    assert_eq!(values.len(), 25);
    for value in values {
      let text = value.as_str().unwrap();
      let parsed: crate::configuration::SvelteSortOrder = text.parse().unwrap();
      assert_eq!(parsed.to_string(), text);
      assert_eq!(build_svelte_sort_order(parsed), SvelteSortOrder::parse(text).unwrap());
    }
  }

  /// Gets everything a configuration changes about formatting, the way `format_text` reads it.
  fn effective_options(config: serde_json::Value) -> String {
    let config: ConfigKeyMap = serde_json::from_value(config).unwrap();
    let result = resolve_config(config, &GlobalConfiguration::default());
    assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
    let config = result.config;
    let oxc_options = (
      build_js_options(&config),
      build_json_options(&config, JsonVariant::Json),
      build_css_options(&config, CssVariant::Css),
      build_graphql_options(&config),
      build_yaml_options(&config),
      build_markdown_options(&config),
      build_toml_options(&config),
      build_html_options(&config, HtmlishVariant::Html),
    );
    let languages = [
      Language::JavaScript,
      Language::TypeScript,
      Language::Json,
      Language::Jsonc,
      Language::Json5,
      Language::Graphql,
      Language::Css,
      Language::Scss,
      Language::Less,
      Language::Yaml,
      Language::Markdown,
      Language::Toml,
      Language::Html,
      Language::Vue,
      Language::Astro,
      Language::Svelte,
    ]
    .map(|language| (language, config.is_language_enabled(language)));
    let plugin_options = (
      config.insert_final_newline != Some(false),
      config.embedded_language_formatting == Some(EmbeddedLanguageFormatting::Off),
      match &config.sort_package_json {
        Some(options) => (options.enabled, options.sort_scripts),
        None => (true, false),
      },
      serde_json::to_string(&config.experimental_tailwindcss).unwrap(),
    );
    format!("{oxc_options:#?}\n{languages:?}\n{plugin_options:?}")
  }
}
