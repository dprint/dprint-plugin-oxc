use std::sync::Arc;

use oxc_allocator::Allocator;
use oxc_formatter::CssInJsTemplate;
use oxc_formatter::ExpressionLayout;
use oxc_formatter::ExpressionRoot;
use oxc_formatter::HostSequence;
use oxc_formatter::HtmlInJsTemplate;
use oxc_formatter::JsEmbeddedIn;
use oxc_formatter::JsRoot;
use oxc_formatter::JsxMarkup;
use oxc_formatter::MarkdownInJsTemplate;
use oxc_formatter::ParamsParens;
use oxc_formatter::ProgramLayout;
use oxc_formatter::ProgramSemicolons;
use oxc_formatter::QuoteStyle;
use oxc_formatter::SourceType;
use oxc_formatter_core::DispatchRequest;
use oxc_formatter_core::DispatchResponse;
use oxc_formatter_core::EmbeddedError;
use oxc_formatter_core::EmbeddedIr;
use oxc_formatter_core::FormatDispatcher;
use oxc_formatter_core::FormatOptions;
use oxc_formatter_core::FormatSession;
use oxc_formatter_core::InputKind;
use oxc_formatter_core::PrintWidth;
use oxc_formatter_core::PrinterOptions;
use oxc_formatter_core::SessionServices;
use oxc_formatter_core::StringEmbedder;
use oxc_formatter_css::CssEmbeddedIn;
use oxc_formatter_css::CssFormatOptions;
use oxc_formatter_css::CssVariant;
use oxc_formatter_graphql::GraphqlFormatOptions;
use oxc_formatter_htmlish::AstroExpressionPosition;
use oxc_formatter_htmlish::CssInHtmlStyleAttribute;
use oxc_formatter_htmlish::HtmlishEmbeddedIn;
use oxc_formatter_htmlish::HtmlishFormatOptions;
use oxc_formatter_htmlish::HtmlishVariant;
use oxc_formatter_htmlish::JsAsModule;
use oxc_formatter_htmlish::JsInAngularTemplate;
use oxc_formatter_htmlish::JsInAstroExpression;
use oxc_formatter_htmlish::JsInHtmlEventHandler;
use oxc_formatter_htmlish::JsInSvelte;
use oxc_formatter_htmlish::JsInVueTemplate;
use oxc_formatter_json::JsonFormatOptions;
use oxc_formatter_json::JsonVariant;
use oxc_formatter_markdown::MarkdownFormatOptions;
use oxc_formatter_markdown::XxxInMarkdownCodeBlock;
use oxc_formatter_toml::TomlFormatOptions;
use oxc_formatter_yaml::YamlFormatOptions;

use crate::configuration::Configuration;
use crate::configuration::EmbeddedLanguageFormatting;
use crate::options::build_core_options;
use crate::options::build_css_options;
use crate::options::build_graphql_options;
use crate::options::build_html_options;
use crate::options::build_js_options;
use crate::options::build_json_options;
use crate::options::build_markdown_options;
use crate::options::build_toml_options;
use crate::options::build_yaml_options;

/// Builds the services of a root formatter run, which are what format the code that's
/// embedded in a file (ex. CSS or GraphQL in a JS template literal, a fenced code block
/// in a JSDoc comment, or the front matter of a CSS file).
///
/// This mirrors the services of oxfmt's pure Rust build (see `apps/oxfmt/src/core/embed`
/// in the oxc repo), so there is no Tailwind sorter because oxc only has one in JS.
pub fn build_session_services(config: &Configuration) -> SessionServices {
  let embedded_languages_off = config.embedded_language_formatting == Some(EmbeddedLanguageFormatting::Off);

  let dispatcher = build_dispatcher(config);
  let string_embedder = (!embedded_languages_off).then(|| {
    let dispatcher = dispatcher.clone();
    let printer_options = build_core_options(config).as_print_options();
    let embedder: StringEmbedder = Arc::new(move |language: &str, code: &str, print_width: usize| {
      format_fence(language, code, print_width, &dispatcher, printer_options.clone())
    });
    embedder
  });

  SessionServices {
    dispatcher: Some(dispatcher),
    string_embedder,
    tailwind_sorter: None,
    embedded_languages_off,
  }
}

fn build_dispatcher(config: &Configuration) -> FormatDispatcher {
  let options = EmbeddedOptions::new(config);
  into_dispatcher(move |session, request| {
    let text = request.text;
    Ok(match request.language {
      "javascript" => format_embedded_js(
        session,
        &request,
        SourceType::from_extension("js").expect("js is a supported source type"),
        &options,
      ),
      "typescript" | "angular-ts" => format_embedded_js(
        session,
        &request,
        SourceType::from_extension("ts").expect("ts is a supported source type"),
        &options,
      ),
      "graphql" | "gql" => to_response(oxc_formatter_graphql::format_to_ir(session, text, options.graphql)),
      "css" | "postcss" | "scss" | "less" => {
        // css-in-js is always parsed as SCSS with `${}` placeholder markers
        let is_css_in_js = request
          .parent_context
          .is_some_and(|context| context.downcast_ref::<CssInJsTemplate>().is_some());
        let variant = match request.language {
          _ if is_css_in_js => CssVariant::Scss,
          "scss" => CssVariant::Scss,
          "less" => CssVariant::Less,
          _ => CssVariant::Css,
        };
        to_response(oxc_formatter_css::format_to_ir(
          session,
          text,
          CssFormatOptions { variant, ..options.css },
          if is_css_in_js {
            Some(CssEmbeddedIn::CssInJsTemplate(CssInJsTemplate::PLACEHOLDER))
          } else {
            request
              .parent_context_as::<CssInHtmlStyleAttribute>()
              .map(|_| CssEmbeddedIn::HtmlStyleAttribute)
          },
        ))
      }
      "html" | "vue" | "angular-html" | "angular" | "astro" | "svelte" => {
        let embedded_in = if let Some(context) = request.parent_context_as::<HtmlInJsTemplate>() {
          // a JS template literal's HTML (`html` tag, Angular's `@Component` template)
          Some(HtmlishEmbeddedIn {
            indent_multiple_roots: context.indent_multiple_roots,
            placeholder: Some(HtmlInJsTemplate::PLACEHOLDER),
          })
        } else if let Some(&context) = request.parent_context_as::<HtmlishEmbeddedIn>() {
          // a `<script type="text/html">` body in one: its parent's placeholders, its own layout
          Some(HtmlishEmbeddedIn {
            indent_multiple_roots: false,
            ..context
          })
        } else if request.parent_context_as::<HtmlInJsdocFence>().is_some() {
          None
        } else {
          Some(HtmlishEmbeddedIn::default())
        };
        to_response(oxc_formatter_htmlish::format_to_ir(
          session,
          text,
          HtmlishFormatOptions {
            variant: match request.language {
              "vue" => HtmlishVariant::Vue,
              "angular-html" | "angular" => HtmlishVariant::Angular,
              "astro" => HtmlishVariant::Astro,
              "svelte" => HtmlishVariant::Svelte,
              _ => HtmlishVariant::Html,
            },
            ..options.html.clone()
          },
          embedded_in,
        ))
      }
      "toml" => to_response(oxc_formatter_toml::format_to_ir(session, text, options.toml)),
      "yaml" | "yml" => to_response(oxc_formatter_yaml::format_to_ir(session, text, options.yaml)),
      "json" | "jsonc" | "json5" => {
        let variant = match request.language {
          "jsonc" => JsonVariant::Jsonc,
          "json5" => JsonVariant::Json5,
          _ => JsonVariant::Json,
        };
        to_response(oxc_formatter_json::format_to_ir(
          session,
          text,
          JsonFormatOptions {
            variant,
            ..options.json
          },
        ))
      }
      "markdown" | "md" => {
        let in_js_template = request
          .parent_context
          .is_some_and(|context| context.downcast_ref::<MarkdownInJsTemplate>().is_some())
          || request
            .parent_context
            .and_then(|context| context.downcast_ref::<XxxInMarkdownCodeBlock>())
            .is_some_and(|context| context.in_js_template);
        to_response(oxc_formatter_markdown::format_to_ir(
          session,
          text,
          options.markdown,
          in_js_template,
        ))
      }
      language => match SourceType::from_extension(language) {
        Ok(source_type) => format_embedded_js(session, &request, source_type, &options),
        Err(_) => DispatchResponse::PreserveOriginal,
      },
      // oxfmt formats other languages with Prettier or not at all
    })
  })
}

fn format_embedded_js<'a>(
  session: &FormatSession<'a>,
  request: &DispatchRequest<'a, '_>,
  source_type: SourceType,
  options: &EmbeddedOptions,
) -> DispatchResponse<'a> {
  // parse unambiguous JS/TS parts as ES modules when their host runs them as modules;
  // explicit script extensions (`cjs`, `cts`) keep their reading
  let source_type = source_type.with_module(
    source_type.is_unambiguous()
      && (request.parent_context_as::<JsAsModule>().is_some()
        || request.parent_context_as::<JsInSvelte>().is_some()
        || request.parent_context_as::<JsInAstroExpression>().is_some()),
  );
  let (js_root, js_embedded_in) = js_root_of(request);
  to_js_response(oxc_formatter::format_to_ir(
    session,
    request.text,
    source_type,
    js_options(options, js_root),
    js_root,
    js_embedded_in,
    request.preformatted,
  ))
}

// ties the request text and response to the session arena
fn into_dispatcher<F>(dispatch: F) -> FormatDispatcher
where
  F: for<'a, 'r> Fn(&FormatSession<'a>, DispatchRequest<'a, 'r>) -> Result<DispatchResponse<'a>, String>
    + Send
    + Sync
    + 'static,
{
  Arc::new(dispatch)
}

fn js_root_of(request: &DispatchRequest<'_, '_>) -> (JsRoot, JsEmbeddedIn) {
  let in_attribute = |semicolons| JsRoot::Program {
    semicolons,
    layout: ProgramLayout::Indented,
  };
  let expression = |layout| ExpressionRoot {
    layout,
    tailwind_classes: false,
    ends_at_double_brace: false,
    reads_as_statements: false,
    sequence: HostSequence::Code,
    in_jsx_braces: false,
    regex_start_in_parens: false,
    host_suffix: 0,
  };
  if let Some(&part) = request.parent_context_as::<JsInVueTemplate>() {
    let root = match part {
      JsInVueTemplate::Interpolation => JsRoot::Expression(ExpressionRoot {
        ends_at_double_brace: true,
        ..expression(ExpressionLayout::Bare)
      }),
      JsInVueTemplate::Binding { tailwind_classes } => JsRoot::Expression(ExpressionRoot {
        tailwind_classes,
        ..expression(ExpressionLayout::Hug { literals: true })
      }),
      JsInVueTemplate::Expression {
        tailwind_classes,
        in_parens,
      } => JsRoot::Expression(ExpressionRoot {
        tailwind_classes,
        sequence: if in_parens {
          HostSequence::InHostParens
        } else {
          HostSequence::Code
        },
        ..expression(ExpressionLayout::Hug { literals: false })
      }),
      JsInVueTemplate::HandlerExpression => JsRoot::Expression(ExpressionRoot {
        reads_as_statements: true,
        sequence: HostSequence::InHostParens,
        ..expression(ExpressionLayout::Hug { literals: false })
      }),
      JsInVueTemplate::ForSource => JsRoot::Expression(expression(ExpressionLayout::Group)),
      JsInVueTemplate::Handler => in_attribute(ProgramSemicolons::MarksStatements),
      JsInVueTemplate::ForAlias => JsRoot::FunctionParams {
        parens: ParamsParens::WhenMany,
      },
      JsInVueTemplate::SlotProps => JsRoot::FunctionParams {
        parens: ParamsParens::Never,
      },
      JsInVueTemplate::ScriptGeneric => JsRoot::TypeParameters,
    };
    let html_attribute_quote = (part != JsInVueTemplate::Interpolation).then_some(QuoteStyle::Double);
    return (
      root,
      JsEmbeddedIn {
        html_attribute_quote,
        inlines_code: true,
        ..JsEmbeddedIn::default()
      },
    );
  }
  if let Some(&part) = request.parent_context_as::<JsInAngularTemplate>() {
    let root = match part {
      JsInAngularTemplate::Interpolation | JsInAngularTemplate::ValueInterpolation => ExpressionRoot {
        ends_at_double_brace: true,
        ..expression(ExpressionLayout::Bare)
      },
      JsInAngularTemplate::Binding { tailwind_classes, .. } => ExpressionRoot {
        tailwind_classes,
        host_suffix: part.suffix_len(),
        ..expression(ExpressionLayout::Hug { literals: true })
      },
      JsInAngularTemplate::AttributePiece { tailwind_classes } => ExpressionRoot {
        tailwind_classes,
        ..expression(ExpressionLayout::Bare)
      },
      JsInAngularTemplate::BlockPiece => expression(ExpressionLayout::Bare),
    };
    let embedded_in = JsEmbeddedIn {
      html_attribute_quote: part.in_html_attribute().then_some(QuoteStyle::Double),
      // Angular compiles its own reading of the code, so nothing is inlined
      inlines_code: false,
      template_expressions_only: true,
      pipes: true,
      ..JsEmbeddedIn::default()
    };
    return (JsRoot::Expression(root), embedded_in);
  }
  if let Some(&part) = request.parent_context_as::<JsInAstroExpression>() {
    let JsInAstroExpression {
      position,
      tailwind_classes,
      hugs_tags,
    } = part;
    let embedded_in = JsEmbeddedIn {
      inlines_code: true,
      jsx_markup: Some(JsxMarkup {
        children: JsInAstroExpression::MARKUP_CHILDREN,
        reads_raw_text: JsInAstroExpression::READS_RAW_TEXT,
        js_string_attributes: JsInAstroExpression::JS_STRING_ATTRIBUTES,
      }),
      tailwind_bound_attribute: Some(JsInAstroExpression::TAILWIND_BOUND_ATTRIBUTE),
      ..JsEmbeddedIn::default()
    };
    let layout = match position {
      _ if hugs_tags => ExpressionLayout::Bare,
      AstroExpressionPosition::Child => ExpressionLayout::JsxContainer { child: true },
      AstroExpressionPosition::Attribute | AstroExpressionPosition::Prop => {
        ExpressionLayout::JsxContainer { child: false }
      }
      AstroExpressionPosition::Spread => ExpressionLayout::JsxSpread,
      AstroExpressionPosition::Markup => ExpressionLayout::Bare,
      AstroExpressionPosition::Empty => return (JsRoot::EmptyJsxContainer, embedded_in),
    };
    let sequence = if position.reads_as_one_value() {
      HostSequence::InHostParens
    } else {
      HostSequence::Code
    };
    return (
      JsRoot::Expression(ExpressionRoot {
        sequence,
        in_jsx_braces: position != AstroExpressionPosition::Markup,
        tailwind_classes,
        ..expression(layout)
      }),
      embedded_in,
    );
  }
  if let Some(&part) = request.parent_context_as::<JsInSvelte>() {
    let expression = |layout| ExpressionRoot {
      in_jsx_braces: true,
      ..expression(layout)
    };
    let root = match part {
      JsInSvelte::Child { after_brace } => JsRoot::Expression(ExpressionRoot {
        regex_start_in_parens: after_brace,
        ..expression(ExpressionLayout::JsxContainer { child: true })
      }),
      JsInSvelte::HuggedChild { after_brace } => JsRoot::Expression(ExpressionRoot {
        regex_start_in_parens: after_brace,
        ..expression(ExpressionLayout::Bare)
      }),
      JsInSvelte::Head | JsInSvelte::Attribute { quoted: true } => {
        JsRoot::Expression(expression(ExpressionLayout::Bare))
      }
      JsInSvelte::Attribute { quoted: false } => {
        JsRoot::Expression(expression(ExpressionLayout::JsxContainer { child: false }))
      }
      JsInSvelte::Binding => JsRoot::Expression(ExpressionRoot {
        sequence: HostSequence::Values,
        ..expression(ExpressionLayout::JsxContainer { child: false })
      }),
      JsInSvelte::Debug => JsRoot::Expression(ExpressionRoot {
        sequence: HostSequence::Values,
        ..expression(ExpressionLayout::Group)
      }),
      JsInSvelte::Declaration => JsRoot::Program {
        semicolons: ProgramSemicolons::LoneDeclarationOmitted,
        layout: ProgramLayout::Bare,
      },
      JsInSvelte::Pattern => JsRoot::FunctionParams {
        parens: ParamsParens::Never,
      },
      JsInSvelte::Parameters => JsRoot::FunctionParams {
        parens: ParamsParens::Function,
      },
      JsInSvelte::TypeParameters | JsInSvelte::ScriptGenerics => JsRoot::TypeParameters,
    };
    let html_attribute_quote = matches!(
      part,
      JsInSvelte::Attribute { quoted: true } | JsInSvelte::ScriptGenerics
    )
    .then_some(QuoteStyle::Double);
    return (
      root,
      JsEmbeddedIn {
        html_attribute_quote,
        inlines_code: false,
        ..JsEmbeddedIn::default()
      },
    );
  }
  if let Some(handler) = request.parent_context_as::<JsInHtmlEventHandler>() {
    let root = in_attribute(ProgramSemicolons::LoneExpressionOmitted);
    return (
      root,
      JsEmbeddedIn {
        html_attribute_quote: Some(if handler.single_quoted {
          QuoteStyle::Single
        } else {
          QuoteStyle::Double
        }),
        ..JsEmbeddedIn::default()
      },
    );
  }
  let semicolons = if request.parent_context_as::<XxxInMarkdownCodeBlock>().is_some() {
    ProgramSemicolons::LoneJsxOmitted
  } else {
    ProgramSemicolons::AsOptions
  };
  let root = JsRoot::Program {
    semicolons,
    layout: ProgramLayout::Bare,
  };
  (root, JsEmbeddedIn::default())
}

fn js_options(options: &EmbeddedOptions, root: JsRoot) -> oxc_formatter::JsFormatOptions {
  let mut js = options.js.clone();
  if !matches!(
    root,
    JsRoot::Program {
      layout: ProgramLayout::Bare,
      ..
    }
  ) {
    js.sort_imports = None;
  }
  js
}

/// The options of the embedded languages, which are those of the file they're embedded in.
struct EmbeddedOptions {
  js: oxc_formatter::JsFormatOptions,
  graphql: GraphqlFormatOptions,
  css: CssFormatOptions,
  yaml: YamlFormatOptions,
  json: JsonFormatOptions,
  markdown: MarkdownFormatOptions,
  toml: TomlFormatOptions,
  html: HtmlishFormatOptions,
}

impl EmbeddedOptions {
  fn new(config: &Configuration) -> Self {
    Self {
      js: build_js_options(config),
      graphql: build_graphql_options(config),
      css: build_css_options(config, CssVariant::Css),
      yaml: build_yaml_options(config),
      json: build_json_options(config, JsonVariant::Json),
      markdown: build_markdown_options(config),
      toml: build_toml_options(config),
      html: build_html_options(config, HtmlishVariant::Html),
    }
  }
}

/// Embedded code that fails to parse is left as-is rather than failing to format the file.
fn to_response<'a, E>(result: Result<EmbeddedIr<'a>, E>) -> DispatchResponse<'a> {
  match result {
    Ok(embedded) => DispatchResponse::Formatted(embedded),
    Err(_) => DispatchResponse::PreserveOriginal,
  }
}

fn to_js_response(result: Result<EmbeddedIr<'_>, EmbeddedError>) -> DispatchResponse<'_> {
  match result {
    Ok(embedded) => DispatchResponse::Formatted(embedded),
    Err(EmbeddedError::Syntax(error)) => DispatchResponse::SyntaxError(error),
    Err(EmbeddedError::Unformattable(_)) => DispatchResponse::PreserveOriginal,
  }
}

// marks a standalone HTML document in a JSDoc fence
struct HtmlInJsdocFence;

/// Formats a fenced code block in a JSDoc comment, where an error keeps the block as-is.
fn format_fence(
  language: &str,
  code: &str,
  print_width: usize,
  dispatcher: &FormatDispatcher,
  printer_options: PrinterOptions,
) -> Result<String, String> {
  let allocator = Allocator::default();
  let session = FormatSession::with_services(
    &allocator,
    InputKind::Fragment,
    SessionServices {
      dispatcher: Some(dispatcher.clone()),
      ..Default::default()
    },
  );
  // the width is what's available to the block at its position in the comment
  let printer_options =
    printer_options.with_print_width(PrintWidth::new(u32::try_from(print_width).unwrap_or(u32::MAX)));
  session
    .dispatch_to_string(
      DispatchRequest {
        language,
        text: code,
        input_kind: InputKind::Fragment,
        parent_context: Some(&HtmlInJsdocFence),
        preformatted: None,
        host_language: false,
      },
      printer_options,
    )?
    .map(|mut code| {
      // the block is re-embedded line by line, so there is no trailing newline
      code.truncate(code.trim_end().len());
      code
    })
    .ok_or_else(|| format!("No formatter for '{language}'."))
}

#[cfg(test)]
mod test {
  use super::*;

  /// Every language that oxfmt formats natively when it's embedded is formatted
  /// (a dropped language would be left as-is and fail here).
  #[test]
  fn every_native_language_dispatches() {
    let allocator = Allocator::default();
    let session = FormatSession::with_services(
      &allocator,
      InputKind::PhysicalFile,
      SessionServices {
        dispatcher: Some(build_dispatcher(&Configuration::default())),
        ..Default::default()
      },
    );

    for language in [
      "js",
      "javascript",
      "jsx",
      "mjs",
      "cjs",
      "ts",
      "typescript",
      "angular-ts",
      "mts",
      "cts",
      "tsx",
      "graphql",
      "gql",
      "css",
      "postcss",
      "scss",
      "less",
      "yaml",
      "yml",
      "json",
      "jsonc",
      "json5",
      "markdown",
      "md",
      "toml",
      "html",
      "vue",
      "angular-html",
      "angular",
      "astro",
      "svelte",
    ] {
      let text = match language {
        "graphql" | "gql" => "{ a }",
        "css" | "postcss" | "scss" | "less" => "a { color: red }",
        "yaml" | "yml" => "a: 1",
        "json" | "jsonc" | "json5" => "{ \"a\": 1 }",
        "markdown" | "md" => "#  a",
        "html" => "<p>  a  </p>",
        "vue" => "<template><p>{{ a }}</p></template>",
        "angular-html" | "angular" => "<p>{{ a }}</p>",
        "astro" => "---\nconst  a=1\n---\n<p>{a}</p>",
        "svelte" => "<script>let  a=1</script>\n<p>{a}</p>",
        _ => "a  =  1",
      };
      let response = session.dispatch(DispatchRequest {
        language,
        text,
        input_kind: InputKind::Fragment,
        parent_context: None,
        preformatted: None,
        host_language: false,
      });
      assert!(
        matches!(response, Ok(DispatchResponse::Formatted(_))),
        "language '{language}' was not formatted"
      );
    }
  }
}
