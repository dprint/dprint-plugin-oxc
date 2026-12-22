use super::AstroCompressHtml;
use super::AstroOptions;
use super::CommentLineStrategy;
use super::Configuration;
use super::CustomGroupDefinition;
use super::ImportModifier;
use super::IndentStyle;
use super::JsdocOptions;
use super::LineEnding;
use super::LineWrappingStyle;
use super::SortImportsOptions;
use super::SortOrder;
use super::SortPackageJsonOptions;
use super::SvelteOptions;
use super::SvelteSortOrder;
use super::TailwindcssOptions;
use dprint_core::configuration::*;

/// Resolves configuration from a collection of key value strings.
///
/// # Example
///
/// ```
/// use dprint_core::configuration::ConfigKeyMap;
/// use dprint_core::configuration::resolve_global_config;
/// use dprint_plugin_oxc::configuration::resolve_config;
///
/// let mut config_map = ConfigKeyMap::new(); // get a collection of key value pairs from somewhere
/// let global_config_result = resolve_global_config(&mut config_map);
///
/// // check global_config_result.diagnostics here...
///
/// let config_result = resolve_config(
///     config_map,
///     &global_config_result.config
/// );
///
/// // check config_result.diagnostics here and use config_result.config
/// ```
pub fn resolve_config(
  config: ConfigKeyMap,
  global_config: &GlobalConfiguration,
) -> ResolveConfigurationResult<Configuration> {
  let mut diagnostics = Vec::new();
  let mut config = config;

  let indent_style = get_nullable_value(&mut config, "indentStyle", &mut diagnostics).or(global_config.use_tabs.map(
    |value| match value {
      true => IndentStyle::Tab,
      false => IndentStyle::Space,
    },
  ));
  let indent_width = get_nullable_value(&mut config, "indentWidth", &mut diagnostics)
    .or_else(|| get_nullable_value(&mut config, "indentSize", &mut diagnostics))
    .or(global_config.indent_width);
  let line_width = get_nullable_value(&mut config, "lineWidth", &mut diagnostics).or(
    global_config
      .line_width
      .map(|l| std::cmp::min(u16::MAX as u32, l) as u16),
  );

  let resolved_config = Configuration {
    line_ending: get_nullable_value(&mut config, "lineEnding", &mut diagnostics).or(
      match global_config.new_line_kind {
        Some(NewLineKind::CarriageReturnLineFeed) => Some(LineEnding::Crlf),
        Some(NewLineKind::LineFeed) => Some(LineEnding::Lf),
        Some(NewLineKind::Auto) => Some(LineEnding::Auto),
        None => None,
      },
    ),
    indent_style,
    indent_width,
    line_width,
    semicolons: get_nullable_value(&mut config, "semicolons", &mut diagnostics),
    quote_style: get_nullable_value(&mut config, "quoteStyle", &mut diagnostics),
    jsx_quote_style: get_nullable_value(&mut config, "jsxQuoteStyle", &mut diagnostics),
    quote_properties: get_nullable_value(&mut config, "quoteProperties", &mut diagnostics),
    arrow_parentheses: get_nullable_value(&mut config, "arrowParentheses", &mut diagnostics),
    trailing_commas: get_nullable_value(&mut config, "trailingCommas", &mut diagnostics)
      .or_else(|| get_nullable_value(&mut config, "trailingComma", &mut diagnostics)),
    bracket_spacing: get_nullable_value(&mut config, "bracketSpacing", &mut diagnostics),
    bracket_same_line: get_nullable_value(&mut config, "bracketSameLine", &mut diagnostics),
    single_attribute_per_line: get_nullable_value(&mut config, "singleAttributePerLine", &mut diagnostics),
    object_wrap: get_nullable_value(&mut config, "objectWrap", &mut diagnostics),
    operator_position: get_nullable_value(&mut config, "operatorPosition", &mut diagnostics),
    html_whitespace_sensitivity_ignore: get_nullable_value(
      &mut config,
      "htmlWhitespaceSensitivityIgnore",
      &mut diagnostics,
    ),
    prose_wrap: get_nullable_value(&mut config, "proseWrap", &mut diagnostics),
    embedded_language_formatting: get_nullable_value(&mut config, "embeddedLanguageFormatting", &mut diagnostics),
    insert_final_newline: get_nullable_value(&mut config, "insertFinalNewline", &mut diagnostics),
    sort_package_json: resolve_sort_package_json_options(&mut config, &mut diagnostics),
    experimental_sort_imports: resolve_sort_imports_options(&mut config, &mut diagnostics),
    experimental_tailwindcss: resolve_tailwindcss_options(&mut config, &mut diagnostics),
    jsdoc: resolve_jsdoc_options(&mut config, &mut diagnostics),
    javascript_enabled: get_nullable_value(&mut config, "javascript.enabled", &mut diagnostics),
    typescript_enabled: get_nullable_value(&mut config, "typescript.enabled", &mut diagnostics),
    json_enabled: get_nullable_value(&mut config, "json.enabled", &mut diagnostics),
    jsonc_enabled: get_nullable_value(&mut config, "jsonc.enabled", &mut diagnostics),
    json5_enabled: get_nullable_value(&mut config, "json5.enabled", &mut diagnostics),
    graphql_enabled: get_nullable_value(&mut config, "graphql.enabled", &mut diagnostics),
    css_enabled: get_nullable_value(&mut config, "css.enabled", &mut diagnostics),
    scss_enabled: get_nullable_value(&mut config, "scss.enabled", &mut diagnostics),
    less_enabled: get_nullable_value(&mut config, "less.enabled", &mut diagnostics),
    yaml_enabled: get_nullable_value(&mut config, "yaml.enabled", &mut diagnostics),
    markdown_enabled: get_nullable_value(&mut config, "markdown.enabled", &mut diagnostics),
    vue_enabled: get_nullable_value(&mut config, "vue.enabled", &mut diagnostics),
    vue_indent_script_and_style: get_nullable_value(&mut config, "vueIndentScriptAndStyle", &mut diagnostics),
    astro_enabled: get_nullable_value(&mut config, "astro.enabled", &mut diagnostics),
    astro: resolve_astro_options(&mut config, &mut diagnostics),
    svelte_enabled: get_nullable_value(&mut config, "svelte.enabled", &mut diagnostics),
    svelte: resolve_svelte_options(&mut config, &mut diagnostics),
    html_enabled: get_nullable_value(&mut config, "html.enabled", &mut diagnostics),
    html_whitespace_sensitivity: get_nullable_value(&mut config, "htmlWhitespaceSensitivity", &mut diagnostics),
    toml_enabled: get_nullable_value(&mut config, "toml.enabled", &mut diagnostics),
  };

  diagnostics.extend(get_unknown_property_diagnostics(config));

  ResolveConfigurationResult {
    config: resolved_config,
    diagnostics,
  }
}

fn resolve_sort_package_json_options(
  config: &mut ConfigKeyMap,
  diagnostics: &mut Vec<ConfigurationDiagnostic>,
) -> Option<SortPackageJsonOptions> {
  let (property_name, value) =
    take_aliased_value(config, &["sortPackageJson", "experimentalSortPackageJson"], diagnostics)?;
  match value {
    ConfigKeyValue::Bool(enabled) => Some(SortPackageJsonOptions {
      enabled,
      sort_scripts: false,
    }),
    ConfigKeyValue::Object(mut obj) => {
      let mut inner_diagnostics = Vec::new();
      let sort_scripts = get_nullable_value(&mut obj, "sortScripts", &mut inner_diagnostics).unwrap_or(false);
      push_unknown_properties(obj, &mut inner_diagnostics);
      diagnostics.extend(with_parent(&property_name, inner_diagnostics));
      Some(SortPackageJsonOptions {
        enabled: true,
        sort_scripts,
      })
    }
    _ => {
      diagnostics.push(ConfigurationDiagnostic {
        property_name,
        message: "expected a boolean or an object".to_string(),
      });
      None
    }
  }
}

fn resolve_sort_imports_options(
  config: &mut ConfigKeyMap,
  diagnostics: &mut Vec<ConfigurationDiagnostic>,
) -> Option<SortImportsOptions> {
  let (property_name, mut obj) = take_toggle_object(config, &["sortImports", "experimentalSortImports"], diagnostics)?;
  let mut inner_diagnostics = Vec::new();

  let partition_by_newline =
    get_nullable_value::<bool>(&mut obj, "partitionByNewline", &mut inner_diagnostics).unwrap_or(false);
  let partition_by_comment =
    get_nullable_value::<bool>(&mut obj, "partitionByComment", &mut inner_diagnostics).unwrap_or(false);
  let sort_side_effects =
    get_nullable_value::<bool>(&mut obj, "sortSideEffects", &mut inner_diagnostics).unwrap_or(false);
  let order = get_nullable_value::<SortOrder>(&mut obj, "order", &mut inner_diagnostics);
  let ignore_case = get_nullable_value::<bool>(&mut obj, "ignoreCase", &mut inner_diagnostics);
  // oxc rejects partitioning by newline along with newlines between the groups, so
  // only default to having newlines between the groups when not partitioning by newline
  let newlines_between = get_nullable_value::<bool>(&mut obj, "newlinesBetween", &mut inner_diagnostics)
    .or(partition_by_newline.then_some(false));

  let newline_boundary_overrides: Vec<Option<bool>> =
    take_array(&mut obj, "newlineBoundaryOverrides", &mut inner_diagnostics)
      .map(|values| {
        values
          .into_iter()
          .enumerate()
          .filter_map(|(index, value)| match value {
            ConfigKeyValue::Bool(value) => Some(Some(value)),
            ConfigKeyValue::Null => Some(None),
            _ => {
              inner_diagnostics.push(ConfigurationDiagnostic {
                property_name: format!("newlineBoundaryOverrides.{index}"),
                message: "Expected a boolean or null.".to_string(),
              });
              None
            }
          })
          .collect()
      })
      .unwrap_or_default();

  let internal_pattern = take_string_array(&mut obj, "internalPattern", &mut inner_diagnostics)
    .unwrap_or_else(|| vec!["~/".to_string(), "@/".to_string(), "#".to_string()]);

  // Parse groups, where each item is a group name, an array of group names, or a
  // `{ "newlinesBetween": bool }` marker for the boundary between two groups
  let (groups, marker_overrides) = match take_array(&mut obj, "groups", &mut inner_diagnostics) {
    Some(items) => resolve_sort_imports_groups(items, &mut inner_diagnostics),
    None => (
      vec![
        vec!["builtin".to_string()],
        vec!["external".to_string()],
        vec!["internal".to_string(), "subpath".to_string()],
        vec!["parent".to_string(), "sibling".to_string(), "index".to_string()],
        vec!["style".to_string()],
        vec!["unknown".to_string()],
      ],
      Vec::new(),
    ),
  };
  let newline_boundary_overrides = if marker_overrides.iter().any(Option::is_some) {
    if !newline_boundary_overrides.is_empty() {
      inner_diagnostics.push(ConfigurationDiagnostic {
        property_name: "newlineBoundaryOverrides".to_string(),
        message: "cannot be used along with `{ \"newlinesBetween\" }` markers in `groups`".to_string(),
      });
    }
    marker_overrides
  } else {
    newline_boundary_overrides
  };

  // Parse customGroups as array of objects with groupName and elementNamePattern
  let custom_groups = take_array(&mut obj, "customGroups", &mut inner_diagnostics)
    .map(|arr| {
      arr
        .into_iter()
        .enumerate()
        .filter_map(|(index, value)| resolve_custom_group(value, index, &mut inner_diagnostics))
        .collect::<Vec<_>>()
    })
    .unwrap_or_default();

  push_unknown_properties(obj, &mut inner_diagnostics);
  diagnostics.extend(with_parent(&property_name, inner_diagnostics));

  let options = SortImportsOptions {
    partition_by_newline,
    partition_by_comment,
    sort_side_effects,
    order,
    ignore_case,
    newlines_between,
    newline_boundary_overrides,
    internal_pattern,
    groups,
    custom_groups,
  };

  // report the combinations of options that oxc rejects
  if let Err(message) = crate::options::build_sort_imports_options(&options).validate() {
    diagnostics.push(ConfigurationDiagnostic { property_name, message });
  }

  Some(options)
}

fn resolve_tailwindcss_options(
  config: &mut ConfigKeyMap,
  diagnostics: &mut Vec<ConfigurationDiagnostic>,
) -> Option<TailwindcssOptions> {
  let (property_name, mut obj) =
    take_toggle_object(config, &["sortTailwindcss", "experimentalTailwindcss"], diagnostics)?;
  let mut inner_diagnostics = Vec::new();

  let preserve_whitespace =
    get_nullable_value::<bool>(&mut obj, "preserveWhitespace", &mut inner_diagnostics).unwrap_or(false);

  let functions = take_string_array(&mut obj, "functions", &mut inner_diagnostics).unwrap_or_default();
  let attributes = take_string_array(&mut obj, "attributes", &mut inner_diagnostics).unwrap_or_default();

  push_unknown_properties(obj, &mut inner_diagnostics);
  diagnostics.extend(with_parent(&property_name, inner_diagnostics));

  Some(TailwindcssOptions {
    functions,
    attributes,
    preserve_whitespace,
  })
}

fn resolve_jsdoc_options(
  config: &mut ConfigKeyMap,
  diagnostics: &mut Vec<ConfigurationDiagnostic>,
) -> Option<JsdocOptions> {
  let (property_name, mut obj) = take_toggle_object(config, &["jsdoc"], diagnostics)?;
  let mut inner_diagnostics = Vec::new();
  let options = JsdocOptions {
    capitalize_descriptions: get_nullable_value(&mut obj, "capitalizeDescriptions", &mut inner_diagnostics)
      .unwrap_or(true),
    comment_line_strategy: get_nullable_value::<CommentLineStrategy>(
      &mut obj,
      "commentLineStrategy",
      &mut inner_diagnostics,
    ),
    separate_tag_groups: get_nullable_value(&mut obj, "separateTagGroups", &mut inner_diagnostics).unwrap_or(false),
    separate_returns_from_param: get_nullable_value(&mut obj, "separateReturnsFromParam", &mut inner_diagnostics)
      .unwrap_or(false),
    bracket_spacing: get_nullable_value(&mut obj, "bracketSpacing", &mut inner_diagnostics).unwrap_or(false),
    description_with_dot: get_nullable_value(&mut obj, "descriptionWithDot", &mut inner_diagnostics).unwrap_or(false),
    add_default_to_description: get_nullable_value(&mut obj, "addDefaultToDescription", &mut inner_diagnostics)
      .unwrap_or(true),
    prefer_code_fences: get_nullable_value(&mut obj, "preferCodeFences", &mut inner_diagnostics).unwrap_or(false),
    line_wrapping_style: get_nullable_value::<LineWrappingStyle>(&mut obj, "lineWrappingStyle", &mut inner_diagnostics),
    description_tag: get_nullable_value(&mut obj, "descriptionTag", &mut inner_diagnostics).unwrap_or(false),
    keep_unparsable_example_indent: get_nullable_value(&mut obj, "keepUnparsableExampleIndent", &mut inner_diagnostics)
      .unwrap_or(false),
  };
  push_unknown_properties(obj, &mut inner_diagnostics);
  diagnostics.extend(with_parent(&property_name, inner_diagnostics));
  Some(options)
}

fn resolve_astro_options(
  config: &mut ConfigKeyMap,
  diagnostics: &mut Vec<ConfigurationDiagnostic>,
) -> Option<AstroOptions> {
  let value = config.shift_remove("astro")?;
  match value {
    ConfigKeyValue::Null => None,
    ConfigKeyValue::Object(mut obj) => {
      let mut inner_diagnostics = Vec::new();
      let options = AstroOptions {
        compress_html: get_nullable_value::<AstroCompressHtml>(&mut obj, "compressHTML", &mut inner_diagnostics),
        allow_shorthand: get_nullable_value(&mut obj, "allowShorthand", &mut inner_diagnostics),
        skip_frontmatter: get_nullable_value(&mut obj, "skipFrontmatter", &mut inner_diagnostics).unwrap_or(false),
      };
      push_unknown_properties(obj, &mut inner_diagnostics);
      diagnostics.extend(with_parent("astro", inner_diagnostics));
      Some(options)
    }
    _ => {
      diagnostics.push(ConfigurationDiagnostic {
        property_name: "astro".to_string(),
        message: "expected an object".to_string(),
      });
      None
    }
  }
}

fn resolve_svelte_options(
  config: &mut ConfigKeyMap,
  diagnostics: &mut Vec<ConfigurationDiagnostic>,
) -> Option<SvelteOptions> {
  let value = config.shift_remove("svelte")?;
  match value {
    ConfigKeyValue::Null => None,
    ConfigKeyValue::Object(mut obj) => {
      let mut inner_diagnostics = Vec::new();
      let options = SvelteOptions {
        sort_order: get_nullable_value::<SvelteSortOrder>(&mut obj, "sortOrder", &mut inner_diagnostics),
        allow_shorthand: get_nullable_value(&mut obj, "allowShorthand", &mut inner_diagnostics),
        indent_script_and_style: get_nullable_value(&mut obj, "indentScriptAndStyle", &mut inner_diagnostics),
      };
      push_unknown_properties(obj, &mut inner_diagnostics);
      diagnostics.extend(with_parent("svelte", inner_diagnostics));
      Some(options)
    }
    _ => {
      diagnostics.push(ConfigurationDiagnostic {
        property_name: "svelte".to_string(),
        message: "expected an object".to_string(),
      });
      None
    }
  }
}

fn resolve_sort_imports_groups(
  items: Vec<ConfigKeyValue>,
  diagnostics: &mut Vec<ConfigurationDiagnostic>,
) -> (Vec<Vec<String>>, Vec<Option<bool>>) {
  let mut groups: Vec<Vec<String>> = Vec::new();
  let mut newline_boundary_overrides = Vec::new();
  let mut pending_override = None;
  let groups_diagnostic = |message: &str| ConfigurationDiagnostic {
    property_name: "groups".to_string(),
    message: message.to_string(),
  };

  for (index, item) in items.into_iter().enumerate() {
    let group = match item {
      ConfigKeyValue::String(name) => vec![name],
      ConfigKeyValue::Array(names) => names
        .into_iter()
        .enumerate()
        .filter_map(|(name_index, name)| match name {
          ConfigKeyValue::String(name) => Some(name),
          _ => {
            diagnostics.push(ConfigurationDiagnostic {
              property_name: format!("groups.{index}.{name_index}"),
              message: "Expected a string.".to_string(),
            });
            None
          }
        })
        .collect(),
      ConfigKeyValue::Object(mut marker) => {
        let message = match marker.shift_remove("newlinesBetween") {
          Some(ConfigKeyValue::Bool(value)) if marker.is_empty() => {
            if groups.is_empty() {
              Some("`{ \"newlinesBetween\" }` marker cannot appear at the start of `groups`")
            } else if pending_override.is_some() {
              Some("consecutive `{ \"newlinesBetween\" }` markers are not allowed in `groups`")
            } else {
              pending_override = Some(value);
              None
            }
          }
          _ => Some("expected an object item to only have a boolean `newlinesBetween` property"),
        };
        diagnostics.extend(message.map(groups_diagnostic));
        continue;
      }
      _ => {
        diagnostics.push(groups_diagnostic(
          "expected a string, an array of strings, or a `{ \"newlinesBetween\" }` marker",
        ));
        continue;
      }
    };
    if !groups.is_empty() {
      newline_boundary_overrides.push(pending_override.take());
    }
    groups.push(group);
  }

  if pending_override.is_some() {
    diagnostics.push(groups_diagnostic(
      "`{ \"newlinesBetween\" }` marker cannot appear at the end of `groups`",
    ));
  }

  (groups, newline_boundary_overrides)
}

/// Resolves an item of `customGroups`, reporting the parts of it that aren't valid.
fn resolve_custom_group(
  value: ConfigKeyValue,
  index: usize,
  diagnostics: &mut Vec<ConfigurationDiagnostic>,
) -> Option<CustomGroupDefinition> {
  let ConfigKeyValue::Object(mut obj) = value else {
    diagnostics.push(ConfigurationDiagnostic {
      property_name: format!("customGroups.{index}"),
      message: "Expected an object.".to_string(),
    });
    return None;
  };

  let mut item_diagnostics = Vec::new();
  let group_name = match obj.shift_remove("groupName") {
    Some(ConfigKeyValue::String(group_name)) => group_name,
    Some(ConfigKeyValue::Null) | None => String::new(),
    Some(_) => {
      item_diagnostics.push(ConfigurationDiagnostic {
        property_name: "groupName".to_string(),
        message: "Expected a string.".to_string(),
      });
      String::new()
    }
  };
  let element_name_pattern =
    take_string_array(&mut obj, "elementNamePattern", &mut item_diagnostics).unwrap_or_default();
  let selector = get_nullable_value(&mut obj, "selector", &mut item_diagnostics);
  let modifiers = take_array(&mut obj, "modifiers", &mut item_diagnostics)
    .map(|values| {
      values
        .into_iter()
        .enumerate()
        .filter_map(|(modifier_index, value)| {
          let result = match value {
            ConfigKeyValue::String(value) => value.parse::<ImportModifier>().map_err(|err| err.to_string()),
            _ => Err("Expected a string.".to_string()),
          };
          match result {
            Ok(modifier) => Some(modifier),
            Err(message) => {
              item_diagnostics.push(ConfigurationDiagnostic {
                property_name: format!("modifiers.{modifier_index}"),
                message,
              });
              None
            }
          }
        })
        .collect()
    })
    .unwrap_or_default();
  push_unknown_properties(obj, &mut item_diagnostics);
  if !item_diagnostics.is_empty() {
    diagnostics.extend(with_parent(&format!("customGroups.{index}"), item_diagnostics));
  }

  Some(CustomGroupDefinition {
    group_name,
    element_name_pattern,
    selector,
    modifiers,
  })
}

/// Takes an option that is either a boolean toggle or an object of options, returning
/// the name of the property that was used along with its options when it's enabled.
fn take_toggle_object(
  config: &mut ConfigKeyMap,
  property_names: &[&str],
  diagnostics: &mut Vec<ConfigurationDiagnostic>,
) -> Option<(String, ConfigKeyMap)> {
  let (property_name, value) = take_aliased_value(config, property_names, diagnostics)?;
  match value {
    ConfigKeyValue::Object(obj) => Some((property_name, obj)),
    ConfigKeyValue::Bool(true) => Some((property_name, ConfigKeyMap::new())),
    ConfigKeyValue::Bool(false) => None,
    _ => {
      diagnostics.push(ConfigurationDiagnostic {
        property_name,
        message: "expected a boolean or an object".to_string(),
      });
      None
    }
  }
}

/// Takes the value of an option that has multiple names, returning the name that was
/// used along with its value. A null value is the same as the option not being set.
fn take_aliased_value(
  config: &mut ConfigKeyMap,
  property_names: &[&str],
  diagnostics: &mut Vec<ConfigurationDiagnostic>,
) -> Option<(String, ConfigKeyValue)> {
  let mut result: Option<(String, ConfigKeyValue)> = None;
  for property_name in property_names {
    match config.shift_remove(*property_name) {
      Some(ConfigKeyValue::Null) | None => {}
      Some(value) => match &result {
        Some((used_name, _)) => diagnostics.push(ConfigurationDiagnostic {
          property_name: property_name.to_string(),
          message: format!("cannot be specified along with `{used_name}`, which it is an alias of"),
        }),
        None => result = Some((property_name.to_string(), value)),
      },
    }
  }
  result
}

/// Takes the value of an array option, reporting a value that isn't an array.
/// A null value is the same as the option not being set.
fn take_array(
  obj: &mut ConfigKeyMap,
  key: &str,
  diagnostics: &mut Vec<ConfigurationDiagnostic>,
) -> Option<Vec<ConfigKeyValue>> {
  match obj.shift_remove(key)? {
    ConfigKeyValue::Array(values) => Some(values),
    ConfigKeyValue::Null => None,
    _ => {
      diagnostics.push(ConfigurationDiagnostic {
        property_name: key.to_string(),
        message: "Expected an array.".to_string(),
      });
      None
    }
  }
}

/// Takes the value of an option that's an array of strings, reporting the items that aren't strings.
fn take_string_array(
  obj: &mut ConfigKeyMap,
  key: &str,
  diagnostics: &mut Vec<ConfigurationDiagnostic>,
) -> Option<Vec<String>> {
  let values = take_array(obj, key, diagnostics)?;
  let strings = values
    .into_iter()
    .enumerate()
    .filter_map(|(index, value)| match value {
      ConfigKeyValue::String(value) => Some(value),
      _ => {
        diagnostics.push(ConfigurationDiagnostic {
          property_name: format!("{key}.{index}"),
          message: "Expected a string.".to_string(),
        });
        None
      }
    })
    .collect();
  Some(strings)
}

/// Reports the properties left in the object of an option as unknown.
fn push_unknown_properties(obj: ConfigKeyMap, diagnostics: &mut Vec<ConfigurationDiagnostic>) {
  diagnostics.extend(obj.into_iter().map(|(key, _)| ConfigurationDiagnostic {
    property_name: key,
    message: "Unknown property".to_string(),
  }));
}

/// Names the diagnostics of the properties in the object of an option by their path
/// from the root of the configuration (ex. `order` becomes `sortImports.order`).
fn with_parent(
  property_name: &str,
  diagnostics: Vec<ConfigurationDiagnostic>,
) -> impl Iterator<Item = ConfigurationDiagnostic> {
  diagnostics.into_iter().map(move |diagnostic| ConfigurationDiagnostic {
    property_name: format!("{property_name}.{}", diagnostic.property_name),
    message: diagnostic.message,
  })
}
