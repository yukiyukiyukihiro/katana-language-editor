use std::path::Path;

use super::{
    SCHEMA,
    dto::{Request, Response, Role, Status, Unreadable},
    error::ProtocolError,
    paths::validate_relative,
};

impl Request {
    pub fn validate(&self) -> Result<(), ProtocolError> {
        if self.schema != SCHEMA {
            return Err(ProtocolError::Invalid("unsupported request schema"));
        }
        if !Path::new(&self.root).is_absolute()
            || self.root.bytes().any(|byte| byte.is_ascii_control())
        {
            return Err(ProtocolError::Invalid("root must be an absolute path"));
        }
        for candidate in &self.candidate_files {
            validate_relative(candidate)?;
        }
        Ok(())
    }
}

impl Response {
    pub fn validate(&self, expected_role: Role) -> Result<(), ProtocolError> {
        if self.schema != SCHEMA || self.role != expected_role {
            return Err(ProtocolError::Invalid("response schema or role mismatch"));
        }
        self.validate_status()?;
        for hit in &self.hits {
            validate_relative(&hit.relative_path)?;
            validate_range(hit.start_byte, hit.end_byte, &hit.snippet)?;
        }
        for diagnostic in &self.unreadable {
            validate_diagnostic(diagnostic)?;
        }
        Ok(())
    }

    fn validate_status(&self) -> Result<(), ProtocolError> {
        if self.role == Role::Reference
            && (self.status != Status::Ok || !self.unreadable.is_empty())
        {
            return Err(ProtocolError::Invalid("invalid reference response"));
        }
        if self.status == Status::InvalidRegex
            && (!self.hits.is_empty() || !self.unreadable.is_empty())
        {
            return Err(ProtocolError::Invalid(
                "invalid regex response must be empty",
            ));
        }
        Ok(())
    }
}

fn validate_diagnostic(diagnostic: &Unreadable) -> Result<(), ProtocolError> {
    validate_relative(&diagnostic.relative_path)?;
    if diagnostic.error_kind.is_empty()
        || !diagnostic
            .error_kind
            .bytes()
            .all(|byte| byte.is_ascii_alphabetic())
    {
        return Err(ProtocolError::Invalid("invalid unreadable error kind"));
    }
    Ok(())
}

fn validate_range(start: usize, end: usize, snippet: &str) -> Result<(), ProtocolError> {
    if start > end || end > snippet.len() {
        return Err(ProtocolError::Invalid("hit byte range is out of bounds"));
    }
    if !snippet.is_char_boundary(start) || !snippet.is_char_boundary(end) {
        return Err(ProtocolError::Invalid("hit byte range splits UTF-8"));
    }
    Ok(())
}
