//! Registration of the VARCHAR-input IP functions as DuckDB scalar functions.

use quack_rs::connection::{Connection, Registrar};
use quack_rs::error::ExtensionError;
use quack_rs::scalar::{ScalarFunctionBuilder, ScalarOut};
use quack_rs::types::TypeId;
use quack_rs::vector::VectorWriter;

/// Registers `f` as the SQL function `name(VARCHAR)`. NULL input gives NULL.
///
/// # Safety
///
/// `con` must reference a valid DuckDB connection for the duration of the call.
pub(crate) unsafe fn register_varchar_fn<R: ScalarOut>(
    con: &Connection,
    name: &str,
    f: impl Fn(&str) -> R + Send + Sync + 'static,
) -> Result<(), ExtensionError> {
    unsafe { con.register_typed_scalar(ScalarFunctionBuilder::map1_str(name, f)?) }
}

/// Fixed-size BLOB result: unlike `Vec<u8>`, it needs no allocation per row.
pub(crate) struct Blob<const N: usize>(pub(crate) [u8; N]);

// SAFETY: `write_blob` writes a BLOB value, the type `type_id` names.
unsafe impl<const N: usize> ScalarOut for Blob<N> {
    fn type_id() -> TypeId {
        TypeId::Blob
    }
    unsafe fn write(writer: &mut VectorWriter, row: usize, value: Self) {
        unsafe { writer.write_blob(row, &value.0) }
    }
}
