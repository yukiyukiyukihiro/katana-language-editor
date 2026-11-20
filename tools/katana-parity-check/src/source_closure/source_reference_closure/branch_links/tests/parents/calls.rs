#![cfg(test)]

use super::super::fixture::Case;
use super::proof_mutation;
const FOREIGN_PARENT_ID: u64 = 99_999;

pub(super) fn calls(case: &Case<'_>) -> Result<(), String> {
    missing_call(case)?;
    changed_call(case)?;
    changed_argument(case)?;
    program_field(case, |program| {
        program["typed_owner"]["kind"] = "test_declaration".into();
    })?;
    program_field(case, |program| {
        program["nodes"][0]["site"]["span_domain"] = "foreign.character-domain".into();
    })?;
    program_field(case, |program| {
        program["nodes"][1]["parent"] = FOREIGN_PARENT_ID.into();
    })
}

fn changed_argument(case: &Case<'_>) -> Result<(), String> {
    proof_mutation(case, |proof| {
        let links = proof["links"].as_array_mut().ok_or("missing links")?;
        let mut matches = links
            .iter_mut()
            .filter(|link| link["from"] == "file_result" && link["to"] == "file_current")
            .collect::<Vec<_>>();
        if matches.len() != 1 {
            return Err("exact argument call differs".into());
        }
        let link = matches.pop().ok_or("actual argument call missing")?;
        let arguments = link["arguments"]
            .as_array_mut()
            .ok_or("call arguments missing")?;
        let argument = arguments
            .first_mut()
            .ok_or("actual call argument missing")?;
        let before = argument.clone();
        argument["resolved_owner"] = "Foreign::argument".into();
        assert_ne!(*argument, before);
        Ok(1)
    })
}

fn program_field(
    case: &Case<'_>,
    change: impl FnOnce(&mut serde_json::Value),
) -> Result<(), String> {
    proof_mutation(case, |proof| {
        let programs = proof["programs"]
            .as_array_mut()
            .ok_or("missing typed programs")?;
        let mut matches = programs
            .iter_mut()
            .filter(|program| program["id"] == "file_current")
            .collect::<Vec<_>>();
        if matches.len() != 1 {
            return Err("exact typed program population differs".into());
        }
        let program = matches.pop().ok_or("actual typed program missing")?;
        let before = program.clone();
        change(program);
        assert_ne!(*program, before);
        Ok(1)
    })
}

fn missing_call(case: &Case<'_>) -> Result<(), String> {
    proof_mutation(case, |proof| {
        let links = proof["links"].as_array_mut().ok_or("missing links")?;
        let matches = links
            .iter()
            .enumerate()
            .filter(|(_, link)| link["from"] == "primary" && link["to"] == "secondary")
            .map(|(index, _)| index)
            .collect::<Vec<_>>();
        let [index] = matches.as_slice() else {
            return Err("exact call fixture differs".into());
        };
        let before = links.len();
        links.remove(*index);
        assert_eq!(links.len() + 1, before);
        Ok(1)
    })
}

fn changed_call(case: &Case<'_>) -> Result<(), String> {
    proof_mutation(case, |proof| {
        let links = proof["links"].as_array_mut().ok_or("missing links")?;
        let mut matches = links
            .iter_mut()
            .filter(|link| link["from"] == "file_result" && link["to"] == "file_current")
            .collect::<Vec<_>>();
        if matches.len() != 1 {
            return Err("exact call target differs".into());
        }
        let link = matches.pop().ok_or("actual call target missing")?;
        link["call"]["resolved_owner"] = serde_json::Value::String("Foreign::call".into());
        Ok(1)
    })
}
