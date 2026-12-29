use std::sync::LazyLock;

const GENERATION: &str = include_str!("../../../.github/workflows/source-closure-generation.yml");
const CONSUMER: &str = include_str!("../../../.github/workflows/source-closure.yml");

pub(crate) struct Composite {
    name: &'static str,
    id: &'static str,
    source: &'static str,
    generation: usize,
    consumer: usize,
}

const STEPS: &[Composite] = &[
    Composite {
        name: "Prepare fixed reference and KUC",
        id: "source-reference",
        source: include_str!("../../../.github/actions/source-reference/action.yml"),
        generation: 2,
        consumer: 3,
    },
    Composite {
        name: "Download all consumer profiles",
        id: "consumer-profiles",
        source: include_str!("../../../.github/actions/consumer-profiles/action.yml"),
        generation: 0,
        consumer: 1,
    },
    Composite {
        name: "Download native host inputs",
        id: "native-inputs",
        source: include_str!("../../../.github/actions/native-inputs/action.yml"),
        generation: 0,
        consumer: 1,
    },
    Composite {
        name: "Build and upload source catalogs",
        id: "source-catalogs",
        source: include_str!("../../../.github/actions/source-catalogs/action.yml"),
        generation: 1,
        consumer: 0,
    },
];

impl Composite {
    fn call(&self) -> String {
        format!(
            "      - name: {}\n        uses: ./katana-language-editor/.github/actions/{}\n",
            self.name, self.id
        )
    }

    fn header(&self) -> String {
        format!(
            "name: {0}\ndescription: {0} for the current KLE run and attempt\nruns:\n  using: composite\n  steps:\n",
            self.name
        )
    }

    fn validate(&self, caller: &str, expected: usize) -> Result<(), String> {
        let call = self.call();
        let matches = caller.match_indices(&call).collect::<Vec<_>>();
        if matches.len() != expected
            || caller
                .matches(&format!("/.github/actions/{}\n", self.id))
                .count()
                != expected
        {
            return Err(format!("unexpected calls to {}", self.id));
        }
        for (offset, _) in matches {
            let rest = caller[offset + call.len()..].trim_start_matches('\n');
            if !rest.starts_with("      - name: ") {
                return Err(format!("unexpected options on {}", self.id));
            }
        }
        if !self.source.starts_with(&self.header())
            || self.source.lines().any(|line| {
                line.contains("continue-on-error:") || line.trim_start().starts_with("if:")
            })
        {
            return Err(format!("unexpected action policy: {}", self.id));
        }
        Ok(())
    }
}

impl Composite {
    pub(crate) fn validate_calls() -> Result<(), String> {
        for step in STEPS {
            step.validate(GENERATION, step.generation)?;
            step.validate(CONSUMER, step.consumer)?;
        }
        Ok(())
    }
}

/* WHY: ローカル Action の実ファイルだけを、呼出箇所の順序で既存のステップ検査に渡す。 */
fn expand(caller: &str) -> String {
    let mut result = caller.to_owned();
    for step in STEPS {
        if let Some(body) = step.source.strip_prefix(&step.header()) {
            result = result.replace(&step.call(), body);
        }
    }
    result
}

pub(crate) static SOURCE_CLOSURE_GENERATION_WORKFLOW: LazyLock<String> =
    LazyLock::new(|| expand(GENERATION));
pub(crate) static SOURCE_CLOSURE_CONSUMER_WORKFLOW: LazyLock<String> =
    LazyLock::new(|| expand(CONSUMER));

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calls_are_unconditional_and_body_is_audited() -> Result<(), String> {
        Composite::validate_calls()?;
        for step in STEPS {
            let (caller, count) = if step.generation > 0 {
                (GENERATION, step.generation)
            } else {
                (CONSUMER, step.consumer)
            };
            let call = step.call();
            let modified = caller.replacen(&call, &format!("{call}        if: false\n"), 1);
            assert!(step.validate(&modified, count).is_err());
            assert!(
                step.validate(&caller.replacen(&call, "", 1), count)
                    .is_err()
            );
            let body = step
                .source
                .strip_prefix(&step.header())
                .ok_or("missing header")?;
            assert_eq!(expand(caller).matches(body).count(), count);
        }
        Ok(())
    }
}
