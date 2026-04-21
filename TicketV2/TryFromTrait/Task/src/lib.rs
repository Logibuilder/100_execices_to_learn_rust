// TODO: Implement `TryFrom<String>` and `TryFrom<&str>` for `Status`.
//  The parsing should be case-insensitive.

use std::convert::TryFrom;

#[derive(Debug, PartialEq, Clone)]
pub enum Status {
    ToDo,
    InProgress,
    Done,
}

impl TryFrom<String> for Status {
    type Error = String;
    fn try_from(value : String) -> Result<Self, Self::Error> {
        Status::try_from(value.as_str())
    }
}

impl TryFrom<&str> for Status {
    type Error = String;
    fn try_from(value : &str) -> Result<Self, Self::Error> {
        match value.to_lowercase().as_str() {
            "done" => Ok(Status::Done),
            "inprogress" => Ok(Status::InProgress),
            "todo" => Ok(Status::ToDo),
            _ => Err(ParseStatusError {
                invalid_status: value.to_string(),
            }.to_string())
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[error("{invalid_status} is not valid status")]
pub struct ParseStatusError{
    invalid_status : String,
}