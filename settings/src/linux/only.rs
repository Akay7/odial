//! One window at a time. The dial takes care of that, and every start from the program menu opens
//! another window.

pub struct OnlyWindow;

/// Allows this program to open its window.
pub fn claim() -> anyhow::Result<Option<OnlyWindow>> {
    Ok(Some(OnlyWindow))
}
