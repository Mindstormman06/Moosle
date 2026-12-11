use serde::{Deserialize, Deserializer};

// Reads a field Moodle may send as null as well as leave out, such as a
// link's file path, as its type's default.
pub(crate) fn or_default<'de, D, T>(d: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    Ok(Option::<T>::deserialize(d)?.unwrap_or_default())
}
