#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemKind {
    Text,
    Image,
    Video,
    Audio,
    Document,
    File,
    Folder,
}
