//! The bridge to the `fluid-rs` engine: JSON input + Liquid template in,
//! rendered text (or a friendly error) out.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use fluid_rs::{
    ErrorKind, FileSystemLoader, ParserOptions, Template, TemplateContext, TemplateOptions, Value,
};

use crate::app::Settings;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage {
    /// The JSON input could not be parsed.
    Json,
    /// The Liquid template could not be parsed.
    Template,
    /// Rendering failed at runtime.
    Render,
}

impl Stage {
    pub fn label(&self) -> &'static str {
        match self {
            Stage::Json => "invalid JSON input",
            Stage::Template => "template parse error",
            Stage::Render => "render error",
        }
    }
}

#[derive(Clone)]
pub struct RenderError {
    pub stage: Stage,
    pub message: String,
}

pub struct RenderOutcome {
    pub output: String,
    pub error: Option<RenderError>,
    pub elapsed: Duration,
}

/// Render `template_src` with `json_src` as the data model.
///
/// The JSON model is exposed exactly like the parity harness does it: every
/// top-level key becomes a root variable, and the whole document is also
/// available as `data`.
pub fn render(
    template_src: &str,
    json_src: &str,
    settings: &Settings,
    include_root: Option<PathBuf>,
) -> RenderOutcome {
    let start = Instant::now();

    // ---- JSON input ------------------------------------------------------
    let json_src = json_src.trim();
    let json: serde_json::Value = if json_src.is_empty() {
        serde_json::Value::Object(serde_json::Map::new())
    } else {
        match serde_json::from_str(json_src) {
            Ok(v) => v,
            Err(e) => {
                return RenderOutcome {
                    output: String::new(),
                    error: Some(RenderError {
                        stage: Stage::Json,
                        message: format!("{e}"),
                    }),
                    elapsed: start.elapsed(),
                };
            }
        }
    };

    // ---- template parse --------------------------------------------------
    let mut parser_options = ParserOptions {
        allow_parentheses: settings.allow_parentheses,
        allow_liquid_tag: settings.allow_liquid_tag,
        allow_trailing_question_mark: settings.allow_trailing_question_mark,
        ..ParserOptions::default()
    };
    if settings.extra_filters {
        fluid_rs::extra_tags::register_tags(&mut parser_options);
    }
    let template = match Template::parse_with(template_src, parser_options) {
        Ok(t) => t,
        Err(e) => {
            return RenderOutcome {
                output: String::new(),
                error: Some(RenderError {
                    stage: Stage::Template,
                    message: e.message().to_string(),
                }),
                elapsed: start.elapsed(),
            };
        }
    };

    // ---- options + context ----------------------------------------------
    let mut options = TemplateOptions {
        strict_variables: settings.strict_variables,
        strict_filters: settings.strict_filters,
        max_steps: settings.max_steps,
        allow_liquid_tag: settings.allow_liquid_tag,
        allow_parentheses: settings.allow_parentheses,
        relaxed_json_escaping: settings.extra_filters,
        loader: Some(Box::new(FileSystemLoader {
            root: include_root.unwrap_or_else(std::env::temp_dir),
        })),
        ..TemplateOptions::default()
    };
    if settings.extra_filters {
        // CloudLiquid's `DataFilters` port: padleft, xml, format_date_time, …
        fluid_rs::extra_filters::register_filters(&mut options);
    }

    let value = fluid_rs::from_json(&json);
    let mut context = TemplateContext::new(&options);
    // CloudLiquid / Logic Apps convention: expose the root JSON payload as
    // `content` unless the JSON itself defines a top-level `content` key.
    context.set("content", value.clone());
    if let Value::Dict(dict) = &value {
        for (key, item) in dict.iter() {
            context.set(key, item.clone());
        }
    }
    context.set("data", value);

    // ---- render (guard against engine panics) ---------------------------
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        template.render(&mut context)
    }));

    let elapsed = start.elapsed();
    match result {
        Ok(Ok(output)) => RenderOutcome {
            output,
            error: None,
            elapsed,
        },
        Ok(Err(e)) => RenderOutcome {
            output: String::new(),
            error: Some(RenderError {
                stage: match e.kind {
                    ErrorKind::Parse => Stage::Template,
                    ErrorKind::Runtime => Stage::Render,
                    ErrorKind::Limit => Stage::Render,
                },
                message: e.message().to_string(),
            }),
            elapsed,
        },
        Err(_) => RenderOutcome {
            output: String::new(),
            error: Some(RenderError {
                stage: Stage::Render,
                message: "the engine aborted while rendering this template \
                          (internal panic — please reduce the template to the \
                          smallest failing case)"
                    .to_string(),
            }),
            elapsed,
        },
    }
}

/// Small helper so the app can also ask for a one-line summary of the model.
pub fn json_summary(json_src: &str) -> Result<String, String> {
    let src = json_src.trim();
    if src.is_empty() {
        return Ok("empty model".to_string());
    }
    match serde_json::from_str::<serde_json::Value>(src) {
        Ok(serde_json::Value::Object(map)) => Ok(format!(
            "{} top-level key{}: {}",
            map.len(),
            if map.len() == 1 { "" } else { "s" },
            map.keys().take(8).cloned().collect::<Vec<_>>().join(", ")
        )),
        Ok(_) => Ok("valid JSON (scalar or array — exposed as `data`)".to_string()),
        Err(e) => Err(format!("{e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::samples::{Sample, SAMPLES, WELCOME};

    #[test]
    fn welcome_sample_renders() {
        let settings = Settings::default();
        let outcome = render(WELCOME.template, WELCOME.json, &settings, None);
        let error = outcome.error.as_ref().map(|e| e.message.clone());
        assert_eq!(error, None, "unexpected render error");
        assert!(
            outcome.output.contains("Hello Ada!"),
            "unexpected output:\n{}",
            outcome.output
        );
        assert!(
            outcome.output.contains("Spent in total: 393.9 EUR"),
            "output:\n{}",
            outcome.output
        );
    }

    #[test]
    fn json_errors_are_reported_with_stage() {
        let settings = Settings::default();
        let outcome = render("x", "{ not json", &settings, None);
        let error = outcome.error.expect("expected an error");
        assert_eq!(error.stage, Stage::Json);
    }

    #[test]
    fn parse_errors_are_reported_with_stage() {
        let settings = Settings::default();
        let outcome = render("{% if %}", "{}", &settings, None);
        let error = outcome.error.expect("expected an error");
        assert_eq!(error.stage, Stage::Template);
    }

    #[test]
    fn extra_filters_are_registered_by_default() {
        let settings = Settings::default();
        let outcome = render(
            "{{ 'ab' | padleft: 5, '*' }} / {{ when | format_date_time: \"yyyy-MM-dd\", \"pt-PT\" }}",
            r#"{"when": "2026-03-01T12:34:56"}"#,
            &settings,
            None,
        );
        let error = outcome.error.as_ref().map(|e| e.message.clone());
        assert_eq!(error, None);
        assert_eq!(outcome.output, "***ab / 2026-03-01");
    }

    #[test]
    fn extra_filters_can_be_disabled() {
        let settings = Settings {
            extra_filters: false,
            ..Settings::default()
        };
        let outcome = render(r#"{{ "ab" | padleft: 5, "*" }}"#, "{}", &settings, None);
        let error = outcome.error.as_ref().map(|e| e.message.clone());
        assert_eq!(error, None);
        // With the set disabled the filter is unknown and the input passes
        // through unchanged (the engine's non-strict default).
        assert_eq!(outcome.output, "ab");
    }

    #[test]
    fn sample_descriptions_are_set() {
        for sample in std::iter::once(&WELCOME).chain([SAMPLES].into_iter().flatten()) {
            let Sample {
                name, description, ..
            } = sample;
            assert!(!name.is_empty() && !description.is_empty());
        }
    }

    #[test]
    fn all_bundled_samples_render_without_error() {
        let settings = Settings::default();
        let pretty = crate::output_format::OutputPrettyOptions::default();
        for sample in std::iter::once(&WELCOME).chain(SAMPLES.iter()) {
            let outcome = render(sample.template, sample.json, &settings, None);
            assert!(
                outcome.error.is_none(),
                "sample {:?} failed to render: {}",
                sample.name,
                outcome
                    .error
                    .as_ref()
                    .map(|e| e.message.as_str())
                    .unwrap_or("")
            );
            assert!(
                !outcome.output.trim().is_empty(),
                "sample {:?} produced empty output",
                sample.name
            );
            let formatted = crate::output_format::format_output(
                &outcome.output,
                sample.output_format,
                &pretty,
            );
            assert!(
                formatted.warning.is_none(),
                "sample {:?} failed {:?} pretty formatting: {:?}",
                sample.name,
                sample.output_format,
                formatted.warning
            );
        }
    }

    #[test]
    fn salesforce_sample_transforms_create_and_update_records() {
        let settings = Settings::default();
        let sf = SAMPLES
            .iter()
            .find(|s| s.name.contains("Salesforce"))
            .expect("Salesforce sample exists");
        let outcome = render(sf.template, sf.json, &settings, None);
        assert!(outcome.error.is_none(), "render error: {:?}", outcome.error.map(|e| e.message));
        let parsed: serde_json::Value =
            serde_json::from_str(&outcome.output).expect("output is valid JSON");
        let creates = parsed["CreateOpportunity"]["records"]
            .as_array()
            .expect("CreateOpportunity.records array");
        let updates = parsed["UpdateOpportunity"]["records"]
            .as_array()
            .expect("UpdateOpportunity.records array");
        assert_eq!(creates.len(), 1);
        assert_eq!(creates[0]["Owner"], "João Cardoso");
        assert_eq!(updates.len(), 3);
        assert_eq!(updates[0]["attributes"]["type"], "QuoteLine");
        assert_eq!(updates[1]["attributes"]["type"], "Quote");
        assert_eq!(updates[2]["attributes"]["type"], "Opportunity");
    }

    #[test]
    fn content_alias_respects_explicit_content_key() {
        let settings = Settings::default();
        let unwrapped = render("{{ content.a }}", r#"{"a": 42}"#, &settings, None);
        assert!(unwrapped.error.is_none());
        assert_eq!(unwrapped.output, "42");

        let explicit = render("{{ content.a }}", r#"{"content": {"a": 99}}"#, &settings, None);
        assert!(explicit.error.is_none());
        assert_eq!(explicit.output, "99");
    }
}
