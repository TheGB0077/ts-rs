use surrealdb_types::{Datetime, RecordId, Regex, Table, Uuid};

use super::{impl_primitives, TS};

// RecordId serializes as "table:key" via custom serialize_with,
// maps to a plain string in TypeScript.
impl_primitives!(RecordId => "string");

// Datetime serializes as an ISO 8601 / RFC 3339 string.
impl_primitives!(Datetime => "string");

// Uuid serializes as a hyphenated UUID string.
impl_primitives!(Uuid => "string");

// Table is a newtype over String — serializes as the table name.
impl_primitives!(Table => "string");

// Regex is only useful as a string representation in TypeScript.
impl_primitives!(Regex => "string");
