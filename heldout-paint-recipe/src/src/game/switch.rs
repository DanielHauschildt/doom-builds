//! Switch buttons that return (chapter 08 §10).
#[derive(Clone, Debug, Default)]
pub struct Button {
    pub line: usize,
    pub where_: i32,
    pub btexture: i32,
    pub btimer: i32,
    pub sector: usize,
}
