use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use domain::pagination::{Cursor, SortDirection, SortField};
use uuid::Uuid;

use crate::error::AppError;

fn invalid_cursor() -> AppError {
    AppError::Validation("invalid cursor".to_string())
}

struct RawCursor {
    value: String,
    id: String,
}

fn decode_raw(s: &str, expected_sort: &str, expected_dir: &str) -> Result<RawCursor, AppError> {
    let bytes = URL_SAFE_NO_PAD.decode(s).map_err(|_| invalid_cursor())?;
    let raw = String::from_utf8(bytes).map_err(|_| invalid_cursor())?;
    if raw.contains('\0') {
        return Err(invalid_cursor());
    }

    // format: sort_field|direction|sort_value|uuid
    // splitn(4) keeps sort_value whole even if it ever contains '|'
    let parts: Vec<&str> = raw.splitn(4, '|').collect();
    if parts.len() != 4 {
        return Err(invalid_cursor());
    }
    let (cursor_sort, cursor_dir, cursor_value, cursor_id) =
        (parts[0], parts[1], parts[2], parts[3]);

    if cursor_sort != expected_sort || cursor_dir != expected_dir {
        return Err(AppError::Validation(
            "cursor sort order does not match request parameters".to_string(),
        ));
    }

    Ok(RawCursor {
        value: cursor_value.to_string(),
        id: cursor_id.to_string(),
    })
}

/// Implemented by response DTOs so a generic cursor can be derived from them
/// without each resource writing its own encode/decode glue.
pub trait CursorSource<S> {
    fn cursor_value(&self, field: S) -> String;
    fn cursor_id(&self) -> String;
}

pub fn encode<S: SortField, T: CursorSource<S>>(
    item: &T,
    sort_by: S,
    direction: SortDirection,
) -> String {
    let raw = format!(
        "{}|{}|{}|{}",
        sort_by.as_str(),
        direction.as_str(),
        item.cursor_value(sort_by),
        item.cursor_id(),
    );
    URL_SAFE_NO_PAD.encode(raw.as_bytes())
}

pub fn decode<S: SortField>(
    s: &str,
    sort_by: S,
    direction: SortDirection,
) -> Result<Cursor<S>, AppError> {
    let raw = decode_raw(s, sort_by.as_str(), direction.as_str())?;
    let value = sort_by
        .parse_cursor_value(&raw.value)
        .map_err(AppError::Validation)?;
    let id = Uuid::parse_str(&raw.id).map_err(|_| invalid_cursor())?;
    Ok(Cursor {
        sort_by,
        direction,
        value,
        id,
    })
}

#[cfg(test)]
mod tests {
    use chrono::{TimeZone, Utc};
    use domain::users::model::SortField as UserSortField;

    use super::*;
    use crate::dtos::user::UserResponse;

    fn user() -> UserResponse {
        let ts = Utc.with_ymd_and_hms(2026, 1, 2, 3, 4, 5).unwrap();
        UserResponse {
            id: Uuid::parse_str("00000000-0000-0000-0000-000000000001").unwrap(),
            email: "a@example.com".to_string(),
            first_name: "A".to_string(),
            last_name: "B".to_string(),
            role: "user".to_string(),
            created_at: ts,
            updated_at: ts,
        }
    }

    // Pinned values guard the wire format: cursors handed out to clients must
    // keep decoding after refactors.
    const EMAIL_ASC: &str =
        "ZW1haWx8YXNjfGFAZXhhbXBsZS5jb218MDAwMDAwMDAtMDAwMC0wMDAwLTAwMDAtMDAwMDAwMDAwMDAx";
    const CREATED_AT_DESC: &str = "Y3JlYXRlZF9hdHxkZXNjfDIwMjYtMDEtMDJUMDM6MDQ6MDUrMDA6MDB8MDAwMDAwMDAtMDAwMC0wMDAwLTAwMDAtMDAwMDAwMDAwMDAx";

    #[test]
    fn encode_is_byte_for_byte_stable() {
        assert_eq!(
            encode(&user(), UserSortField::Email, SortDirection::Asc),
            EMAIL_ASC
        );
        assert_eq!(
            encode(&user(), UserSortField::CreatedAt, SortDirection::Desc),
            CREATED_AT_DESC
        );
    }

    #[test]
    fn pinned_cursors_still_decode() {
        let c = decode(EMAIL_ASC, UserSortField::Email, SortDirection::Asc).unwrap();
        assert_eq!(c.id, user().id);
        let c = decode(
            CREATED_AT_DESC,
            UserSortField::CreatedAt,
            SortDirection::Desc,
        )
        .unwrap();
        assert_eq!(c.id, user().id);
        assert!(decode(EMAIL_ASC, UserSortField::CreatedAt, SortDirection::Asc).is_err());
    }
}
