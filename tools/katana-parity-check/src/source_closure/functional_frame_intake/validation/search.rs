use super::super::model::{ScrollRequest, ScrollTarget, Search};

const NEGATIVE_ZERO_BITS: u32 = 0x8000_0000;

pub(super) fn validate(search: Option<&Search>, text: &str) -> Result<(), String> {
    let Some(search) = search else {
        return Ok(());
    };
    if search.validation_error.is_some() {
        if !search.regex
            || search.matches.is_some()
            || search.active_index.is_some()
            || search.pending_scroll.is_some()
        {
            return Err("invalid search error state".into());
        }
    } else if let Some(matches) = &search.matches {
        validate_matches(search, text, matches)?;
    } else if search.visible || search.active_index.is_some() || search.pending_scroll.is_some() {
        return Err("search matches missing".into());
    }
    if let Some(request) = &search.pending_scroll {
        validate_scroll(request, text)?;
    }
    Ok(())
}

fn validate_matches(
    search: &Search,
    text: &str,
    matches: &[super::super::model::MatchRange],
) -> Result<(), String> {
    if search.query.is_empty() && !matches.is_empty() {
        return Err("invalid search match range".into());
    }
    let mut previous = None;
    for range in matches {
        let pair = (range.start, range.end);
        if !valid_range(search.regex, text, range)
            || previous.is_some_and(|old: (usize, usize)| old >= pair || old.1 > range.start)
        {
            return Err("invalid search match range".into());
        }
        previous = Some(pair);
    }
    match (matches.is_empty(), search.active_index) {
        (true, None) => Ok(()),
        (false, Some(index)) if index < matches.len() => Ok(()),
        _ => Err("invalid search active index".into()),
    }
}

fn valid_range(regex: bool, text: &str, range: &super::super::model::MatchRange) -> bool {
    range.start <= range.end
        && (regex || range.start != range.end)
        && range.end <= text.len()
        && text.is_char_boundary(range.start)
        && text.is_char_boundary(range.end)
}

fn validate_scroll(request: &ScrollRequest, text: &str) -> Result<(), String> {
    if request.token.is_empty() {
        return Err("empty scroll token".into());
    }
    let boundary = |position: usize| position <= text.len() && text.is_char_boundary(position);
    let valid = match &request.target {
        ScrollTarget::LogicalRow { logical_row } => *logical_row < text.split('\n').count(),
        ScrollTarget::ByteOffset { byte_offset } => boundary(*byte_offset),
        ScrollTarget::ByteRange {
            byte_start,
            byte_end,
        } => byte_start <= byte_end && boundary(*byte_start) && boundary(*byte_end),
        ScrollTarget::RelativePixels { delta_x, delta_y } => [*delta_x, *delta_y]
            .into_iter()
            .all(|bits| f32::from_bits(bits).is_finite() && bits != NEGATIVE_ZERO_BITS),
    };
    if !valid {
        return Err("invalid search scroll target".into());
    }
    Ok(())
}
