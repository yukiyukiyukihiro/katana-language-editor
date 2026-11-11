use super::{RoleEntry, identity};
use crate::source_closure::requirement_reference_catalog::{
    model::{Candidate, Catalog, Occurrence, RequirementRow, SelectionOutcome},
    semantic_membership::identity::role as candidate_role,
};

use super::super::projection::Target;

struct SymbolRole {
    requirement: &'static str,
    row: &'static str,
    ordinal: usize,
    occurrence: &'static str,
    candidates: &'static str,
    candidate: &'static str,
}

const FILENAME: &str = "workspace-search.filename-filter-family";
const FILENAME_ROW: &str =
    "sha256:585c628e32879d62d79312f6304cb2f1432708fb264341740980ee4f3d82cfc4";
const HISTORY: &str = "workspace-search.markdown-history-family";
const HISTORY_ROW: &str = "sha256:47ea8a14368e2c679296ff5f5cd7f9bd0d63c4ec86999a7663b6428e31565503";

/* WHY: フィルターと履歴の処理を固定ソースから照合し、結果選択の経路と区別する。 */
const REVIEWED: &[SymbolRole] = &[
    SymbolRole {
        requirement: FILENAME,
        row: FILENAME_ROW,
        ordinal: 0,
        occurrence: "sha256:70c311e8c2527098b335123807a7b77f3306d0f036c8f5d49aaf8039a4b70e2e",
        candidates: "sha256:223996c36099ffb4e8a5bd092bf53150f71ca8c3f7cde3b6a301467e5039e04d",
        candidate: "sha256:0f4c860af7be41e2dc80c4da08c5966b07f91c4590af0c39735d52338414e1e7",
    },
    SymbolRole {
        requirement: FILENAME,
        row: FILENAME_ROW,
        ordinal: 2,
        occurrence: "sha256:2447dc7e7261067ea2ac7605e641dce1503c6e13f176224cc5a5ac9e838ef3e0",
        candidates: "sha256:56a05d0f9e72577d02ccc50306056b4ce8ad7846734167d0a75d628302ae4849",
        candidate: "sha256:850058a80f0c51d250f53ed677498ae0ffaa36d85aed8ed0900f7ec80cf312a4",
    },
    SymbolRole {
        requirement: FILENAME,
        row: FILENAME_ROW,
        ordinal: 6,
        occurrence: "sha256:ab813ce7a133a2791030bdb991d310771f0a2a439f6e2ffc71a00bf59aff4caa",
        candidates: "sha256:17cb84722dc734645aff08e12506996937b9e3f9de4a7ae67fbeee1470f80988",
        candidate: "sha256:51968c12f9d2b8288191ea6d289ab7451bff8a97c5f9c93ac88491502d3076e7",
    },
    SymbolRole {
        requirement: FILENAME,
        row: FILENAME_ROW,
        ordinal: 8,
        occurrence: "sha256:49542a5fd40728f0b045af4972e2b6976ec78fca1b5a8f350579888359dcfd68",
        candidates: "sha256:35a8f921ef58565a6cee7e4ee4f5ccbcb5e9e649a5a58c6e2a0732bc17d1aa37",
        candidate: "sha256:7e968368d3c3a0c7e427aca7aa46bc6d3fd335f4a6dcc40c676fa81e4f86f081",
    },
    SymbolRole {
        requirement: HISTORY,
        row: HISTORY_ROW,
        ordinal: 0,
        occurrence: "sha256:8f56ba31fd6c6cd32628ecfd8720fca0b4815c18a8d03f4ec8b0fc545e247fec",
        candidates: "sha256:83ea2c372b17071d60cf10ff9d41ab1df4ef7129310f2c032f9ab331a247310b",
        candidate: "sha256:7e3d2a91ff8e2334c47e99be9f8d27bc00e5545b47bc854348c25d8adfde8c7a",
    },
    SymbolRole {
        requirement: HISTORY,
        row: HISTORY_ROW,
        ordinal: 2,
        occurrence: "sha256:588fdf4a49c7f5069fb937cfdf243f64e7c5089e68e3dc7f0a58bc8852392d0d",
        candidates: "sha256:b43565dbf848c047215cded1c5318cf289f9d2ffcc18bbfbbb497d3bee968002",
        candidate: "sha256:d52214de2c487d84d545bf5f6085ffcde03a35abf6e53764db83722b2ea433b8",
    },
    SymbolRole {
        requirement: HISTORY,
        row: HISTORY_ROW,
        ordinal: 4,
        occurrence: "sha256:98b40d9ea9c63eb634e3bc20031c01805bd25bae6b371629757bb8f96b43fbbc",
        candidates: "sha256:32073df16e7abac9d9583da703ff290338c771d22ef2921e97a8592fb7545f26",
        candidate: "sha256:03770f64184e694173f4d4f9111dfded2ce3610d2a11598007912b1a830f2bc7",
    },
    SymbolRole {
        requirement: HISTORY,
        row: HISTORY_ROW,
        ordinal: 6,
        occurrence: "sha256:fbdeb97af0ac3e72e39397b1d6aa54a7b334972b42fdb10825217fb5596bfb6c",
        candidates: "sha256:81dcb112592391658351e29c76e481fd11f86ac493345e8559bc0c2f24c87e12",
        candidate: "sha256:1262156ebc83af96bafdb0c4eb69ff18008aac06d6920868f91e5e04d316bd41",
    },
    SymbolRole {
        requirement: HISTORY,
        row: HISTORY_ROW,
        ordinal: 8,
        occurrence: "sha256:6a92664676590ec7069fa3baf907d592c1ea633a01bb596cee35c67785956553",
        candidates: "sha256:b95ecb272d2758f3c177c6a671535dbdb4fe78452a54418859da7b03ba637123",
        candidate: "sha256:fc72991918a4392e05b9c53c660889efd93267fa4c75c866ab4072d6a66e145c",
    },
];

pub(super) fn entries(references: &Catalog) -> Result<Vec<RoleEntry>, String> {
    REVIEWED
        .iter()
        .filter_map(|pin| entry(references, pin).transpose())
        .collect()
}

fn entry(references: &Catalog, pin: &SymbolRole) -> Result<Option<RoleEntry>, String> {
    let Some(row) = references
        .rows
        .iter()
        .find(|row| row.requirement_id == pin.requirement)
    else {
        return Ok(None);
    };
    let occurrence = row
        .occurrences
        .get(pin.ordinal)
        .ok_or("reviewed search symbol has no reference occurrence")?;
    if occurrence.selection != SelectionOutcome::UniqueSyntacticCandidate {
        return Ok(None);
    }
    let [candidate] = occurrence.candidates.as_slice() else {
        return Err("reviewed search symbol must have one source candidate".into());
    };
    verify_pin(row, occurrence, pin)?;
    Ok(Some(role_entry(pin, candidate)))
}

fn role_entry(pin: &SymbolRole, candidate: &Candidate) -> RoleEntry {
    RoleEntry {
        row_identity: pin.row.into(),
        requirement_id: pin.requirement.into(),
        occurrence_identity: pin.occurrence.into(),
        ordinal: pin.ordinal,
        ordered_candidate_set_sha256: pin.candidates.into(),
        expected_candidates: vec![candidate.clone()],
        targets: vec![Target::Local {
            role: candidate_role(candidate),
            candidate_index: 0,
            identity: Box::new(candidate.clone()),
            identity_sha256: pin.candidate.into(),
        }],
    }
}

fn verify_pin(
    row: &RequirementRow,
    occurrence: &Occurrence,
    pin: &SymbolRole,
) -> Result<(), String> {
    let actual = [
        identity::digest("kle.stage-b.row-full-identity.v1", row)?,
        identity::digest("kle.stage-b.occurrence-full-identity.v1", occurrence)?,
        identity::digest("kle.stage-b.ordered-candidates.v1", &occurrence.candidates)?,
        identity::digest(
            "kle.stage-b.local-full-identity.v1",
            &occurrence.candidates[0],
        )?,
    ];
    if occurrence.ordinal == pin.ordinal
        && actual == [pin.row, pin.occurrence, pin.candidates, pin.candidate]
    {
        Ok(())
    } else {
        Err(format!(
            "reviewed search symbol differs at {} occurrence {}",
            pin.requirement, pin.ordinal
        ))
    }
}
