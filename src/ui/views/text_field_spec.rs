//! Definition of [`TextFieldSpec`], the description of one text field.

/// Everything needed to draw one single-line text field of the form.
#[derive(Debug)]
pub struct TextFieldSpec<'form> {
    /// Label shown above the field.
    pub label: &'static str,
    /// The edited text.
    pub value: &'form mut String,
    /// Greyed example shown while the field is empty.
    pub hint: &'static str,
    /// Help shown under the field and on hover.
    pub help: &'static str,
    /// Longest accepted text, in characters.
    pub max_characters: usize,
}
